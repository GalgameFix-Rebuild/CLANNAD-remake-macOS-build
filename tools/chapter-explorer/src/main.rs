//! Offline source-analysis tool. It never opens the game or player saves.
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::{env, fs, io::Write};

#[derive(Default)]
struct Names {
    ids: HashMap<String, u32>,
    names: Vec<String>,
}
impl Names {
    fn id(&mut self, s: &str) -> u32 {
        if let Some(id) = self.ids.get(s) {
            return *id;
        }
        let id = self.names.len() as u32 + 1;
        self.names.push(s.into());
        self.ids.insert(s.into(), id);
        id
    }
    fn name(&self, id: u32) -> Option<&str> {
        if id == 0 {
            None
        } else {
            Some(&self.names[id as usize - 1])
        }
    }
}
#[derive(Clone)]
enum Expr {
    Num(i32),
    Var(usize, i32),
    Sum(Vec<Expr>),
}
impl Expr {
    fn parse(v: &Value, vars: &HashMap<String, usize>) -> Self {
        if let Some(items) = v.get("sum") {
            return Self::Sum(
                items
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| Self::parse(v, vars))
                    .collect(),
            );
        }
        let offset = v["offset"].as_i64().unwrap_or(0) as i32;
        if let Some(name) = v["variable"].as_str() {
            Self::Var(vars[name], offset)
        } else {
            Self::Num(
                (v["literal"].as_i64().unwrap() as i32)
                    .checked_add(offset)
                    .unwrap(),
            )
        }
    }
    fn eval(&self, f: &[i32]) -> i32 {
        match self {
            Self::Num(n) => *n,
            Self::Var(i, o) => f[*i].checked_add(*o).unwrap(),
            Self::Sum(items) => items
                .iter()
                .try_fold(0i32, |a, e| a.checked_add(e.eval(f)))
                .unwrap(),
        }
    }
}
#[derive(Clone, Copy)]
enum Op {
    Eq,
    Ne,
    Gt,
    Lt,
    Ge,
    Le,
}
impl Op {
    fn test(self, a: i32, b: i32) -> bool {
        match self {
            Self::Eq => a == b,
            Self::Ne => a != b,
            Self::Gt => a > b,
            Self::Lt => a < b,
            Self::Ge => a >= b,
            Self::Le => a <= b,
        }
    }
}
#[derive(Clone)]
enum Instr {
    Branch(Expr, Op, Expr, usize),
    Goto(usize),
    Assign(usize, Expr),
    Day(u8),
    Call(Option<usize>),
    Return,
    Prepare(u32),
    Scene(u32, Vec<u32>, bool),
    Music(u32),
    Botan(u32),
    Choice(usize, Vec<u64>),
    Message(u32),
    Combo(String),
    Other,
}
impl Instr {
    fn control(&self) -> bool {
        matches!(
            self,
            Self::Branch(..) | Self::Goto(..) | Self::Call(..) | Self::Return | Self::Choice(..)
        )
    }
}
#[derive(Clone)]
struct State {
    flags: Vec<i32>,
    pc: usize,
    previous: u32,
    selected: Vec<usize>,
    bg: u32,
    prepared: u32,
    portraits: Vec<u32>,
    music: u32,
    pending: Option<(u32, u64)>,
    stack: Vec<usize>,
    day: u8,
    fixture: usize,
    observing: bool,
}
fn combo(f: &mut [i32], action: &str, v: &HashMap<String, usize>) {
    let h = v.get("@智代コンボヒット数").copied();
    let y = v.get("@智代コンボ高さ現在").copied();
    let l = v.get("@智代コンボ高さ限界").copied();
    let chain = v.get("@智代コンボチェーン数").copied();
    let best = v.get("@智代コンボ最高ヒット数").copied();
    match action {
        "start" | "start_solo" => {
            f[h.unwrap()] = 0;
            f[y.unwrap()] = 0;
            f[l.unwrap()] = -140;
            f[chain.unwrap()] = 0;
        }
        "weak" | "medium" | "special_a" | "special_b" | "special_b_silent" => {
            f[h.unwrap()] += 1;
            f[y.unwrap()] = (f[y.unwrap()] - 20).max(f[l.unwrap()]);
        }
        "raise_limit" => f[l.unwrap()] -= 140,
        "chain" => f[chain.unwrap()] += 1,
        "close_counter" => f[best.unwrap()] = f[best.unwrap()].max(f[h.unwrap()]),
        _ => {}
    }
}
#[derive(Hash, Eq, PartialEq)]
struct ContextKey {
    previous: u32,
    pending_owner: u32,
    pending_option: u64,
    portraits: u16,
    stack: u16,
    bg: u16,
    prepared: u16,
    music: u16,
    day: u8,
    pending: bool,
    observing: bool,
}

fn varint(out: &mut Vec<u8>, mut n: u32) {
    while n >= 128 {
        out.push((n as u8 & 127) | 128);
        n >>= 7;
    }
    out.push(n as u8);
}
fn intern_small<T: std::hash::Hash + Eq + Clone>(table: &mut HashMap<T, u16>, value: &T) -> u16 {
    if let Some(id) = table.get(value) {
        return *id;
    }
    let id = u16::try_from(table.len()).expect("too many stack/portrait combinations");
    table.insert(value.clone(), id);
    id
}

fn main() {
    let args: Vec<_> = env::args().collect();
    assert_eq!(args.len(), 3, "request.json response.json");
    let request: Value = serde_json::from_slice(&fs::read(&args[1]).unwrap()).unwrap();
    let variable_names: Vec<String> = request["variables"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_owned())
        .collect();
    let variables: HashMap<String, usize> = variable_names
        .iter()
        .cloned()
        .enumerate()
        .map(|(i, s)| (s, i))
        .collect();
    let live_sets: Vec<Vec<usize>> = request["live_sets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| {
            a.as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as usize)
                .collect()
        })
        .collect();
    let live: Vec<usize> = request["live"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_u64().unwrap() as usize)
        .collect();
    let conditional_groups: Vec<Vec<usize>> = request["conditional_groups"]
        .as_array()
        .map(|groups| {
            groups
                .iter()
                .map(|g| {
                    g.as_array()
                        .unwrap()
                        .iter()
                        .map(|v| v.as_u64().unwrap() as usize)
                        .collect()
                })
                .collect()
        })
        .unwrap_or_default();
    let conditional_live: Vec<Option<(usize, Vec<usize>)>> = request["conditional_live"]
        .as_array()
        .map(|rows| {
            rows.iter()
                .map(|row| {
                    if row.is_null() {
                        None
                    } else {
                        Some((
                            row["group"].as_u64().unwrap() as usize,
                            row["cases"]
                                .as_array()
                                .unwrap()
                                .iter()
                                .map(|v| v.as_u64().unwrap() as usize)
                                .collect(),
                        ))
                    }
                })
                .collect()
        })
        .unwrap_or_else(|| vec![None; live.len()]);
    assert_eq!(conditional_live.len(), live.len());
    let fixtures = request["fixtures"].as_array().unwrap();
    let observe_from = request["observe_from"].as_u64().unwrap_or(0) as usize;
    let mut resources = Names::default();
    let black = resources.id("KURO");
    let initial_music = resources.id("BGM26A");
    let current = resources.id("CURRENT");
    let mut messages = Names::default();
    let mut options: HashMap<u64, Value> = HashMap::new();
    let raw_steps = request["steps"].as_array().unwrap();
    let steps: Vec<Instr> = raw_steps
        .iter()
        .map(|s| {
            let resource = |r: &Value, n: &mut Names| n.id(r.as_str().unwrap());
            match s["kind"].as_str().unwrap() {
                "branch" => Instr::Branch(
                    Expr::parse(&s["left"], &variables),
                    match s["op"].as_str().unwrap() {
                        "==" => Op::Eq,
                        "!=" => Op::Ne,
                        ">" => Op::Gt,
                        "<" => Op::Lt,
                        ">=" => Op::Ge,
                        "<=" => Op::Le,
                        _ => panic!("operator"),
                    },
                    Expr::parse(&s["right"], &variables),
                    s["false_target"].as_u64().unwrap() as usize,
                ),
                "goto" => Instr::Goto(s["target"].as_u64().unwrap() as usize),
                "assign" => Instr::Assign(
                    variables[s["variable"].as_str().unwrap()],
                    Expr::parse(&s["value"], &variables),
                ),
                "chapter" if s.get("review_day").is_some() => Instr::Day(s["review_day"].as_u64().unwrap() as u8),
                "chapter" => {
                    let text = s["date"].as_str().unwrap();
                    let (month, rest) = text.split_once('月').unwrap();
                    let day = rest.split_once('日').unwrap().0.parse::<u8>().unwrap();
                    Instr::Day(day + if month == "5" { 30 } else { 0 })
                }
                "calendar_start" if s.get("review_day").is_some() => Instr::Day(s["review_day"].as_u64().unwrap() as u8),
                "calendar_start" => {
                    let id = s["id"].as_str().unwrap();
                    Instr::Day(
                        id[2..].parse::<u8>().unwrap() + if &id[..2] == "05" { 30 } else { 0 },
                    )
                }
                "call" => Instr::Call(s["target"].as_u64().map(|i| i as usize)),
                "return" => Instr::Return,
                "prepare_scene" => Instr::Prepare(resource(&s["resource"], &mut resources)),
                "scene" => Instr::Scene(
                    resource(&s["resource"], &mut resources),
                    s["portraits"]
                        .as_array()
                        .map(|a| a.iter().map(|p| resource(p, &mut resources)).collect())
                        .unwrap_or_default(),
                    s["update_background"].as_bool().unwrap_or(false),
                ),
                "music" => Instr::Music(resource(&s["resource"], &mut resources)),
                "botan" => Instr::Botan(resource(&s["resource"], &mut resources)),
                "choice" => Instr::Choice(
                    variables[s["variable"].as_str().unwrap()],
                    s["options"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|o| {
                            let id = o["text_id"].as_u64().unwrap();
                            options.insert(id, o.clone());
                            id
                        })
                        .collect(),
                ),
                "message" => Instr::Message(messages.id(s["node_id"].as_str().unwrap())),
                "combo" => Instr::Combo(s["action"].as_str().unwrap().to_owned()),
                _ => Instr::Other,
            }
        })
        .collect();
    assert_eq!(live.len(), steps.len());
    let mut routes: HashMap<u32, Value> = HashMap::new();
    let mut route_days = HashMap::new();
    let mut dated = HashMap::new();
    let mut states: HashMap<u32, Value> = HashMap::new();
    let mut edges: HashMap<u32, BTreeSet<u32>> = HashMap::new();
    let mut choices_at: HashMap<u32, BTreeSet<u64>> = HashMap::new();
    let mut choice_targets: HashMap<(u32, u64), BTreeSet<u32>> = HashMap::new();
    let mut links: HashSet<(u32, u32, Option<u64>)> = HashSet::new();
    let mut menu_links: HashSet<(u32, u64, usize)> = HashSet::new();
    let mut menu_entries: HashSet<(u32, usize)> = HashSet::new();
    let mut terminals = BTreeSet::new();
    // The table index already identifies the exact program counter. Retain
    // both interned IDs losslessly in a u64 instead of storing the same PC
    // again in every visited key. Each ID still refers to a full-equality
    // interner; this is reversible encoding, never a hash-only state test.
    let mut visited: Vec<HashSet<u64>> = (0..steps.len()).map(|_| HashSet::new()).collect();
    let mut visited_count = 0usize;
    let mut flag_states: HashMap<Box<[u8]>, u32> = HashMap::new();
    let mut contexts: HashMap<ContextKey, u32> = HashMap::new();
    let mut portrait_states = HashMap::new();
    let mut stack_states = HashMap::new();
    let mut completed = 0u64;
    let mut maximum = 0;
    let mut executed = 0u64;
    let mut used_specializations = HashSet::new();
    let mut key = Vec::new();
    for (fixture, initial) in fixtures.iter().enumerate() {
        let mut flags = vec![0; variable_names.len()];
        for (name, v) in initial.as_object().unwrap() {
            flags[variables[name]] = v.as_i64().unwrap() as i32;
        }
        let mut work = vec![State {
            flags,
            pc: 0,
            previous: 0,
            selected: vec![],
            bg: black,
            prepared: 0,
            portraits: vec![],
            music: initial_music,
            pending: None,
            stack: vec![],
            day: 14,
            fixture,
            observing: observe_from == 0,
        }];
        if let Some(seed) = request["seeds"].as_array().map(|seeds| &seeds[fixture]) {
            let state = &mut work[0];
            for (name, value) in seed["flags"].as_object().unwrap() {
                state.flags[variables[name]] = value.as_i64().unwrap() as i32;
            }
            state.pc = seed["pc"].as_u64().unwrap() as usize;
            state.previous = messages.id(seed["previous"].as_str().unwrap());
            state.selected = serde_json::from_value(seed["selected"].clone()).unwrap();
            state.bg = resources.id(seed["bg"].as_str().unwrap());
            state.prepared = seed["prepared"].as_str().map_or(0, |r| resources.id(r));
            state.portraits = seed["portraits"]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| resources.id(r.as_str().unwrap()))
                .collect();
            state.music = resources.id(seed["music"].as_str().unwrap());
            state.stack = serde_json::from_value(seed["stack"].clone()).unwrap();
            state.day = seed["day"].as_u64().unwrap() as u8;
            state.observing = true;
        }
        'work: while let Some(mut s) = work.pop() {
            for _ in 0..steps.len() * 2 {
                if s.pc >= steps.len() {
                    completed += 1;
                    if s.observing && s.previous != 0 {
                        terminals.insert(s.previous);
                    }
                    continue 'work;
                }
                s.observing |= s.pc >= observe_from;
                if steps[s.pc].control() {
                    let mut live_id = live[s.pc];
                    if let Some((group, cases)) = &conditional_live[s.pc] {
                        let mut case = 0usize;
                        let mut boolean = true;
                        for (bit, variable) in conditional_groups[*group].iter().enumerate() {
                            match s.flags[*variable] {
                                0 => {}
                                1 => case |= 1 << bit,
                                _ => {
                                    boolean = false;
                                    break;
                                }
                            }
                        }
                        if boolean {
                            live_id = cases[case];
                            used_specializations.insert((*group, case));
                        }
                    }
                    // Intern exact vectors: bools use a bit plane and all
                    // remaining i32 values use reversible index/value varints.
                    // Hash collisions still compare the complete stored key.
                    key.clear();
                    key.extend_from_slice(&(live_id as u32).to_le_bytes());
                    let vars = &live_sets[live_id];
                    let boolean_bytes = vars.len().div_ceil(8);
                    key.resize(4 + boolean_bytes, 0);
                    for (position, &i) in vars.iter().enumerate() {
                        let value = s.flags[i];
                        if value == 1 {
                            key[4 + position / 8] |= 1 << (position % 8);
                        } else if value != 0 {
                            varint(&mut key, position as u32);
                            varint(&mut key, ((value as u32) << 1) ^ ((value >> 31) as u32));
                        }
                    }
                    let flag_id = if let Some(id) = flag_states.get(key.as_slice()) {
                        *id
                    } else {
                        let id = u32::try_from(flag_states.len()).unwrap();
                        flag_states.insert(key.clone().into_boxed_slice(), id);
                        id
                    };
                    let context_key = ContextKey {
                        previous: if s.observing { s.previous } else { 0 },
                        pending_owner: if s.observing {
                            s.pending.map(|p| p.0).unwrap_or(0)
                        } else {
                            0
                        },
                        pending_option: if s.observing {
                            s.pending.map(|p| p.1).unwrap_or(0)
                        } else {
                            0
                        },
                        portraits: if s.observing {
                            intern_small(&mut portrait_states, &s.portraits)
                        } else {
                            0
                        },
                        stack: intern_small(&mut stack_states, &s.stack),
                        bg: if s.observing {
                            s.bg.try_into().unwrap()
                        } else {
                            0
                        },
                        prepared: if s.observing {
                            s.prepared.try_into().unwrap()
                        } else {
                            0
                        },
                        music: if s.observing {
                            s.music.try_into().unwrap()
                        } else {
                            0
                        },
                        day: if s.observing { s.day } else { 0 },
                        pending: s.observing && s.pending.is_some(),
                        observing: s.observing,
                    };
                    let next_context = u32::try_from(contexts.len()).unwrap();
                    let context = *contexts.entry(context_key).or_insert(next_context);
                    let memo = (u64::from(flag_id) << 32) | u64::from(context);
                    if !visited[s.pc].insert(memo) {
                        continue 'work;
                    }
                    visited_count += 1;
                    if visited_count % 1_000_000 == 0 {
                        eprintln!(
                            "Explored {} states; {} events; {} messages",
                            visited_count,
                            executed,
                            routes.len()
                        );
                    }
                }
                executed += 1;
                let pc = s.pc;
                s.pc += 1;
                match &steps[pc] {
                    Instr::Branch(a, op, b, target) => {
                        if !op.test(a.eval(&s.flags), b.eval(&s.flags)) {
                            s.pc = *target;
                        }
                    }
                    Instr::Goto(target) => s.pc = *target,
                    Instr::Assign(var, value) => s.flags[*var] = value.eval(&s.flags),
                    Instr::Day(day) => s.day = *day,
                    Instr::Call(Some(target)) => {
                        s.stack.push(s.pc);
                        s.pc = *target;
                    }
                    Instr::Call(None) => {}
                    Instr::Return => {
                        if let Some(target) = s.stack.pop() {
                            s.pc = target;
                        }
                    }
                    Instr::Prepare(resource) => s.prepared = *resource,
                    Instr::Scene(resource, portraits, update) => {
                        s.bg = if *resource == current {
                            if s.prepared != 0 { s.prepared } else { s.bg }
                        } else {
                            *resource
                        };
                        if *update {
                            s.prepared = s.bg;
                        }
                        s.portraits = portraits.clone();
                    }
                    Instr::Music(resource) => s.music = *resource,
                    Instr::Botan(resource) => s.portraits = vec![*resource],
                    Instr::Combo(action) => combo(&mut s.flags, action, &variables),
                    Instr::Choice(var, ids) => {
                        if s.observing {
                            if let Some((owner, option)) = s.pending {
                                menu_links.insert((owner, option, pc));
                            } else {
                                menu_entries.insert((s.previous, pc));
                            }
                            choices_at.entry(s.previous).or_default().extend(ids);
                        }
                        for chosen in (0..ids.len()).rev() {
                            let mut next = s.clone();
                            next.flags[*var] = chosen as i32;
                            next.selected.push(chosen);
                            next.pending = Some((s.previous, ids[chosen]));
                            work.push(next);
                        }
                        maximum = maximum.max(s.selected.len() + 1);
                        continue 'work;
                    }
                    Instr::Message(id) => {
                        if !s.observing {
                            s.previous = *id;
                            s.pending = None;
                            continue;
                        }
                        routes.entry(*id).or_insert_with(||json!({"initial_flags":fixtures[s.fixture],"choices":s.selected,"day":s.day}));
                        let first = *route_days.entry(*id).or_insert(s.day);
                        if first != s.day {
                            dated.entry(format!("{}:{}",s.day,messages.name(*id).unwrap())).or_insert_with(||json!({"initial_flags":fixtures[s.fixture],"choices":s.selected,"day":s.day}));
                        }
                        states.entry(*id).or_insert_with(||json!({"background":resources.name(s.bg),"portraits":s.portraits.iter().map(|i|resources.name(*i).unwrap()).collect::<Vec<_>>(),"music":resources.name(s.music)}));
                        if s.previous != 0 {
                            links.insert((s.previous, *id, s.pending.map(|p| p.1)));
                            edges.entry(s.previous).or_default().insert(*id);
                        }
                        if let Some(p) = s.pending.take() {
                            choice_targets.entry(p).or_default().insert(*id);
                        }
                        s.previous = *id;
                    }
                    Instr::Other => {}
                }
            }
            panic!("Unexpected source loop");
        }
    }
    let route_output: HashMap<_, _> = routes
        .into_iter()
        .map(|(i, r)| (messages.name(i).unwrap().to_owned(), r))
        .collect();
    let state_output: HashMap<_, _> = states
        .into_iter()
        .map(|(i, r)| (messages.name(i).unwrap().to_owned(), r))
        .collect();
    let edge_output: HashMap<_, _> = edges
        .into_iter()
        .map(|(i, r)| {
            (
                messages.name(i).unwrap().to_owned(),
                r.into_iter()
                    .map(|i| messages.name(i).unwrap().to_owned())
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    let choice_output: Vec<_> = choices_at
        .into_iter()
        .map(|(i, r)| {
            json!([
                messages.name(i),
                r.into_iter()
                    .map(|id| (id.to_string(), options[&id].clone()))
                    .collect::<HashMap<_, _>>()
            ])
        })
        .collect();
    let target_output: Vec<_> = choice_targets
        .into_iter()
        .map(|((i, option), targets)| {
            json!([
                messages.name(i),
                option,
                targets
                    .into_iter()
                    .map(|i| messages.name(i).unwrap().to_owned())
                    .collect::<Vec<_>>()
            ])
        })
        .collect();
    let link_output: Vec<_> = links
        .into_iter()
        .map(|(a, b, o)| json!([messages.name(a), messages.name(b), o]))
        .collect();
    let menu_output: Vec<_> = menu_links
        .into_iter()
        .map(|(owner, option, pc)| json!([messages.name(owner), option, pc]))
        .collect();
    let menu_entry_output: Vec<_> = menu_entries
        .into_iter()
        .map(|(owner, pc)| json!([messages.name(owner), pc]))
        .collect();
    let output = json!({"routes":route_output,"dated_routes":dated,"states":state_output,"edges":edge_output,"choices_at":choice_output,"choice_targets":target_output,"message_links":link_output,"menu_links":menu_output,"menu_entries":menu_entry_output,
        "terminal_messages":terminals.into_iter().map(|i|messages.name(i).unwrap()).collect::<Vec<_>>(),"completed":completed,"maximum_choices":maximum,"executed_events":executed,"explored_states":visited_count,"conditional_liveness_tables":used_specializations.len()});
    let mut file = fs::File::create(&args[2]).unwrap();
    serde_json::to_writer(&mut file, &output).unwrap();
    file.write_all(b"\n").unwrap();
    eprintln!(
        "Exploration complete: {} messages; {} states; {} events",
        output["routes"].as_object().unwrap().len(),
        visited_count,
        executed
    );
}
