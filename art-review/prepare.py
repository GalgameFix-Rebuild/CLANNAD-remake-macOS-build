"""Prepare original sprites, selected event CGs and latest redraws for local review."""
from pathlib import Path
import hashlib
import json
import shutil
from PIL import Image

HERE = Path(__file__).resolve().parent
GAME = HERE.parent


def prepare_image(source, relative, expected=None, kind='sprite'):
    digest = hashlib.sha256(source.read_bytes()).hexdigest()
    if expected is not None:
        assert digest == expected, source
    destination = HERE / relative
    destination.parent.mkdir(parents=True, exist_ok=True)
    if source.resolve() != destination.resolve():
        shutil.copyfile(source, destination)
    with Image.open(source) as image:
        if kind == 'scene':
            assert image.mode in ('RGB', 'RGBA'), source
            bounds = (0, 0, image.width, image.height)
        else:
            assert image.mode == 'RGBA', source
            bounds = image.getchannel('A').point(lambda value: 255 if value >= 128 else 0).getbbox()
        assert bounds, source
        return dict(src=relative.as_posix(), width=image.width, height=image.height,
                    bounds=list(bounds), sha256=digest, source=source.relative_to(GAME).as_posix(),
                    **({'presentation': 'scene'} if kind == 'scene' else {}))


def main():
    config = json.loads((HERE / 'versions.json').read_text())
    catalog = json.loads((GAME / 'assets/art/chapter-provenance.json').read_text())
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
            presentation = version.get('presentation', kind)
            assert presentation in ('sprite', 'scene'), (character['id'], version['id'])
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
                    source = GAME / override['source']
                    assert source.is_file(), ('Missing latest override', resource)
                elif field:
                    source = GAME / row[field]
                else:
                    source = GAME / version['source'].format(resource=resource, lower=resource.lower())
                if not source.is_file() and version.get('fallbackField'):
                    field = version['fallbackField']
                    source = GAME / row[field]
                if not source.is_file() and version['id'] == 'original':
                    # The checked-in originals also make the review page reusable
                    # without the ignored extraction library.
                    field = None
                    source = HERE / 'images/original' / (resource + '.png')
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
                relative = Path('images') / version['id'] / (resource + '.png')
                revision['images'][resource] = prepare_image(source, relative, digest, presentation)
            assert any(revision['images'].values()), ('No images in version', character['id'], version['id'])
            entry['versions'].append(revision)
        for resource in resources:
            assert entry['versions'][0]['images'][resource], ('Missing original', resource)
            assert any(version['images'][resource] for version in entry['versions'][1:]), ('Missing remake', resource)
        result['characters'].append(entry)
    assert covered == set(sprites), ('Characters missing from review', set(sprites) - covered)
    (HERE / 'data.js').write_text('window.ART_REVIEW_DATA = ' + json.dumps(result, ensure_ascii=False, indent=2) + ';\n')
    used = {HERE / image['src'] for character in result['characters']
            for version in character['versions'] for image in version['images'].values() if image}
    removed = 0
    for path in (HERE / 'images').rglob('*.png'):
        if path not in used:
            path.unlink()
            removed += 1
    for path in sorted((HERE / 'images').rglob('*'), key=lambda path: len(path.parts), reverse=True):
        if path.is_dir() and not any(path.iterdir()):
            path.rmdir()
    count = sum(bool(image) for character in result['characters'] for version in character['versions'] for image in version['images'].values())
    scenes = sum(len(group['variants']) for group in result['characters'] if group.get('kind') == 'scene')
    print(f"Prepared {len(result['characters'])} groups, {len(covered)} sprites, {scenes} event CGs, {count} images; all PNG bytes preserved; removed {removed} obsolete review images.")


if __name__ == '__main__':
    main()
