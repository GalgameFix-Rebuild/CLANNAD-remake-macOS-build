"""Build the player-facing original / redraw / 4x gallery index from existing files."""
import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path
import re

from upscale_common import digest, relative_path, write_json

BASE = Path(__file__).resolve().parents[1]
FEATURED = ['FGKY01B', 'FGNG17A', 'CGNG10Z', 'BG018', 'FGKY06A', 'FGNG16',
            'CGKY10', 'BG011', 'FGFU05', 'BG001A', 'FGNG17B', 'FGKY01A']
TITLES = {'FGKY01B': '杏与摩托车', 'FGNG17A': '回忆里的渚', 'CGNG10Z': '古河渚的校服',
    'BG018': '熟悉的校舍走廊', 'FGKY06A': '雨中的回眸', 'FGNG16': '春日里的背影',
    'CGKY10': '藤林杏的校服', 'BG011': '通往学校的坂道', 'FGFU05': '风子与朋也',
    'BG001A': '古河面包店', 'FGNG17B': '坂道上的回忆', 'FGKY01A': '与杏相遇',
    'file:assets/art/title-v1/grove.png': '开始的地方', 'file:assets/art/hill.png': '初期坂道画面'}
KIND_NAMES = dict(cg='事件 CG', sprite='人物立绘', background='场景背景', special='特别画面')


def read_art_index():
    text = (BASE / 'art-review/data.js').read_text()
    return json.loads(text.removeprefix('window.ART_REVIEW_DATA = ').removesuffix(';\n'))


def image_info(image, scale=1):
    if not image or not (BASE / relative_path(image['source'])).is_file():
        return None
    path = BASE / image['source']
    return dict(src='../' + image['source'] + '?v=' + image['sha256'][:12],
        width=image['width'], height=image['height'], bounds=image.get('bounds', [0, 0, image['width'], image['height']]),
        bytes=path.stat().st_size, scale=scale)


def build_index(pack_manifest):
    pack = json.loads(pack_manifest.read_text())
    art = read_art_index()
    by_source, by_resource, people = {}, {}, {}
    chapters = defaultdict(list)
    for chapter in art.get('chapters', []):
        for resource in chapter.get('resources', []):
            chapters[resource].append(chapter['name'])
    for group in art['characters']:
        if group.get('kind') != 'scene':
            for variant in group['variants']:
                people[variant['id']] = group['fullName']
    for key, group in art['chapterAssets'].items():
        original = next((v for v in group['versions'] if v['id'] == 'original'), None)
        current = next((v for v in group['versions'] if v['id'] == 'current'), None)
        if not original or not current:
            continue
        for ident, image in current['images'].items():
            if image:
                entry = (key, group, original['images'].get(ident), image)
                by_source[image['source']] = entry
                by_resource[ident] = entry
    cache_file = BASE / 'artifacts/upscale/showcase-source-cache.json'
    cache = json.loads(cache_file.read_text()) if cache_file.exists() else {}
    assets, stale = [], 0
    for ident, record in pack['results'].items():
        if record.get('status', 'ready') != 'ready':
            continue
        target = pack_manifest.parent / relative_path(record['path'])
        if not target.is_file() or target.stat().st_size != record['bytes']:
            continue
        source_file = BASE / relative_path(record['source'])
        if not source_file.is_file():
            continue
        stat = source_file.stat()
        cached = cache.get(record['source'], {})
        if cached.get('bytes') != stat.st_size or cached.get('mtime_ns') != stat.st_mtime_ns:
            cached = dict(bytes=stat.st_size, mtime_ns=stat.st_mtime_ns, sha256=digest(source_file))
            cache[record['source']] = cached
        if cached['sha256'] != record['input_sha256']:
            stale += 1
            continue
        entry = by_source.get(record['source']) or next((by_resource[r] for r in record.get('resources', []) if r in by_resource), None)
        group_key, group, original, redraw = entry if entry else (ident, {}, None, None)
        kind = group.get('kind', 'special')
        if kind not in KIND_NAMES:
            kind = 'special'
        if ident == 'file:assets/art/title-v1/grove.png':
            from PIL import Image
            provenance = json.loads((BASE / 'assets/art/title-v1/provenance.json').read_text())
            source = provenance['original_reference']
            with Image.open(BASE / source) as image:
                original = dict(source=source, width=image.width, height=image.height,
                    bounds=[0, 0, image.width, image.height], sha256=provenance['reference_sha256'])
            group_key = 'STT_BG00'
        elif ident == 'file:assets/art/hill.png':
            group_key = 'HILL'
        width, height = record['input_size']
        if not redraw or redraw['sha256'] != record['input_sha256']:
            redraw = dict(source=record['source'], width=width, height=height,
                bounds=[0, 0, width, height], sha256=record['input_sha256'])
        redraw_info = image_info(redraw)
        if not redraw_info:
            continue
        original_info = image_info(original)
        scale = record.get('scale', 4)
        upscaled = dict(src='../' + target.relative_to(BASE).as_posix() + '?v=' + record['sha256'][:12],
            width=record['size'][0], height=record['size'][1], bounds=[n * scale for n in redraw_info['bounds']],
            bytes=record['bytes'], scale=scale)
        raw_label = re.sub(r'^[A-Z0-9_]+\s*[·・]\s*', '', group.get('label', '')).replace('新增', '').strip(' ·')
        actors = [people[group_key]] if group_key in people else []
        if not actors and kind == 'cg':
            hint = raw_label + TITLES.get(ident, TITLES.get(group_key, ''))
            for short, full in [('椋', '藤林椋'), ('杏', '藤林杏'), ('渚', '古河渚'), ('风子', '伊吹风子'),
                                ('琴美', '一之濑琴美'), ('智代', '坂上智代'), ('美佐枝', '相乐美佐枝'),
                                ('芽衣', '春原芽衣'), ('胜平', '柊胜平'), ('朋也', '冈崎朋也')]:
                if short in hint:
                    actors.append(full)
            if not actors:
                families = dict(FGNG=['古河渚'], FGKT=['一之濑琴美'], FGFU=['伊吹风子'],
                    FGTM=['坂上智代'], FGYK=['宫泽有纪宁'], FGKY=['藤林杏', '藤林椋'])
                actors = families.get(group_key[:4], [])
        actor = actors[0] if actors else ''
        title = TITLES.get(ident) or TITLES.get(group_key) or raw_label or actor or f'{KIND_NAMES[kind]} {group_key}'
        aliases = record.get('resources', [])
        days = list(dict.fromkeys(day for resource in [group_key, *aliases] for day in chapters[resource]))
        assets.append(dict(id=ident, code=group_key, title=title, kind=kind, character=actor, characters=actors,
            aliases=aliases, chapters=days, original=original_info, redraw=redraw_info, upscaled=upscaled))
    order = {ident: n for n, ident in enumerate(FEATURED)}
    kind_order = dict(cg=0, background=1, sprite=2, special=3)
    assets.sort(key=lambda row: (order.get(row['id'], order.get(row['code'], 1000)), kind_order[row['kind']], row['code']))
    counts = Counter(asset['kind'] for asset in assets)
    write_json(cache_file, cache)
    return dict(formatVersion=2, defaultAsset='FGKY01B', assets=assets,
        stats=dict(total=len(assets), completeTriplets=sum(bool(a['original']) for a in assets), stale=stale,
            counts=dict(counts)), characters=sorted({name for a in assets for name in a['characters']}))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--pack-manifest', type=Path, default=BASE / 'assets/art-upscaled/4x/manifest.json')
    args = parser.parse_args()
    data = build_index(args.pack_manifest.resolve())
    path = BASE / 'upscale-review/data.json'
    path.write_text(json.dumps(data, ensure_ascii=False, separators=(',', ':')) + '\n')
    print(f"已索引 {data['stats']['total']} 张素材，{data['stats']['completeTriplets']} 组完整三阶段对照；未复制图片")


if __name__ == '__main__':
    main()
