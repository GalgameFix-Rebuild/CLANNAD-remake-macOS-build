"""Build chapter review groups from the compiled score, without replaying routes."""
from collections import defaultdict, deque
import json
from pathlib import Path
import re
import sys
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'tools'))
from chapter_dates import date_id, parse_label, parse_id, label as date_label, review_key


def chapter_dates(story, score):
    """Use observed message dates as boundaries for adjacent visual commands.

    Calls also seed their continuation: every message inside a shared routine
    supplies its own observed dates. This is a small metadata walk, not a game
    branch traversal, and includes effects between dialogue messages.
    """
    dates = defaultdict(set)
    for message, route in score['review_routes'].items():
        dates[message].add(review_key(route))
    for key, route in score.get('dated_review_routes', {}).items():
        dates[key.split(':', 1)[1]].add(review_key(route))
    for node in story['nodes']:
        if node['id'].startswith('prologue.'):
            dates[node['id']] = {'prologue'}
    steps = score['steps']
    anchors = {}
    for index, step in enumerate(steps):
        if step['kind'] == 'message':
            anchors[index] = dates[step['node_id']]
        elif step['kind'] == 'calendar_start':
            anchors[index] = {step.get('chapter_key') or step['id']}
        elif step['kind'] == 'chapter':
            anchors[index] = {step.get('chapter_key') or date_id(parse_label(step['date']))}
    # The entry sequence begins before the first dialogue anchor.
    anchors[0] = {'prologue'}
    contexts = [set() for _ in steps]
    pending = deque((index, day) for index, days in anchors.items() for day in days)
    while pending:
        index, day = pending.popleft()
        if not 0 <= index < len(steps) or day in contexts[index]:
            continue
        if index in anchors and day not in anchors[index]:
            continue
        contexts[index].add(day)
        step = steps[index]
        kind = step['kind']
        if kind == 'goto':
            successors = [step['target']]
        elif kind == 'return':
            successors = []
        elif kind in ('branch', 'call'):
            successors = [index + 1]
            target = step.get('false_target' if kind == 'branch' else 'target')
            if target is not None:
                successors.append(target)
        else:
            successors = [index + 1]
        pending.extend((target, day) for target in successors)
    return dates, contexts


def build_chapters(game, result, prepare_image):
    story = json.loads((game / 'assets/story/opening.json').read_text())
    score = json.loads((game / 'assets/direction/opening.json').read_text())
    catalog = json.loads((game / 'assets/art/chapter-provenance.json').read_text())
    lighting = json.loads((game / 'assets/art/scene-lighting/provenance.json').read_text())
    for row in json.loads((game / 'assets/art/calendar-v1/provenance.json').read_text())['assets']:
        catalog.append(dict(resource=row['resource'], output=row['output'],
                            reference=row['request']['reference'], sha256=row['sha256']))
    # These opening paintings are embedded directly, outside the chapter manifest.
    opening = []
    for folder in ('opening-v3', 'opening-v4'):
        for row in json.loads((game / 'assets/art' / folder / 'provenance.json').read_text())['assets']:
            resource = Path(row['original_reference']).stem.upper()
            opening.append(dict(resource=resource, output=row['path'],
                                reference=row['original_reference'], sha256=row['sha256']))
    assets = {row['resource']: row for row in catalog}
    # An ordinary resource uses the same lookup priority as draw_stage().
    for row in opening:
        assets.setdefault(row['resource'], row)
    assets.update((row['resource'], row) for row in lighting)
    labels = {}
    for group in result['characters']:
        for variant in group['variants']:
            labels[variant['id']] = variant.get('label') or (group['fullName'] if group.get('kind') != 'scene' else '')
    labels['FGSB09'] = labels.get('FGSB09') or '芽衣 · 超市'
    dates, contexts = chapter_dates(story, score)
    used = defaultdict(set)
    light_by_base = defaultdict(list)
    for row in lighting:
        light_by_base[row['canonical_resource']].append(row)

    def record(days, resource, background=None):
        if resource in assets:
            for day in days:
                used[day].add(resource)
        for row in light_by_base.get(resource, []):
            if background in row['backgrounds']:
                for day in days:
                    used[day].add(row['resource'])

    for node in story['nodes']:
        days = dates[node['id']]
        background = node.get('background')
        record(days, background)
        for resource in node.get('portraits', []):
            record(days, resource, background)
    for index, step in enumerate(score['steps']):
        if step['kind']=='light_gain' and step.get('show'):
            record(contexts[index], step.get('resource','SHGET00'))
        if step['kind'] == 'portrait_motion' and step.get('motion') == 'facial2':
            # PortraitMotion::facial_resource() selects these complete images;
            # their IDs do not occur as ordinary scene resources in the score.
            for resource in ('CGSH23', 'CGSH23F1', 'CGSH23F2', 'CGSH23F3'):
                record(contexts[index], resource)
        if step['kind'] not in ('scene', 'prepare_scene', 'portrait_schedule', 'botan', 'combo', 'calendar_start'):
            continue
        days = contexts[index]
        record(days, step.get('resource'))
        record(days, step.get('illustration'))
        for resource in step.get('portraits', []):
            record(days, resource, step.get('resource'))
    # Opening credits use a dedicated sky painting, even though BG080 also has
    # a separately loaded chapter version. Preserve both actual bindings.
    for row in opening:
        if row['resource'] in assets and assets[row['resource']]['output'] != row['output'] and assets[row['resource']]['sha256'] != row['sha256']:
            ident = row['resource'] + '_OPENING'
            assets[ident] = dict(row, resource=ident, original_resource=row['resource'])
            used['0414'].add(ident)

    existing = {}
    for group in result['characters']:
        for version in group['versions']:
            for resource, image in version['images'].items():
                if image:
                    existing[(resource, image['sha256'])] = image
    chapter_assets = {}
    all_used = set().union(*used.values())
    for ident in sorted(all_used):
        row = assets[ident]
        resource = row.get('canonical_resource', row.get('original_resource', ident))
        kind = ('sprite' if ident.startswith('CG') else 'cg' if ident.startswith('FG') or row.get('runtime_effect')=='light_gain'
                else 'calendar' if ident.startswith(('SCLAP','SCLBP')) else 'background')
        presentation = kind if kind in ('sprite', 'calendar') else 'scene'
        source = game / row['reference']
        original = prepare_image(source, kind=presentation)
        current = existing.get((ident, row['sha256']))
        if current is None:
            current = prepare_image(game / row['output'], row['sha256'], presentation)
        label = labels.get(resource, '')
        if row.get('canonical_resource'):
            label = (label + ' · 明亮走廊窗光').strip(' ·')
        elif row.get('original_resource'):
            label = '开场天空'
        chapter_assets[ident] = dict(id=ident, resource=resource, label=label, kind=kind, versions=[
                dict(id='original', name='原始素材', number=0, images={ident: original}),
                dict(id='current', name='项目现用', number=1, images={ident: current})])
    # A narration-only authored section has no image assets. Keep its identity.
    for key in score.get('chapter_sections', {}):
        used.setdefault(key, set())

    order = {'cg': 0, 'background': 1, 'sprite': 2, 'calendar': 3}
    chapters = []
    for day in sorted(used, key=lambda value: '' if value == 'prologue' else value):
        section=score.get('chapter_sections',{}).get(day)
        title = section['title'] if section else '雪原序章' if day == 'prologue' else f"第{parse_id(day) - 13}章 · {date_label(parse_id(day))}"
        resources = sorted(used[day], key=lambda ident: (order[chapter_assets[ident]['kind']], ident))
        chapters.append(dict(id='chapter-' + day, date=day, name=title, resources=resources))
    result.update(chapters=chapters, chapterAssets=chapter_assets, defaultChapter=chapters[-1]['id'])
    return {game / 'art-review' / image['src'] for asset in chapter_assets.values()
            for version in asset['versions'] for image in version['images'].values()}
