"""Compile the final Fuko May18 script against the immutable May17 export."""
import copy,hashlib,json,sys
from collections import Counter
from pathlib import Path
from export_timeline import BASE,choice_id
from may03 import fresh_stage_before_messages

DAY=48
DATE_ID='0518'
REVIEW_GROUP=36
NEW_SCENES=['seen1518']
RANGES={}
HELPER_SOURCES=[]
BASE_SCORE=BASE/'assets/direction/opening-may17-complete-v5.json'
BASE_STORY=BASE/'assets/story/opening-may17-complete-v5.json'
BASE_LINKS=BASE/'assets/direction/may17-message-links.json'
MAY17_FINGERPRINT='1f0f8b01696ea323'
def load(path):return json.loads(path.read_text())


def compile_suffix(compiler,story,score):
    from chapter_dates import label
    source=sys.modules[type(compiler).__module__];old_end=len(score['steps'])
    compiler.story,compiler.score=story,score;compiler.nodes,compiler.steps=story['nodes'],score['steps']
    compiler.coverage=copy.deepcopy(score['coverage']['active_source_lines'])
    compiler.reuse_message_ids=True;compiler.known_message_nodes={n['id']:n for n in story['nodes']}
    compiler.resumable_pcm={'HOWACHA'}
    compiler.inline_message_tails=True
    compiler.effect_only_combo_voices=True
    compiler.bounded_next_scenes=set()
    for scene in NEW_SCENES+list(RANGES):
        if scene not in source.SCENES:source.SCENES.append(scene)
    roots={}
    for scene in NEW_SCENES+list(RANGES):
        compiler.rows[scene]={r['text_id']:r for r in load(BASE/f'reference/original/scripts/dialogue-zh/{scene}.json')['dialogue']}
        if scene not in source.SCENES:source.SCENES.append(scene)
        roots[scene if scene!='seen3514' else 'seen3514:0517']=len(compiler.steps)
        compiler.background='CURRENT';compiler.close=False;compiler.pending_voice=None
        compiler.filter_mode,compiler.pending_filter='none',None
        first,last=RANGES.get(scene,(1,100000))
        compiler.emit('chapter',scene,first,date=label(DAY)+' · 第三十五章')
        # May17 explicitly fades to black before JUMP; May18's first sentence
        # precedes its first background command. Materialize that inherited stage
        # for independent chapter entry without inventing a calendar.
        compiler.scene(scene,19,0,resource='KURO')
        compiler.compile(scene,first=first,last=last)
    def old_entry(scene,label):
        line=next(line for line,text in source.tokens(scene) if text==label)
        return next(i for i,s in enumerate(score['steps'][:old_end]) if s['source']['file']==scene+'.ss' and s['source']['line']>=line)
    for call,scene,entry in compiler.calls:
        key=(scene,f'#Z{entry:02d}')
        call['target']=compiler.labels[key] if key in compiler.labels else old_entry(*key)
    for step,key in compiler.fixups:
        step['target']=compiler.labels[key] if key in compiler.labels else old_entry(*key)
    for step in compiler.ends:step['target']=roots.get(step.get('next_scene'),len(compiler.steps))
    entries=[]
    for step in compiler.steps[:old_end]:
        if step['kind']=='goto' and step['target']==old_end:
            step['target']=roots.get(step.get('next_scene'),len(compiler.steps))
            if step['target']<len(compiler.steps):entries.append(step['target'])
    fresh_stage_before_messages(compiler.steps,entries)
    (BASE/'artifacts/may18/compiled-raw.json').write_text(json.dumps(dict(story=story,score=score),ensure_ascii=False)+'\n')
    return old_end


def authored_boundary_routes(old):
    """Replay authored menu choices, retaining real route flags and save state."""
    from compile_chapters import condition,evaluate
    from chapter_combo import apply
    steps=old['steps']
    final=old['review_routes']['chapter34.fuko.04106660']
    def replay(route,overrides=None):
        flags=route['initial_flags'].copy();it=iter(route['choices'])
        pc=0;stack=[];chosen=[];mapping={}
        for _ in range(len(steps)*2):
            if pc>=len(steps):return dict(route,choices=chosen),mapping
            i=pc;s=steps[pc];pc+=1;k=s['kind']
            if k=='branch':
                if not condition(s,flags):pc=s['false_target']
            elif k=='goto':pc=s['target']
            elif k=='assign':flags[s['variable']]=evaluate(s['value'],flags)
            elif k=='combo':apply(flags,s['action'])
            elif k=='call' and 'target' in s:stack.append(pc);pc=s['target']
            elif k=='return' and stack:pc=stack.pop()
            elif k=='choice':
                if overrides is None and len(chosen)>=len(route['choices']):
                    return dict(route,choices=chosen),mapping
                opts=s['options']
                fallback=next((j for j,o in enumerate(opts) if o.get('text_id')==4013310),None)
                if fallback is None:fallback=next((j for j,o in enumerate(opts) if o.get('level_variable') and flags.get(o['level_variable'],0)<2),None)
                if fallback is None:fallback=int(opts[0]['text']=='重来')
                c=overrides.get(i,fallback) if overrides is not None else next(it)
                # Explicit original skip options avoid replaying mastered prank
                # loops whose per-visit choices are absent from partial witnesses.
                if overrides is not None and s['source']['file'] in ['seen1008.ss','seen1009.ss']:c=len(opts)-1
                chosen.append(c);mapping[i]=c;flags[s['variable']]=c
                assert len(chosen)<160,'Authored boundary route failed to leave a menu loop'
        raise AssertionError('Authored boundary route failed to finish')
    _,base=replay(final)
    _,dating=replay(old['review_routes']['chapter15.fuko.04042690'])
    _,encounter=replay(old['review_routes']['yoshino.14004620'])
    promise_menu=next(i for i,s in enumerate(steps) if s['kind']=='choice' and s['source']==dict(file='seen1516.ss',line=860))
    after_menu=next(i for i,s in enumerate(steps) if s['kind']=='choice' and s['source']==dict(file='seen1516.ss',line=1033))
    routes={}
    for with_nagisa in (False,True):
        for met_yoshino in (False,True):
            for promise in (False,True):
                choices=base.copy()
                if with_nagisa:
                    choices.update(dating)
                    # Take the original refreshment detour and call Fuko, so
                    # Nagisa's dating witness can also reach the good Fuko end.
                    for i,s in enumerate(steps):
                        if s['kind']=='choice' and s['source']['file']=='seen6423.ss' and s['source']['line'] in [1073,1113]:
                            choices[i]=int(s['source']['line']==1073)
                if met_yoshino:choices.update({i:c for i,c in encounter.items() if steps[i]['source']['file']=='seen7100.ss'})
                choices[promise_menu]=0 if promise else 1;choices[after_menu]=0
                route,_=replay(final,choices)
                routes[str((with_nagisa,met_yoshino,promise))]=route
    return routes


def explore_suffix(steps,old_end):
    """Reuse exact old boundary witnesses and explore only the new suffix."""
    from chapter_explore import explore_native
    from april28_seeds import boundary_seeds
    old=load(BASE_SCORE)
    routes=authored_boundary_routes(old)
    data=boundary_seeds(dict(old,review_routes=routes),steps,batch='may18-witnesses')
    assert all(s['bg']=='KURO' and not s['portraits'] for s in data['seeds']), 'May18 opening must inherit original black stage'
    selected={}
    for fixture,seed in zip(data['fixtures'],data['seeds']):
        key=tuple(seed['flags'].get(v,0) for v in ['@芳野に学生編で出会った','@渚と付き合っている','@風子と付き合う約束した'])
        selected.setdefault(key,(fixture,seed))
    print('May18 concrete original-choice boundary variants',sorted(selected),flush=True)
    fixtures=[];seeds=[]
    for fixture,seed in selected.values():
        for profile in ({},{'@スタッフロール見た':1}):
            item=copy.deepcopy(seed);item['flags'].update(profile)
            fixtures.append(dict(fixture,**profile));seeds.append(item)
    return explore_native(steps,fixtures,observe_from=old_end,seeds=seeds)


def build_chapter(compiler):
    inputs = [BASE_SCORE, BASE_STORY, BASE_LINKS, Path(__file__),
              BASE / 'tools/compile_chapters.py', BASE / 'tools/chapter_dates.py', BASE / 'tools/chapter_explore.py',
              BASE / 'tools/chapter_commands.py', BASE / 'tools/may03.py', BASE / 'tools/chapter_flow.py', BASE/'tools/april28_seeds.py', BASE/'tools/chapter_scope.py',
              BASE / 'tools/chapter_combo.py',
              BASE / 'tools/chapter-explorer/src/main.rs',
              BASE / 'assets/cinematics/provenance.json',
              *[BASE / f'reference/original/scripts/source/{s}.ss' for s in NEW_SCENES + list(RANGES) + HELPER_SOURCES],
              *[BASE / f'reference/original/scripts/source/{s}' for s in ['_CL_forCLANNAD.inc','_CL_sys01.inc','_system_adv.ss']]]

    inputs += [BASE / f'reference/original/scripts/dialogue-zh/{s}.json' for s in NEW_SCENES + list(RANGES) + HELPER_SOURCES]
    inputs += sorted((BASE/'reference/original/localization').glob('text*.csv'))
    h = hashlib.sha256()
    for path in inputs:
        h.update(path.read_bytes())
    cache = BASE / 'artifacts/may18' / f'compiled-{h.hexdigest()}.json'
    cache.parent.mkdir(parents=True, exist_ok=True)
    if cache.is_file():
        data = load(cache)
        return data['story'], data['score'], {tuple(row) for row in data['message_links']}
    story, score = load(BASE_STORY), load(BASE_SCORE)
    links = {tuple(row) for row in load(BASE_LINKS)}
    old_ids = {n['id'] for n in story['nodes']}
    old_terminals = set(score['terminal_messages'])
    old_end = compile_suffix(compiler, story, score)
    print('Checking May 18; reusing verified boundary witnesses and exploring only the new suffix', flush=True)
    result = explore_suffix(score['steps'], old_end)
    from chapter_scope import remove_dormant
    reachable={**{id:None for id in old_ids},**result['routes']}
    removed={n['id'] for n in story['nodes'] if n['id'] not in reachable}
    mapping=[];retained=0
    for step in score['steps']:
        mapping.append(retained)
        retained+=not (step['kind']=='message' and step['node_id'] in removed)
    score['steps'],story['nodes'],excluded=remove_dormant(score['steps'],story['nodes'],reachable)
    result['menu_entries']={(owner,mapping[pc]) for owner,pc in result['menu_entries']}
    result['menu_links']={(owner,option,mapping[pc]) for owner,option,pc in result['menu_links']}
    restored={(n['source']['scene'],n['source']['text_id']) for n in story['nodes'] if n['id'] not in old_ids}
    score['coverage']['excluded_source_messages']=[r for r in score['coverage']['excluded_source_messages']
        if (r['source']['scene'],r['source']['text_id']) not in restored]+excluded
    for node in story['nodes']:
        ident = node['id']
        if ident in old_ids:
            node['alternatives'] = sorted(set(node['alternatives']) | result['edges'].get(ident, set()))
        else:
            state = result['states'][ident]
            node.update(background=state['background'], portraits=state['portraits'], music_resource=state['music'])
            node['alternatives'] = sorted(result['edges'].get(ident, ()))
        node['next'] = None if node.get('choices') else next(iter(node['alternatives']), None)
        if ident in result['choices_at']:
            node['choices'] = [dict(text=o['text'], target=sorted(result['choice_targets'].get((ident, key), {ident}))[0])
                               for key, o in result['choices_at'][ident].items()]
            node['next'] = None
    for ident, route in result['routes'].items():
        if ident in score['review_routes']:
            score['dated_review_routes'][f"{route['day']}:{ident}"] = route
        else:
            score['review_routes'][ident] = route
    score['dated_review_routes'].update(result['dated_routes'])
    links.update(result['message_links'])
    score['menu_entries'] += [dict(owner=owner, menu_id=choice_id(score['steps'][pc]), source=score['steps'][pc]['source'])
                              for owner, pc in sorted(result['menu_entries'])]
    score['menu_links'] += [dict(owner=owner, option_id=option, next_menu_id=choice_id(score['steps'][pc]),
                                 next_source=score['steps'][pc]['source'])
                            for owner, option, pc in sorted(result['menu_links'])]
    from chapter_compat import finished_continuations
    groups = {}
    for i, step in enumerate(score['steps'][:old_end]):
        groups.setdefault((step['source']['file'], step['source']['line']), []).append(i)
    continuations = finished_continuations(load(BASE_SCORE), score['steps'], groups, result['terminal_messages'])
    score['terminal_messages'] = sorted((old_terminals - continuations.keys()) | result['terminal_messages'])
    score['compatible_revisions'].append(dict(fingerprint=MAY17_FINGERPRINT, identity_through=old_end,
                                             finished_cursors=continuations))
    score['coverage']['may18_incremental'] = {key: result[key] for key in ['explored_states', 'executed_events', 'completed', 'maximum_choices']}
    score['coverage'].update(message_count=len(story['nodes']), event_count=len(score['steps']),
                              by_kind=dict(Counter(s['kind'] for s in score['steps'])),
                              active_source_lines=compiler.coverage)
    score['transitions'].update({str(k): v for k, v in compiler.effects.items()
                                  if k in {s.get('effect_id') for s in score['steps'][old_end:]}})
    score['scope'] = 'Dated scope through May18; Fuko original endings reach file end. Ryou/Kyou, Kotomi, Tomoyo and Nagisa original endings stay closed. Stop before After Story and await explicit user confirmation before whole-game completeness inspection.'
    story.update(title='四月十四日—五月十八日', scope=score['scope'])
    score['sources'] += [dict(file=s + '.ss', sha256=hashlib.sha256((BASE / f'reference/original/scripts/source/{s}.ss').read_bytes()).hexdigest())
                         for s in NEW_SCENES + list(RANGES) + HELPER_SOURCES if s + '.ss' not in {r['file'] for r in score['sources']}]
    for field in ['review_routes', 'dated_review_routes']:
        score[field] = dict(sorted(score[field].items()))
    data = dict(story=story, score=score, message_links=sorted(links, key=lambda r: (r[0], r[1], r[2] or -1)))
    cache.write_text(json.dumps(data, ensure_ascii=False) + '\n')
    return story, score, links
