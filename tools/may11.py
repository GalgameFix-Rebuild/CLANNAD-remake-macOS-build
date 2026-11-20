"""Compile the five May 11 route scripts against the immutable May 10 export."""
import copy,hashlib,json,sys
from collections import Counter
from pathlib import Path
from export_timeline import BASE,choice_id
from may03 import fresh_stage_before_messages

DAY=41
DATE_ID='0511'
REVIEW_GROUP=29
NEW_SCENES=[f'seen{role}511' for role in (1,2,3,4,6)]
RANGES={'seen6900':(1140,1293)}
HELPER_SOURCES=['seen4999','seen9071']
BASE_SCORE=BASE/'assets/direction/opening-may10-complete-v5.json'
BASE_STORY=BASE/'assets/story/opening-may10-complete-v5.json'
BASE_LINKS=BASE/'assets/direction/may10-message-links.json'
MAY10_FINGERPRINT='875e3c2fe2cb5f4f'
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
    compiler.bounded_next_scenes={'seen1512','seen2513','seen3512','seen4512','seen6512'}
    # Reuse the existing Kotomi bad epilogue for May 11's stop branch.
    # Resolve its authored entry in the immutable prefix instead of duplicating it.
    for scene in HELPER_SOURCES:
        if scene not in source.SCENES:source.SCENES.append(scene)
    roots={}
    for scene in NEW_SCENES+list(RANGES):
        compiler.rows[scene]={r['text_id']:r for r in load(BASE/f'reference/original/scripts/dialogue-zh/{scene}.json')['dialogue']}
        if scene not in source.SCENES:source.SCENES.append(scene)
        roots[scene]=len(compiler.steps)
        compiler.background='CURRENT';compiler.close=False;compiler.pending_voice=None
        compiler.filter_mode,compiler.pending_filter='none',None
        if scene in NEW_SCENES:
            compiler.emit('chapter',scene,1,date=label(DAY)+' · 第二十八章')
        first,last=RANGES.get(scene,(1,100000))
        compiler.compile(scene,first=first,last=last)
    def old_entry(scene,label):
        line=next(line for line,text in source.tokens(scene) if text==label)
        found=next((i for i,s in enumerate(score['steps'][:old_end]) if s['source']['file']==scene+'.ss' and s['source']['line']>=line),None)
        assert found is not None,('Missing called entry',scene,label,line)
        return found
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
    (BASE/'artifacts/may11/compiled-raw.json').write_text(json.dumps(dict(story=story,score=score),ensure_ascii=False)+'\n')
    return old_end


def explore_suffix(steps, old_end):
    from chapter_explore import explore_native
    fixtures=[{'@ラップ回数':n} for n in range(8)]
    fixtures += [dict({'@ラップ回数':0,'@智代コンボパーフェクト':1,'@トゥルーエンドを見た':1,'@春原変形レベル':level}, **extra)
                 for extra in ({}, {'@風子マスター':1}) for level in range(3)]
    fixtures += [dict(f, **{'@風子シナリオをクリアした': 1, '@光': light}) for f in fixtures.copy() for light in (0, 1)]
    result=explore_native(steps,fixtures,observe_from=old_end,conditional=True)
    from april28_seeds import boundary_seeds,merge_observations
    old=load(BASE_SCORE)
    data=copy.deepcopy(boundary_seeds(old,steps,batch="may11"))
    # Canonical old message witnesses used the first April26 lunch option.
    # Reconstruct the other authored lunch option before the new Yukimura-
    # clear branch reads its saved encounter flag. Never invent that flag.
    route=copy.deepcopy(old['review_routes']['chapter27.tomoyo.05070610'])
    lunch=old['review_routes']['chapter13.tomoyo.05040140']
    assert route['initial_flags']==lunch['initial_flags']
    prefix=lunch['choices'];assert prefix[:-1]==route['choices'][:len(prefix)-1]
    route['choices']=prefix+route['choices'][len(prefix):]
    only_tomoyo=list(steps)
    for i,before in enumerate(old['steps']):
        if before['kind']=='goto' and before['target']==old_end and steps[i].get('next_scene')!='seen2511':
            only_tomoyo[i]=dict(steps[i],target=len(steps))
    lunch_data=boundary_seeds(dict(old,review_routes={'authored-lunch-boundary':route}),only_tomoyo,batch='may11-lunch')
    assert lunch_data['seeds'] and all(s['flags'].get('@智代シナリオで幸村と出会った')==1 for s in lunch_data['seeds'])
    data['fixtures']+=lunch_data['fixtures'];data['seeds']+=lunch_data['seeds']
    # These route-clear flags are first read in this new day. Boundary witnesses
    # cover both original global-clear states without revisiting old art/text.
    for flag in ['@美佐枝シナリオをクリアした','@ことみシナリオをクリアした','@幸村シナリオをクリアした']:
        assert not any(flag in str(s) for s in steps[:old_end]),flag
    for fixture,seed in list(zip(data['fixtures'],data['seeds'])):
        scene=steps[seed['pc']]['source']['file']
        variants=([{'@美佐枝シナリオをクリアした':1},{'@幸村シナリオをクリアした':1},
                   {'@美佐枝シナリオをクリアした':1,'@幸村シナリオをクリアした':1}]
                  if scene=='seen2511.ss' else [{'@ことみシナリオをクリアした':1}] if scene=='seen4511.ss' else [])
        for flags in variants:
            extra_fixture=copy.deepcopy(fixture);extra_seed=copy.deepcopy(seed)
            extra_fixture.update(flags);extra_seed['flags'].update(flags)
            data['fixtures'].append(extra_fixture);data['seeds'].append(extra_seed)
    extra=explore_native(steps,data['fixtures'],observe_from=old_end,seeds=data['seeds'])
    return merge_observations(result,extra)


def build_chapter(compiler):
    inputs = [BASE_SCORE, BASE_STORY, BASE_LINKS, Path(__file__),
              BASE/'assets/direction/opening-may08-complete-v5.json',
              BASE/'assets/direction/opening-may09-complete-v5.json',
              BASE / 'tools/compile_chapters.py', BASE / 'tools/chapter_dates.py', BASE / 'tools/chapter_explore.py',
              BASE / 'tools/chapter_commands.py', BASE / 'tools/may03.py', BASE / 'tools/chapter_flow.py', BASE/'tools/april28_seeds.py', BASE/'tools/chapter_scope.py',
              BASE / 'tools/chapter_combo.py',
              BASE / 'tools/chapter-explorer/src/main.rs',
              BASE / 'assets/cinematics/provenance.json',
              *[BASE / f'reference/original/scripts/source/{s}.ss' for s in NEW_SCENES + list(RANGES) + HELPER_SOURCES],
              *[BASE / f'reference/original/scripts/source/{s}' for s in ['_CL_forCLANNAD.inc','_CL_sys01.inc','_system_adv.ss']]]

    inputs += [BASE / f'reference/original/scripts/dialogue-zh/{s}.json' for s in NEW_SCENES + list(RANGES)]
    inputs += sorted((BASE/'reference/original/localization').glob('text*.csv'))
    h = hashlib.sha256()
    for path in inputs:
        h.update(path.read_bytes())
    cache = BASE / 'artifacts/may11' / f'compiled-{h.hexdigest()}.json'
    cache.parent.mkdir(parents=True, exist_ok=True)
    if cache.is_file():
        data = load(cache)
        return data['story'], data['score'], {tuple(row) for row in data['message_links']}
    story, score = load(BASE_STORY), load(BASE_SCORE)
    links = {tuple(row) for row in load(BASE_LINKS)}
    old_ids = {n['id'] for n in story['nodes']}
    old_terminals = set(score['terminal_messages'])
    old_end = compile_suffix(compiler, story, score)
    print('Checking May 11; reconstructing only required historical flags and omitting old stage observations', flush=True)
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
    score['compatible_revisions'].append(dict(fingerprint=MAY10_FINGERPRINT, identity_through=old_end,
                                             finished_cursors=continuations))
    # Fuko has no May9/10 script. Reconnect its skipped boundary for saves
    # written by either earlier build, using the original source cursor.
    for filename,fingerprint in [('opening-may08-complete-v5.json','5f3141aedf064086'),('opening-may09-complete-v5.json','e29bd1f1f7331744')]:
        revision=next(r for r in score['compatible_revisions'] if r['fingerprint']==fingerprint)
        revision['finished_cursors'].update(finished_continuations(
            load(BASE/'assets/direction'/filename),score['steps'],groups,score['terminal_messages']))
    score['coverage']['may11_incremental'] = {key: result[key] for key in ['explored_states', 'executed_events', 'completed', 'maximum_choices']}
    score['coverage'].update(message_count=len(story['nodes']), event_count=len(score['steps']),
                              by_kind=dict(Counter(s['kind'] for s in score['steps'])),
                              active_source_lines=compiler.coverage)
    score['transitions'].update({str(k): v for k, v in compiler.effects.items()
                                  if k in {s.get('effect_id') for s in score['steps'][old_end:]}})
    score['scope'] = 'Complete April 14–May 11; Fuko/Ryou/Kotomi/Nagisa stop before May 12, Tomoyo skips to May 13; existing endings remain bounded.'
    story.update(title='四月十四日—五月十一日', scope=score['scope'])
    score['sources'] += [dict(file=s + '.ss', sha256=hashlib.sha256((BASE / f'reference/original/scripts/source/{s}.ss').read_bytes()).hexdigest())
                         for s in NEW_SCENES + list(RANGES) + HELPER_SOURCES if s + '.ss' not in {r['file'] for r in score['sources']}]
    for field in ['review_routes', 'dated_review_routes']:
        score[field] = dict(sorted(score[field].items()))
    data = dict(story=story, score=score, message_links=sorted(links, key=lambda r: (r[0], r[1], r[2] or -1)))
    cache.write_text(json.dumps(data, ensure_ascii=False) + '\n')
    return story, score, links
