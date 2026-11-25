"""Index existing chapter art and history for local review without copying images."""
from pathlib import Path
import hashlib
import json
import os
from PIL import Image
from chapter_catalog import build_chapters

HERE = Path(__file__).resolve().parent
GAME = HERE.parent
IMAGE_METADATA = {}
SOURCE_DIGESTS = {}


def source_path(value):
    """Resolve older absolute manifest paths against this checkout's own files."""
    source = Path(value)
    if not source.is_absolute():
        return GAME / source
    if source.is_relative_to(GAME):
        return source
    for marker in ('reference', 'assets', 'art-review'):
        if marker in source.parts:
            candidate = GAME / Path(*source.parts[source.parts.index(marker):])
            if candidate.is_file():
                return candidate
    return source


def load_image_metadata():
    path = HERE / 'data.js'
    if not path.is_file():
        return
    previous = json.loads(path.read_text().removeprefix('window.ART_REVIEW_DATA = ').removesuffix(';\n'))
    groups = previous.get('characters', []) + list(previous.get('chapterAssets', {}).values())
    for group in groups:
        for version in group['versions']:
            for image in version['images'].values():
                if image:
                    IMAGE_METADATA[(image['sha256'], image.get('presentation', 'sprite'))] = image


def refresh_sprite_bounds(catalog):
    """Prefer measured visible bounds over cached faint-alpha padding."""
    for row in catalog:
        if not row['resource'].startswith('CG'):
            continue
        bounds, size = row.get('opaque_bounds'), row.get('size')
        key = (row['sha256'], 'sprite')
        cached = IMAGE_METADATA.get(key)
        if cached is None or not bounds or not size:
            continue
        assert 0 <= bounds[0] < bounds[2] <= size[0], row['resource']
        assert 0 <= bounds[1] < bounds[3] <= size[1], row['resource']
        IMAGE_METADATA[key] = dict(cached, width=size[0], height=size[1], bounds=list(bounds))


def prepare_image(source, expected=None, kind='sprite'):
    source = source_path(source)
    assert source.is_file(), ('Missing source image; restore the existing original/reference file', source)
    if source not in SOURCE_DIGESTS:
        SOURCE_DIGESTS[source] = hashlib.sha256(source.read_bytes()).hexdigest()
    digest = SOURCE_DIGESTS[source]
    if expected is not None:
        assert digest == expected, source
    relative = Path(os.path.relpath(source, HERE)).as_posix()
    key = (digest, kind)
    if key in IMAGE_METADATA:
        return dict(IMAGE_METADATA[key], src=relative, source=source.relative_to(GAME).as_posix())
    with Image.open(source) as image:
        if kind in ('scene', 'calendar'):
            assert image.mode in ('RGB', 'RGBA'), source
            bounds = (0, 0, image.width, image.height)
        else:
            assert image.mode == 'RGBA', source
            bounds = image.getchannel('A').point(lambda value: 255 if value >= 128 else 0).getbbox()
        assert bounds, source
        info = dict(src=relative, width=image.width, height=image.height,
                    bounds=list(bounds), sha256=digest, source=source.relative_to(GAME).as_posix(),
                    **({'presentation': kind} if kind in ('scene', 'calendar') else {}))
        IMAGE_METADATA[key] = info
        return info


def main():
    SOURCE_DIGESTS.clear()
    load_image_metadata()
    config = json.loads((HERE / 'versions.json').read_text())
    catalog = json.loads((GAME / 'assets/art/chapter-provenance.json').read_text())
    refresh_sprite_bounds(catalog)
    assets = {row['resource']: row for row in catalog}
    assert len(assets) == len(catalog), 'Duplicate catalog resources'
    sprites = {resource: row for resource, row in assets.items() if resource.startswith('CG')}
    result = dict(defaultCharacter=config['defaultCharacter'], characters=[])
    character_ids = [character['id'] for character in config['characters']]
    assert len(character_ids) == len(set(character_ids))
    assert result['defaultCharacter'] in character_ids
    covered = set()
    for character in config['characters']:
        kind = character.get('kind', 'sprite')
        assert kind in ('sprite', 'scene'), character['id']
        resources = character.get('resources')
        if resources is None:
            resources = sorted(resource for resource in sprites if resource.startswith(character['id']))
        else:
            resources = list(resources)
            assert len(resources) == len(set(resources)), character['id']
            assert all(resource in assets for resource in resources), character['id']
        assert resources, character['id']
        first = character.get('firstSprite')
        if first:
            assert first in resources
            resources.remove(first)
            resources.insert(0, first)
        covered.update(resource for resource in resources if resource in sprites)
        entry = {key: character[key] for key in ('id', 'name', 'fullName')}
        for key in ('kind', 'description'):
            if key in character:
                entry[key] = character[key]
        labels = character.get('labels', {})
        entry['variants'] = [dict(id=resource, label=labels.get(resource, '')) for resource in resources]
        entry['versions'] = []
        versions = character.get('versions', config['versions'])
        identifiers = [version['id'] for version in versions]
        assert len(identifiers) == len(set(identifiers)), character['id']
        last_number = -1
        for version in versions:
            number = version.get('number', last_number + 1)
            assert number > last_number, (character['id'], number)
            last_number = number
            expected = {}
            if version.get('provenance'):
                rows = json.loads((GAME / version['provenance']).read_text())
                if isinstance(rows, dict):
                    rows = rows['assets']
                expected = {row['resource']: row['sha256'] for row in rows}
            revision = {key: version[key] for key in ('id', 'name')}
            revision['number'] = number
            for key in ('status', 'baseline', 'use_as_reference', 'imageNames'):
                if key in version:
                    revision[key] = version[key]
            revision['images'] = {}
            included = version.get('resources')
            if included is not None:
                assert included and set(included) <= set(resources), (character['id'], version['id'])
            for resource in resources:
                if included is not None and resource not in included:
                    revision['images'][resource] = None
                    continue
                row = assets[resource]
                override = version.get('overrides', {}).get(resource)
                field = version.get('sourceField')
                if override:
                    field = None
                    source = source_path(override['source'])
                    assert source.is_file(), ('Missing latest override', resource)
                elif field:
                    source = source_path(row[field])
                else:
                    source = source_path(version['source'].format(resource=resource, lower=resource.lower()))
                if not source.is_file() and version.get('fallbackField'):
                    field = version['fallbackField']
                    source = source_path(row[field])
                if not source.is_file():
                    revision['images'][resource] = None
                    continue
                if override:
                    digest = override['sha256']
                elif field == 'output':
                    digest = row['sha256']
                else:
                    digest = expected.get(resource)
                    if expected:
                        assert digest, (version['id'], resource)
                revision['images'][resource] = prepare_image(source, digest, kind)
            assert any(revision['images'].values()), ('No images in version', character['id'], version['id'])
            entry['versions'].append(revision)
        for resource in resources:
            assert entry['versions'][0]['images'][resource], ('Missing original', resource)
            assert any(version['images'][resource] for version in entry['versions'][1:]), ('Missing remake', resource)
        result['characters'].append(entry)
    assert covered == set(sprites), ('Characters missing from review', set(sprites) - covered)
    build_chapters(GAME, result, prepare_image)
    (HERE / 'data.js').write_text('window.ART_REVIEW_DATA = ' + json.dumps(result, ensure_ascii=False, indent=2) + ';\n')
    count = sum(bool(image) for character in result['characters'] for version in character['versions'] for image in version['images'].values())
    scenes = sum(len(group['variants']) for group in result['characters'] if group.get('kind') == 'scene')
    print(f"Indexed {len(result['characters'])} groups, {len(covered)} sprites, {scenes} event CGs, {count} direct image references; copied 0 images.")
    print(f"Chapter review: {len(result['chapters'])} chapters, {len(result['chapterAssets'])} distinct assets, original/current pairs.")


if __name__ == '__main__':
    main()
