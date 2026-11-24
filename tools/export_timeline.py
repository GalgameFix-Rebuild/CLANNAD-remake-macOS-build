"""Small scene/choice catalog for a future player-facing route tree.

The chapter compiler supplies observed message connections. This exporter
groups those connections into navigation points; story execution and state
restoration remain the responsibility of the existing runtime.
"""
from __future__ import annotations

import argparse
import bisect
import hashlib
import json
from collections import defaultdict
from pathlib import Path
from chapter_dates import date_id, review_key

BASE = Path(__file__).resolve().parents[1]
TIMELINE_PATH = Path('assets/story/timeline.json')
INPUTS = {'story': 'assets/story/opening.json', 'score': 'assets/direction/opening.json',
          'scenes': 'assets/story/timeline-scenes.json'}


def json_text(data):
    return json.dumps(data, ensure_ascii=False, indent=2) + '\n'


def digest(data):
    return hashlib.sha256(json_text(data).encode('utf-8')).hexdigest()


def choice_id(step):
    script = step['source']['file'].removesuffix('.ss')
    return 'choice.' + script + '.' + '.'.join(f'{i:08d}' for i in sorted(o['text_id'] for o in step['options']))


def option_id(script, text_id):
    return f'option.{script}.{text_id:08d}'


def scene_membership(story, metadata):
    messages = {m['id']: m for m in story['nodes']}
    anchors = defaultdict(list)
    explicit = {}
    assert len({s['id'] for s in metadata['scenes']}) == len(metadata['scenes'])
    for scene in metadata['scenes']:
        entry = messages[scene['entry_message']]
        assert entry['source']['scene'] == scene['script'], scene
        if 'message_ids' in scene:
            for ident in scene['message_ids']:
                assert ident in messages and ident not in explicit and messages[ident]['source']['scene']==scene['script'],scene
                explicit[ident]=scene['id']
        else:
            anchors[scene['script']].append((entry['source']['line'], scene['id']))
    for rows in anchors.values():
        rows.sort()
        assert len({line for line, _ in rows}) == len(rows)
    membership = {}
    for message in messages.values():
        if message['id'] in explicit:
            membership[message['id']]=explicit[message['id']]
            continue
        rows = anchors[message['source']['scene']]
        assert rows, message['id']
        pos = max(0, bisect.bisect_right([r[0] for r in rows], message['source']['line']) - 1)
        membership[message['id']] = rows[pos][1]
    return membership


def message_dates(score):
    """Dates observed by the compiler, independent of shared script names."""
    message_days = defaultdict(set)
    for message, route in score.get('review_routes', {}).items():
        if 'day' in route:message_days[message].add(review_key(route))
    for key, route in score.get('dated_review_routes', {}).items():
        day, message = key.split(':', 1)
        assert int(day) == route['day'], f'Inconsistent dated route: {key}'
        message_days[message].add(review_key(route))
    return message_days


def build_timeline(story, score, metadata, message_links):
    messages = {m['id']: m for m in story['nodes']}
    sections = {s['id']: s for s in metadata['scenes']}
    message_days = message_dates(score)
    def dates(node, section, messages):
        if section['date']=='prologue':return
        actual=sorted(set().union(*(message_days[m] for m in messages)))
        if not actual:actual=section.get('dates',[section['date']])
        node['date']=actual[0]
        if len(actual)>1:node['dates']=actual
        else:node.pop('dates',None)
    membership = scene_membership(story, metadata)
    outgoing, incoming = defaultdict(list), defaultdict(set)
    entries = {s['entry_message'] for s in sections.values()} | {story['start']}
    for source, target, option in sorted(message_links, key=lambda row:(row[0],row[1],row[2] or -1)):
        outgoing[source].append((target, option))
        incoming[target].add(source)
        if option is not None or membership[source] != membership[target]:
            entries.add(target)
    # Keep a shared continuation as a single navigation definition. The future
    # UI unfolds separate visits to it under their actual parent paths.
    entries.update(m for m, parents in incoming.items() if len(parents) > 1)
    menus = {}
    for step in score['steps']:
        if step['kind'] == 'choice':
            for option in step['options']:
                bucket = menus.setdefault(option['text_id'], [])
                # A shared source block may be compiled again for a later day.
                # Its identical menu keeps one stable navigation definition.
                if step not in bucket:
                    bucket.append(step)
    def menu_for(owner,option):
        candidates=menus[option]
        if len(candidates)==1:return candidates[0]
        # Fuko's daily skill menus deliberately reuse the same localized
        # labels. The owning dialogue identifies the actual source menu;
        # a text ID alone would replace every earlier menu with day five.
        script=messages[owner]['source']['scene']+'.ss'
        local=[s for s in candidates if s['source']['file']==script]
        assert len(local)==1,('Ambiguous choice owner',owner,option)
        return local[0]
    nodes, entry_nodes = {}, {}
    menus_by_id={choice_id(s):s for s in score['steps'] if s['kind']=='choice'}
    menu_entries={(row['owner'],row['menu_id'])
                  for row in score.get('menu_entries',[])}
    for message in story['nodes']:
        if message['id'] not in entries: continue
        scene = sections[membership[message['id']]]
        authored = message['id'] == scene['entry_message']
        ident = scene['id'] if authored else 'scene.at.' + message['id']
        title = scene['title']
        if not authored:
            title += ' · ' + message['text'][:20] + ('…' if len(message['text']) > 20 else '')
        nodes[ident] = dict(id=ident, kind='scene', title=title, date=scene['date'],
                            section_id=scene['id'], entry_message=message['id'], route_tags=scene['route_tags'])
        dates(nodes[ident],scene,[message['id']])
        entry_nodes[message['id']] = ident
    entries_by_owner=defaultdict(set)
    for owner,menu in menu_entries:entries_by_owner[owner].add(menu)
    links = set()
    for entry, source_node in entry_nodes.items():
        visited, work = set(), [entry]
        while work:
            current = work.pop()
            if current in visited: continue
            visited.add(current)
            for menu in entries_by_owner[current]:
                links.add((source_node,menu,None))
            for target, selected in outgoing[current]:
                if selected is not None:
                    menu = menu_for(current,selected)
                    script = menu['source']['file'].removesuffix('.ss')
                    ident = choice_id(menu)
                    section = sections[membership[current]]
                    if ident not in nodes:
                        nodes[ident] = dict(id=ident, kind='choice', title=messages[current]['text'],
                            date=section['date'], entry_message=current,
                            options=[dict(id=option_id(script, o['text_id']), text=o['text']) for o in menu['options']])
                    else:
                        if nodes[ident]['entry_message'] != current:
                            owners=nodes[ident].setdefault('entry_messages',[nodes[ident]['entry_message']])
                            if current not in owners:owners.append(current);owners.sort()
                    dates(nodes[ident],section,nodes[ident].get('entry_messages',[current]))
                    if 'menu_entries' not in score or (current,ident) in menu_entries:
                        links.add((source_node, ident, None))
                    links.add((ident, entry_nodes[target], option_id(script, selected)))
                elif target in entries:
                    links.add((source_node, entry_nodes[target], None))
                else:
                    work.append(target)
    # A first menu may open another menu on every initial option. It still
    # needs an owner and an incoming scene edge before any dialogue appears.
    menu_owners={(row['owner'],row['menu_id']) for row in score.get('menu_entries',[])}
    for row in score.get('menu_links',[]):
        menu_owners.add((row['owner'],choice_id(menu_for(row['owner'],row['option_id']))))
        menu_owners.add((row['owner'],row['next_menu_id']))
    for owner,ident in sorted(menu_owners):
        menu=menus_by_id[ident];section=sections[membership[owner]];script=menu['source']['file'].removesuffix('.ss')
        if ident not in nodes:
            nodes[ident]=dict(id=ident,kind='choice',title=messages[owner]['text'],date=section['date'],entry_message=owner,
                options=[dict(id=option_id(script,o['text_id']),text=o['text']) for o in menu['options']])
        elif nodes[ident]['entry_message']!=owner:
            owners=nodes[ident].setdefault('entry_messages',[nodes[ident]['entry_message']])
            if owner not in owners:owners.append(owner);owners.sort()
        dates(nodes[ident],section,nodes[ident].get('entry_messages',[owner]))
    for row in score.get('menu_links',[]):
        owner=row['owner'];source=menu_for(owner,row['option_id'])
        target=menus_by_id[row['next_menu_id']]
        script=source['source']['file'].removesuffix('.ss')
        links.add((choice_id(source),choice_id(target),option_id(script,row['option_id'])))
    # The school-route carry-data confirmation ends on either answer, with
    # no following dialogue. Represent those terminal outcomes explicitly;
    # do not invent a message edge back into the last narrative line.
    for ident,menu in menus_by_id.items():
        if menu.get('system_dialog'):
            node=nodes[ident];node['system_dialog']=True
            node['title']='保存学园篇继承数据'
            node['terminal_options']=[o['id'] for o in node['options']]
    timeline = dict(schema_version=2, story_id=story['id'], entry_node=entry_nodes[story['start']],
        inputs={role: digest(data) for role, data in [('story', story), ('score', score), ('scenes', metadata)]},
        nodes=list(nodes.values()), links=[dict(source=a, target=b, **({'option_id': o} if o else {}))
            for a, b, o in sorted(links, key=lambda item: (item[0], item[1], item[2] or ''))])
    if score.get('entry_points'):
        timeline['entry_nodes']={'school':timeline['entry_node'],**{key:entry_nodes[entry['first_message']] for key,entry in score['entry_points'].items()}}
    validate_timeline(timeline, story, score, metadata)
    return timeline


def validate_timeline(timeline, story, score, metadata):
    assert timeline['schema_version'] == 2, 'Recompile the chapter timeline'
    assert timeline['story_id'] == story['id']
    for role, data in [('story', story), ('score', score), ('scenes', metadata)]:
        assert timeline['inputs'][role] == digest(data), 'Timeline is stale; run tools/compile_chapters.py'
    nodes = {n['id']: n for n in timeline['nodes']}
    assert len(nodes) == len(timeline['nodes']) and timeline['entry_node'] in nodes
    if score.get('entry_points'):
        roots={key:next(n['id'] for n in nodes.values() if n.get('entry_message')==entry['first_message']) for key,entry in score['entry_points'].items()}
        assert timeline.get('entry_nodes')=={'school':timeline['entry_node'],**roots},'Story entry points are stale'
    messages = {m['id'] for m in story['nodes']}
    menus = {choice_id(s): s for s in score['steps'] if s['kind'] == 'choice'}
    message_days = message_dates(score)
    assert {n['id'] for n in nodes.values() if n['kind'] == 'choice'} == set(menus)
    for node in nodes.values():
        assert node['kind'] in ['scene', 'choice'] and node['entry_message'] in messages
        if node['date'] != 'prologue':
            actual = sorted(set().union(*(message_days[m] for m in node.get('entry_messages', [node['entry_message']]))))
            assert actual and node.get('dates', [node['date']]) == actual and node['date'] == actual[0], f'Incorrect navigation dates: {node["id"]}'
        if node['kind'] == 'choice':
            assert set(node.get('entry_messages',[node['entry_message']])) <= messages
            assert node['entry_message'] in node.get('entry_messages',[node['entry_message']])
            menu = menus[node['id']]
            script = menu['source']['file'].removesuffix('.ss')
            assert node['options'] == [dict(id=option_id(script, o['text_id']),text=o['text']) for o in menu['options']]
    triples, reached_options = set(), set()
    adjacency = defaultdict(list)
    for link in timeline['links']:
        source, target, option = link['source'], link['target'], link.get('option_id')
        assert source in nodes and target in nodes
        assert (source, target, option) not in triples
        triples.add((source, target, option));adjacency[source].append(target)
        if nodes[source]['kind'] == 'choice':
            assert option in {o['id'] for o in nodes[source]['options']}
            reached_options.add(option)
        else:
            assert option is None
    terminal_options=set()
    for node in nodes.values():
        if node.get('terminal_options'):
            assert menus[node['id']].get('system_dialog') and node.get('system_dialog')
            assert set(node['terminal_options'])=={o['id'] for o in node['options']}
            terminal_options.update(node['terminal_options'])
    assert reached_options | terminal_options == {o['id'] for n in nodes.values() for o in n.get('options', [])}
    reached, work = set(), list(timeline.get('entry_nodes',{'school':timeline['entry_node']}).values())
    while work:
        node = work.pop()
        if node in reached: continue
        reached.add(node);work.extend(adjacency[node])
    assert reached == set(nodes), ('Unconnected navigation points', sorted(set(nodes)-reached))


def write_timeline(timeline):
    (BASE / TIMELINE_PATH).write_text(json_text(timeline), encoding='utf-8')


def mermaid(timeline):
    """Optional temporary preview; documentation is not generated on each build."""
    aliases = {n['id']: f'n{i}' for i, n in enumerate(timeline['nodes'])}
    options = {o['id']: o['text'] for n in timeline['nodes'] for o in n.get('options', [])}
    def label(text):
        return text.replace('&', '&amp;').replace('"', '&quot;').replace('<', '&lt;').replace('>', '&gt;')
    lines = ['flowchart TD']
    for node in timeline['nodes']:
        left, right = ('{', '}') if node['kind'] == 'choice' else ('[', ']')
        lines.append(f'    {aliases[node["id"]]}{left}"{label(node["title"])}"{right}')
    for link in timeline['links']:
        arrow = f'-->|"{label(options[link["option_id"]])}"|' if 'option_id' in link else '-->'
        lines.append(f'    {aliases[link["source"]]} {arrow} {aliases[link["target"]]}')
    return '\n'.join(lines) + '\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true', help='Check data references and source revisions')
    parser.add_argument('--mermaid', type=Path, help='Write one optional preview to the requested path')
    args = parser.parse_args()
    timeline = json.loads((BASE / TIMELINE_PATH).read_text(encoding='utf-8'))
    data = {role: json.loads((BASE/path).read_text(encoding='utf-8')) for role,path in INPUTS.items()}
    validate_timeline(timeline, data['story'], data['score'], data['scenes'])
    if args.mermaid:
        args.mermaid.parent.mkdir(parents=True, exist_ok=True)
        args.mermaid.write_text(mermaid(timeline), encoding='utf-8')
    print(json.dumps(dict(scene_points=sum(n['kind']=='scene' for n in timeline['nodes']),
                          choices=sum(n['kind']=='choice' for n in timeline['nodes']),
                          links=len(timeline['links'])), ensure_ascii=False))


if __name__ == '__main__': main()
