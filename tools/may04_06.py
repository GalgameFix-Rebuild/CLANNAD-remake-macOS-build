"""May 4–6, compiled only after the immutable completed May 3 prefix."""
import copy,hashlib,json,sys
from collections import Counter
from pathlib import Path
from export_timeline import BASE,choice_id
from may03 import fresh_stage_before_messages

NEW_SCENES=[f'seen{role}50{day}' for day in (4,5,6) for role in (1,2,3,4,6)]
RANGES={'seen5430':(3750,6697),'seen6445':(392,409),'seen6444':(1,528),'seen6900':(993,1139),
        'seen4904':(1,681),'seen4999':(1,100000),'seen0444':(1,100000)}
HELPER_SOURCES=['seen9054','seen9999','seen9079','seen9074','seen9078']
BASE_SCORE=BASE/'assets/direction/opening-may03-complete-v5.json'
BASE_STORY=BASE/'assets/story/opening-may03-complete-v5.json'
BASE_LINKS=BASE/'assets/direction/may03-message-links.json'
MAY03_FINGERPRINT='2b19d53e9a250b9f'
def load(path):return json.loads(path.read_text())


def compile_suffix(compiler,story,score):
    from chapter_dates import parse_id,label
    source=sys.modules[type(compiler).__module__];old_end=len(score['steps'])
    compiler.story,compiler.score=story,score;compiler.nodes,compiler.steps=story['nodes'],score['steps']
    compiler.coverage=copy.deepcopy(score['coverage']['active_source_lines'])
    compiler.reuse_message_ids=True;compiler.known_message_nodes={n['id']:n for n in story['nodes']}
    compiler.resumable_pcm = {'SENRITU', 'KYOFU', 'UOO'}
    for scene in NEW_SCENES+list(RANGES):
        compiler.rows[scene]={r['text_id']:r for r in load(BASE/f'reference/original/scripts/dialogue-zh/{scene}.json')['dialogue']}
        if scene not in source.SCENES:source.SCENES.append(scene)
    roots={}
    segments=[(s,s,parse_id('0'+s[-3:]),1,100000) for s in NEW_SCENES]
    segments += [('seen5430:0504','seen5430',34,3750,4638),('seen5430:0505','seen5430',35,4639,6697),
                 ('seen6445:0506','seen6445',36,392,409),('seen6444','seen6444',None,1,528),
                 ('seen6900:09','seen6900',None,993,1139),('seen4904','seen4904',None,1,681),
                 ('seen4999','seen4999',None,1,100000),('seen0444','seen0444',None,1,100000)]
    for key,scene,day,first,last in segments:
        roots[key]=len(compiler.steps)
        compiler.background='CURRENT';compiler.close=False;compiler.pending_voice=None
        compiler.filter_mode,compiler.pending_filter='none',None
        if day is not None:
            compiler.emit('chapter',scene,first,date=label(day)+' · 第'+{34:'二十一',35:'二十二',36:'二十三'}[day]+'章')
        if scene=='seen5430':
            for variable,value in [('@日付月',5),('@日付日',day-30),('@日付曜日',(day-14)%7+1)]:
                compiler.emit('assign',scene,first,variable=variable,value=dict(literal=value))
        if key=='seen6445:0506':
            # The source already faded to black at the previous bounded stop.
            # Reassert that exact state without a new wait on restored saves.
            compiler.scene(scene,first,0,resource='KURO',close=True,update_background=True)
        compiler.compile(scene,first=first,last=last)
        if key=='seen5430:0504':
            compiler.ends.append(compiler.emit('goto',scene,last,target=0,next_scene='seen5430:0505'))
        elif scene=='seen6444':
            compiler.ends.append(compiler.emit('goto',scene,last,target=0,next_scene='seen6444:later-may-montage'))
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
    (BASE/'artifacts/may04-06/compiled-raw.json').write_text(json.dumps(dict(story=story,score=score),ensure_ascii=False)+'\n')
    return old_end


def explore_suffix(steps,old_end):
    from chapter_explore import explore_native
    from april28_seeds import boundary_seeds,merge_observations
    fixtures=[{'@ラップ回数':n} for n in range(8)]
    fixtures += [dict({'@ラップ回数':0,'@智代コンボパーフェクト':1,'@トゥルーエンドを見た':1,'@春原変形レベル':level},**extra)
                 for extra in ({},{'@風子マスター':1}) for level in range(3)]
    fixtures += [dict(f,**{'@風子シナリオをクリアした':1,'@光':light}) for f in fixtures.copy() for light in (0,1)]
    result=explore_native(steps,fixtures,observe_from=old_end,conditional=True)
    data=boundary_seeds(load(BASE_SCORE),steps,batch='may04-06')
    extra=explore_native(steps,data['fixtures'],observe_from=old_end,seeds=data['seeds'])
    result=merge_observations(result,extra)
    # These persisted clear/gain flags are untouched and unread throughout the
    # old prefix, so the same concrete old witnesses remain valid profiles.
    globals_=['@有紀寧シナリオをクリアした','@有紀寧の光ゲットした']
    for flag in globals_:
        assert not any(s.get('variable')==flag or any(s.get(side,{}).get('variable')==flag for side in ['left','right']) for s in steps[:old_end])
    ef=[];es=[]
    for fixture,seed in zip(data['fixtures'],data['seeds'],strict=True):
        if steps[seed['pc']]['source']['file']!='seen5430.ss':continue
        for profile in [{globals_[0]:1,globals_[1]:1},{globals_[1]:1}]:
            f=dict(fixture,**profile);s=copy.deepcopy(seed);s['flags'].update(profile);ef.append(f);es.append(s)
    assert es
    return merge_observations(result,explore_native(steps,ef,observe_from=old_end,seeds=es))


def build_chapter(compiler):
    inputs = [BASE_SCORE, BASE_STORY, BASE_LINKS, Path(__file__),
              BASE / 'tools/compile_chapters.py', BASE / 'tools/chapter_dates.py', BASE / 'tools/chapter_explore.py',
              BASE / 'tools/chapter_commands.py', BASE / 'tools/may03.py', BASE / 'tools/chapter_flow.py', BASE/'tools/april28_seeds.py', BASE/'tools/chapter_scope.py',
              BASE / 'tools/chapter-explorer/src/main.rs',
              BASE / 'assets/cinematics/provenance.json',
              *[BASE / f'reference/original/scripts/source/{s}.ss' for s in NEW_SCENES + list(RANGES) + HELPER_SOURCES],
              *[BASE / f'reference/original/scripts/source/{s}' for s in ['_CL_forCLANNAD.inc','_CL_sys01.inc','_system_adv.ss']]]

    inputs += [BASE / f'reference/original/scripts/dialogue-zh/{s}.json' for s in NEW_SCENES + list(RANGES)]
    inputs += sorted((BASE/'reference/original/localization').glob('text*.csv'))
    h = hashlib.sha256()
    for path in inputs:
        h.update(path.read_bytes())
    cache = BASE / 'artifacts/may04-06' / f'compiled-{h.hexdigest()}.json'
    cache.parent.mkdir(parents=True, exist_ok=True)
    if cache.is_file():
        data = load(cache)
        return data['story'], data['score'], {tuple(row) for row in data['message_links']}
    story, score = load(BASE_STORY), load(BASE_SCORE)
    links = {tuple(row) for row in load(BASE_LINKS)}
    old_ids = {n['id'] for n in story['nodes']}
    old_terminals = set(score['terminal_messages'])
    old_end = compile_suffix(compiler, story, score)
    print('Checking May 4–6; reconstructing only required historical flags and omitting old stage observations', flush=True)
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
    # One May 3 terminal message serves both Tomoyo's May 4 and skipped-day
    # May 5 paths. Resume at its pure tail dispatch, keeping the live flag.
    dispatch = next(i for i,s in enumerate(score['steps'][:old_end])
                    if s['kind']=='branch' and s['source']==dict(file='seen2503.ss',line=1086))
    if 'chapter20.tomoyo.05053810' in continuations:
        continuations['chapter20.tomoyo.05053810'] = dispatch
    score['terminal_messages'] = sorted((old_terminals - continuations.keys()) | result['terminal_messages'])
    score['compatible_revisions'].append(dict(fingerprint=MAY03_FINGERPRINT, identity_through=old_end,
                                             finished_cursors=continuations))
    # The May 1–2 build already ended at this Nagisa loss bridge. May 3
    # left that stop closed, so its older revision also needs the newly
    # opened continuation rather than its former end-of-score cursor.
    loss = 'nagisa-may-departure.18111700'
    earlier = next(r for r in score['compatible_revisions'] if r['fingerprint']=='f485aeb85a0fbc48')
    earlier['finished_cursors'][loss] = continuations[loss]
    score['coverage']['may04_06_incremental'] = {key: result[key] for key in ['explored_states', 'executed_events', 'completed', 'maximum_choices']}
    score['coverage'].update(message_count=len(story['nodes']), event_count=len(score['steps']),
                              by_kind=dict(Counter(s['kind'] for s in score['steps'])),
                              active_source_lines=compiler.coverage)
    score['transitions'].update({str(k): v for k, v in compiler.effects.items()
                                  if k in {s.get('effect_id') for s in score['steps'][old_end:]}})
    score['scope'] = 'Complete April 14–May 6; route-specific May 7/8 boundaries; Ryou, Yukine and Kotomi conditional endings; Nagisa later-May montage remains bounded.'
    story.update(title='四月十四日—五月六日', scope=score['scope'])
    score['sources'] += [dict(file=s + '.ss', sha256=hashlib.sha256((BASE / f'reference/original/scripts/source/{s}.ss').read_bytes()).hexdigest())
                         for s in NEW_SCENES + list(RANGES) + HELPER_SOURCES if s + '.ss' not in {r['file'] for r in score['sources']}]
    for field in ['review_routes', 'dated_review_routes']:
        score[field] = dict(sorted(score[field].items()))
    data = dict(story=story, score=score, message_links=sorted(links, key=lambda r: (r[0], r[1], r[2] or -1)))
    cache.write_text(json.dumps(data, ensure_ascii=False) + '\n')
    return story, score, links
