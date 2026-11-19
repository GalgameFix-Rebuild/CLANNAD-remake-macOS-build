"""Compile April 28 against the completed, immutable April 27 export."""
import copy
import hashlib
import json
import sys
from collections import Counter
from pathlib import Path

from export_timeline import BASE, choice_id

DAY = 28
DATE_ID = '0428'
REVIEW_GROUP = 16
APRIL27_FINGERPRINT = '71957f3b0a5b1c3b'
APRIL26_FINGERPRINT = 'b19aa43b024cb295'
NEW_SCENES = [f'seen{i}428' for i in range(7)] + ['seen6728', 'seen1008']
RANGES = {'seen6900': (739, 853), 'seen7400': (8117, 8879)}
BASE_SCORE = BASE / 'assets/direction/opening-april27-complete-v5.json'
BASE_STORY = BASE / 'assets/story/opening-april27-complete-v5.json'
BASE_LINKS = BASE / 'assets/direction/april27-message-links.json'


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
    source = sys.modules[type(compiler).__module__]
    old_end = len(score['steps'])
    compiler.story, compiler.score = story, score
    compiler.nodes, compiler.steps = story['nodes'], score['steps']
    compiler.coverage = copy.deepcopy(score['coverage']['active_source_lines'])
    for scene in NEW_SCENES:
        compiler.rows[scene] = {r['text_id']: r for r in load(
            BASE / f'reference/original/scripts/dialogue-zh/{scene}.json')['dialogue']}
        if scene not in source.SCENES:
            source.SCENES.append(scene)
    if 'seen0001' not in source.SCENES:
        source.SCENES.append('seen0001')
    compiler.rows['seen0001'] = {r['text_id']: r for r in load(
        BASE / 'reference/original/scripts/dialogue-zh/seen0001.json')['dialogue']}
    roots = {}
    for scene in NEW_SCENES + list(RANGES):
        roots[scene] = len(compiler.steps)
        compiler.background = 'CURRENT'
        compiler.close = False
        compiler.pending_voice = None
        compiler.filter_mode, compiler.pending_filter = 'none', None
        if scene in NEW_SCENES and scene != 'seen1008':
            compiler.emit('chapter', scene, 1, date='4月28日 · 第十五章')
        first, last = RANGES.get(scene, (1, 100000))
        compiler.compile(scene, first=first, last=last)
        if scene == 'seen7400':
            compiler.ends.append(compiler.emit('goto', scene, last, target=0,
                                               next_scene=scene + ':bounded-end'))
    for call, scene, entry in compiler.calls:
        if scene == 'seen0001' and entry == 2 and (scene, '#Z02') not in compiler.labels:
            compiler.labels[(scene, '#Z02')] = len(compiler.steps)
            compiler.scene(scene, 168, 0, portraits=['CGBT14'], resource='CURRENT', close=False)
            compiler.statement(scene, 173, '@KOE(000100080,017)')
            compiler.statement(scene, 174, '@mes(16000130,【ボタン】,「ぷひーーー」)')
            compiler.emit('portrait_motion', scene, 206, motion='spin', duration_ms=540)
            compiler.emit('sound', scene, 207, resource='SWING', channel=0)
            compiler.emit('message_gate', scene, 218)
            compiler.emit('portrait_motion', scene, 224, motion='reset', duration_ms=0)
            compiler.scene(scene, 231, 0, portraits=[], resource='CURRENT', close=False)
            compiler.emit('return', scene, 233)
        label = (scene, f'#Z{entry:02d}')
        if label in compiler.labels:
            call['target'] = compiler.labels[label]
        else:
            call['target'] = next(s['target'] for s in score['steps'][:old_end]
                                  if s['kind'] == 'call' and s.get('scene_file') == scene
                                  and s.get('entry', 0) == entry and 'target' in s)
    for step, label in compiler.fixups:
        step['target'] = compiler.labels[label]
    for step in compiler.ends:
        step['target'] = len(compiler.steps)
    entries = []
    for s in compiler.steps[:old_end]:
        if s['kind'] == 'goto' and s['target'] == old_end:
            scene = s.get('next_scene')
            if scene in roots:
                s['target'] = roots[scene]
                entries.append(s['target'])
            elif scene == 'seen7400:bounded-end':
                s['target'] = roots['seen7400']
                entries.append(s['target'])
            else:
                s['target'] = len(compiler.steps)
    fresh_stage_before_messages(compiler.steps, entries)
    return old_end


def explore_suffix(steps, old_end):
    from chapter_explore import explore_native
    fixtures=[{'@ラップ回数':n} for n in range(8)]
    fixtures += [dict({'@ラップ回数':0,'@智代コンボパーフェクト':1,'@トゥルーエンドを見た':1,'@春原変形レベル':level}, **extra)
                 for extra in ({}, {'@風子マスター':1}) for level in range(3)]
    result=explore_native(steps,fixtures,observe_from=old_end,conditional=True)
    from april28_seeds import boundary_seeds,merge_observations
    data=boundary_seeds(load(BASE_SCORE),steps)
    extra=explore_native(steps,data['fixtures'],observe_from=old_end,seeds=data['seeds'])
    return merge_observations(result,extra)


def retain_preview_saves(story, score, old_end):
    """Retire the local preview while retaining its saved positions and history."""
    legacy=load(BASE/'assets/story/april28-placeholder.json')
    starts={s.get('next_scene'):s['target'] for s in score['steps'][:old_end] if s['kind']=='goto'}
    first={'main':'chapter15.68140','fuko':'chapter15.fuko.04040940','tomoyo':'chapter15.tomoyo.05041720',
           'ryou':'chapter15.ryou.02043650','kotomi':'chapter15.kotomi.03044750','yukine':'chapter15.yukine.08025600',
           'nagisa':'fantasy.01004420','mei':'mei.07027060'}
    aliases={};restarts={};roots={}
    for r in legacy['routes']:
        key=r['id'];root=starts[r['boundary']];roots[f'april28_{key}.ss']=root
        for suffix in ['entry']+(['a','b'] if key=='main' else []):
            ident=f'chapter15.{key}.{suffix}'
            aliases[ident]=first[key];restarts[ident]=[first[key],root]
    story['node_aliases']=aliases
    score['compatible_revisions'].append(dict(fingerprint=legacy['legacy_preview_fingerprint'],identity_through=old_end,
        tail_cursors=[roots[file] for file in legacy['legacy_tail_sources']],message_restarts=restarts,
        finished_cursors={r['from'][0]:starts[r['boundary']] for r in legacy['routes']}))


def build_chapter(compiler):
    inputs = [BASE_SCORE, BASE_STORY, BASE_LINKS, Path(__file__),
              BASE / 'tools/compile_chapters.py', BASE / 'tools/chapter_explore.py',
              BASE / 'tools/chapter_commands.py', BASE / 'tools/chapter_flow.py', BASE/'tools/april28_seeds.py', BASE/'tools/chapter_scope.py',
              BASE / 'tools/chapter-explorer/src/main.rs', BASE/'assets/story/april28-placeholder.json',
              *[BASE / f'reference/original/scripts/source/{s}.ss' for s in NEW_SCENES + list(RANGES)]]
    h = hashlib.sha256()
    for path in inputs:
        h.update(path.read_bytes())
    cache = BASE / 'artifacts/april28' / f'compiled-{h.hexdigest()}.json'
    if cache.is_file():
        data = load(cache)
        return data['story'], data['score'], {tuple(row) for row in data['message_links']}
    story, score = load(BASE_STORY), load(BASE_SCORE)
    links = {tuple(row) for row in load(BASE_LINKS)}
    old_ids = {n['id'] for n in story['nodes']}
    old_terminals = set(score['terminal_messages'])
    old_end = compile_suffix(compiler, story, score)
    print('Checking April 28; reconstructing only required historical flags and omitting old stage observations', flush=True)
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
    groups = {}
    for i, step in enumerate(score['steps']):
        groups.setdefault((step['source']['file'], step['source']['line']), []).append(i)
    continuations = finished_continuations(load(BASE_SCORE), score['steps'], groups, result['terminal_messages'])
    score['terminal_messages'] = sorted((old_terminals - continuations.keys()) | result['terminal_messages'])
    score['compatible_revisions'].append(dict(fingerprint=APRIL27_FINGERPRINT, identity_through=old_end,
                                             finished_cursors=continuations))
    for revision in score['compatible_revisions']:
        if revision['fingerprint'] == APRIL26_FINGERPRINT:
            revision['finished_cursors'].update({key: val for key, val in continuations.items()
                                                 if score['review_routes'][key]['day'] == 26})
    score['coverage']['april28_incremental'] = {key: result[key] for key in ['explored_states', 'executed_events', 'completed', 'maximum_choices']}
    score['coverage'].update(message_count=len(story['nodes']), event_count=len(score['steps']),
                              by_kind=dict(Counter(s['kind'] for s in score['steps'])),
                              active_source_lines=compiler.coverage)
    score['transitions'].update({str(k): v for k, v in compiler.effects.items()
                                  if k in {s.get('effect_id') for s in score['steps'][old_end:]}})
    score['scope'] = 'Complete April 14–28 with route-specific April 29/30 boundaries.'
    story.update(title='四月十四日—四月二十八日', scope=score['scope'])
    score['sources'] += [dict(file=s + '.ss', sha256=hashlib.sha256((BASE / f'reference/original/scripts/source/{s}.ss').read_bytes()).hexdigest())
                         for s in NEW_SCENES if s + '.ss' not in {r['file'] for r in score['sources']}]
    retain_preview_saves(story,score,old_end)
    for field in ['review_routes', 'dated_review_routes']:
        score[field] = dict(sorted(score[field].items()))
    data = dict(story=story, score=score, message_links=sorted(links, key=lambda r: (r[0], r[1], r[2] or -1)))
    cache.write_text(json.dumps(data, ensure_ascii=False) + '\n')
    return story, score, links
