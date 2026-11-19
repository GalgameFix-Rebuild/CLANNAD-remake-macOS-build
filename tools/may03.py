"""Compile May 3 against the immutable May 2 export."""
import copy
import hashlib
import json
import sys
from collections import Counter
from pathlib import Path

from export_timeline import BASE, choice_id

DAY = 33
DATE_ID = '0503'
REVIEW_GROUP = 21
NEW_SCENES = [f'seen{role}503' for role in (1, 2, 3, 4, 6)]
RANGES = {'seen5430': (2845, 3749)}
HELPER_SOURCES = ['seen9074', 'seen9078']
BASE_SCORE = BASE / 'assets/direction/opening-may02-complete-v5.json'
BASE_STORY = BASE / 'assets/story/opening-may02-complete-v5.json'
BASE_LINKS = BASE / 'assets/direction/may02-message-links.json'

MAY02_FINGERPRINT = json.loads((BASE/'assets/story/may03-scope.json').read_text())['previous_fingerprint']



def load(path):
    return json.loads(path.read_text())


def fresh_stage_before_messages(steps, entries):
    """Prefix stage can be omitted only when every new entry replaces it."""
    for entry in entries:
        work = [(entry, False, False, False, False, ())]
        visited = set()
        while work:
            state = work.pop()
            if state in visited:
                continue
            visited.add(state)
            pc, bg, prepared, portraits, music, stack = state
            if pc >= len(steps):
                continue
            s = steps[pc]
            kind = s['kind']
            pc += 1
            if kind == 'message':
                assert bg and portraits, ('Inherited prefix stage', s['source'])
                continue
            if kind == 'prepare_scene':
                prepared = True
            elif kind == 'scene':
                bg = s['resource'] != 'CURRENT' or prepared or bg
                portraits = True
                if s.get('update_background'):
                    prepared = bg
            elif kind == 'music':
                music = True
            elif kind == 'call' and 'target' in s:
                stack = (*stack, pc)
                pc = s['target']
            elif kind == 'return' and stack:
                pc, stack = stack[-1], stack[:-1]
            elif kind == 'goto':
                pc = s['target']
            elif kind == 'branch':
                work.append((s['false_target'], bg, prepared, portraits, music, stack))
            work.append((pc, bg, prepared, portraits, music, stack))


def compile_suffix(compiler, story, score):
    from chapter_dates import label, parse_id, month_day
    source = sys.modules[type(compiler).__module__]
    old_end = len(score['steps'])
    compiler.story, compiler.score = story, score
    compiler.nodes, compiler.steps = story['nodes'], score['steps']
    compiler.coverage = copy.deepcopy(score['coverage']['active_source_lines'])
    for scene in NEW_SCENES + list(RANGES) + ['seen0001']:
        compiler.rows[scene] = {r['text_id']: r for r in load(
            BASE / f'reference/original/scripts/dialogue-zh/{scene}.json')['dialogue']}
        if scene not in source.SCENES: source.SCENES.append(scene)
    roots = {}
    segments = [(s, s, 33, 1, 100000) for s in NEW_SCENES]
    segments += [('seen5430:0503', 'seen5430', 33, 2845, 3749)]
    for key, scene, day, first, last in segments:
        roots[key] = len(compiler.steps)
        compiler.background = 'CURRENT'
        compiler.close = False
        compiler.pending_voice = None
        compiler.filter_mode, compiler.pending_filter = 'none', None
        compiler.emit('chapter', scene, first, date='5月3日 · 第二十章')
        if scene == 'seen5430':
            # This route suppresses calendars and follows natural days rather
            # than the holiday dates of the other routes. Keep ordinal 33 for
            # navigation without displaying an invented holiday calendar.
            for variable, value in [('@日付月',5),('@日付日',3),('@日付曜日',6)]:
                compiler.emit('assign',scene,first,variable=variable,value=dict(literal=value))
            ts = [(2845,'IF(@有紀寧を起こした==0)'), (2845,'{')]
            ts += source.tokens(scene, 2845, 2873)
            ts += [(2874,'}'), (2937,'ELSE'), (2937,'{')]
            ts += source.tokens(scene, 2937, 2955)
            ts += [(2956,'}')] + source.tokens(scene, 2958, 3749)
            end=compiler.block(ts,0,scene,False)
            assert end==len(ts)
            compiler.ends.append(compiler.emit('goto',scene,last,target=0,next_scene='seen5430:0504'))
        else:
            compiler.compile(scene, first=first, last=last)
    for call, scene, entry in compiler.calls:
        key=(scene,f'#Z{entry:02d}')
        if key in compiler.labels:call['target']=compiler.labels[key]
        else:
            call['target']=next(s['target'] for s in score['steps'][:old_end]
                               if s['kind']=='call' and s.get('scene_file')==scene
                               and s.get('entry',0)==entry and 'target' in s)
    for step, key in compiler.fixups:
        step['target']=compiler.labels[key]
    for step in compiler.ends:
        step['target']=roots.get(step.get('next_scene'),len(compiler.steps))
    entries=[]
    for step in compiler.steps[:old_end]:
        if step['kind']=='goto' and step['target']==old_end:
            key=step.get('next_scene')
            # Future boundaries and completed endings remain terminal.
            step['target']=roots.get(key,len(compiler.steps))
            if step['target']<len(compiler.steps):entries.append(step['target'])
    fresh_stage_before_messages(compiler.steps,entries)
    (BASE/'artifacts/may03/compiled-raw.json').write_text(json.dumps(dict(story=story,score=score),ensure_ascii=False)+'\n')
    return old_end


def explore_suffix(steps, old_end):
    from chapter_explore import explore_native
    fixtures=[{'@ラップ回数':n} for n in range(8)]
    fixtures += [dict({'@ラップ回数':0,'@智代コンボパーフェクト':1,'@トゥルーエンドを見た':1,'@春原変形レベル':level}, **extra)
                 for extra in ({}, {'@風子マスター':1}) for level in range(3)]
    fixtures += [dict(f, **{'@風子シナリオをクリアした': 1, '@光': light}) for f in fixtures.copy() for light in (0, 1)]
    result=explore_native(steps,fixtures,observe_from=old_end,conditional=True)
    from april28_seeds import boundary_seeds,merge_observations
    data=boundary_seeds(load(BASE_SCORE),steps,batch="may03")
    extra=explore_native(steps,data['fixtures'],observe_from=old_end,seeds=data['seeds'])
    return merge_observations(result,extra)


def build_chapter(compiler):
    inputs = [BASE_SCORE, BASE_STORY, BASE_LINKS, Path(__file__),
              BASE / 'tools/compile_chapters.py', BASE / 'tools/chapter_dates.py', BASE / 'tools/chapter_explore.py',
              BASE / 'tools/chapter_commands.py', BASE / 'tools/chapter_flow.py', BASE/'tools/april28_seeds.py', BASE/'tools/chapter_scope.py',
              BASE / 'tools/chapter-explorer/src/main.rs',
              BASE / 'assets/cinematics/provenance.json',
              *[BASE / f'reference/original/scripts/source/{s}.ss' for s in NEW_SCENES + list(RANGES) + HELPER_SOURCES],
              *[BASE / f'reference/original/scripts/source/{s}' for s in ['_CL_forCLANNAD.inc','_CL_sys01.inc','_system_adv.ss']]]

    inputs += [BASE / f'reference/original/scripts/dialogue-zh/{s}.json' for s in NEW_SCENES + list(RANGES)]
    inputs += sorted((BASE/'reference/original/localization').glob('text*.csv'))
    h = hashlib.sha256()
    for path in inputs:
        h.update(path.read_bytes())
    cache = BASE / 'artifacts/may03' / f'compiled-{h.hexdigest()}.json'
    cache.parent.mkdir(parents=True, exist_ok=True)
    if cache.is_file():
        data = load(cache)
        return data['story'], data['score'], {tuple(row) for row in data['message_links']}
    story, score = load(BASE_STORY), load(BASE_SCORE)
    links = {tuple(row) for row in load(BASE_LINKS)}
    old_ids = {n['id'] for n in story['nodes']}
    old_terminals = set(score['terminal_messages'])
    old_end = compile_suffix(compiler, story, score)
    print('Checking May 3; reconstructing only required historical flags and omitting old stage observations', flush=True)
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
    score['coverage']['excluded_source_messages']+=excluded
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
    # Only the immutable prefix identifies an old boundary. Newly compiled
    # branches reuse source lines 2845/2937 and would otherwise overwrite a
    # finished cursor with a point after the date prefix or after the branch.
    groups = {}
    for i, step in enumerate(score['steps'][:old_end]):
        groups.setdefault((step['source']['file'], step['source']['line']), []).append(i)
    continuations = finished_continuations(load(BASE_SCORE), score['steps'], groups, result['terminal_messages'])
    assert all(score['steps'][continuations[ident]]['kind'] == 'chapter'
               for ident in ['chapter17.yukine.08038910', 'chapter17.yukine.08039150'])
    score['terminal_messages'] = sorted((old_terminals - continuations.keys()) | result['terminal_messages'])
    score['compatible_revisions'].append(dict(fingerprint=MAY02_FINGERPRINT, identity_through=old_end,
                                             finished_cursors=continuations))
    score['coverage']['may03_incremental'] = {key: result[key] for key in ['explored_states', 'executed_events', 'completed', 'maximum_choices']}
    score['coverage'].update(message_count=len(story['nodes']), event_count=len(score['steps']),
                              by_kind=dict(Counter(s['kind'] for s in score['steps'])),
                              active_source_lines=compiler.coverage)
    score['transitions'].update({str(k): v for k, v in compiler.effects.items()
                                  if k in {s.get('effect_id') for s in score['steps'][old_end:]}})
    score['scope'] = 'Complete April 14–May 3 with route-specific May 4/5 boundaries, Nagisa loss path still stopped before May 6, Mei ending and Yukine fourth undated day.'
    story.update(title='四月十四日—五月三日', scope=score['scope'])
    score['sources'] += [dict(file=s + '.ss', sha256=hashlib.sha256((BASE / f'reference/original/scripts/source/{s}.ss').read_bytes()).hexdigest())
                         for s in NEW_SCENES + list(RANGES) + HELPER_SOURCES if s + '.ss' not in {r['file'] for r in score['sources']}]
    for field in ['review_routes', 'dated_review_routes']:
        score[field] = dict(sorted(score[field].items()))
    data = dict(story=story, score=score, message_links=sorted(links, key=lambda r: (r[0], r[1], r[2] or -1)))
    cache.write_text(json.dumps(data, ensure_ascii=False) + '\n')
    return story, score, links
