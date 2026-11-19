//! Compact liveness-table solver used only by offline chapter compilation.
use serde_json::{Value, json};
use std::{collections::VecDeque, env, fs};
fn rows(v: &Value) -> Vec<Vec<usize>> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|r| {
            r.as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_u64().unwrap() as usize)
                .collect()
        })
        .collect()
}
fn main() {
    let args: Vec<_> = env::args().collect();
    let v: Value = serde_json::from_slice(&fs::read(&args[1]).unwrap()).unwrap();
    let base = rows(&v["successors"]);
    let uses = rows(&v["uses"]);
    let kills = rows(&v["kills"]);
    let words = v["words"].as_u64().unwrap() as usize;
    let n = base.len();
    let mut results = Vec::new();
    for case in v["cases"].as_array().unwrap() {
        let mut succ = base.clone();
        for branch in case["branches"].as_array().unwrap() {
            let pc = branch[0].as_u64().unwrap() as usize;
            let target = branch[1].as_u64().unwrap() as usize;
            succ[pc] = if target < n { vec![target] } else { vec![] };
        }
        let mut pred = vec![Vec::new(); n];
        for (pc, targets) in succ.iter().enumerate() {
            for &t in targets {
                pred[t].push(pc);
            }
        }
        let mut live = vec![0u64; n * words];
        let mut queued = vec![true; n];
        let mut work: VecDeque<_> = (0..n).rev().collect();
        let mut val = vec![0u64; words];
        while let Some(pc) = work.pop_front() {
            queued[pc] = false;
            val.fill(0);
            for &t in &succ[pc] {
                for w in 0..words {
                    val[w] |= live[t * words + w];
                }
            }
            for &bit in &kills[pc] {
                val[bit / 64] &= !(1u64 << (bit % 64));
            }
            for &bit in &uses[pc] {
                val[bit / 64] |= 1u64 << (bit % 64);
            }
            if live[pc * words..(pc + 1) * words] != val {
                live[pc * words..(pc + 1) * words].copy_from_slice(&val);
                for &p in &pred[pc] {
                    if !queued[p] {
                        queued[p] = true;
                        work.push_back(p);
                    }
                }
            }
        }
        let masks: Vec<_> = case["positions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| {
                let pc = x.as_u64().unwrap() as usize;
                (0..words)
                    .rev()
                    .map(|w| format!("{:016x}", live[pc * words + w]))
                    .collect::<String>()
            })
            .collect();
        results.push(masks);
    }
    fs::write(&args[2], serde_json::to_vec(&json!(results)).unwrap()).unwrap();
}
