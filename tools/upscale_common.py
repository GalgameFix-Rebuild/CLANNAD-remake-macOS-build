"""Shared contracts for the optional AnimeSharp artwork pack (CPU-only imports)."""
import hashlib
import json
from pathlib import Path, PurePosixPath

MODEL_SHA256 = 'e7a7de2dafd7331c1992862bbbcd9e9712a9f9f8e6303f0aaa59b4341d359bab'
MODEL_URL = 'https://huggingface.co/Kim2091/AnimeSharp/resolve/main/4x-AnimeSharp.pth'
MODEL_MIRROR = MODEL_URL.replace('huggingface.co', 'hf-mirror.com')
DEFAULT_SETTINGS = dict(scale=4, whole_frame=True, precision='float16', layout='channels_last',
    alpha_method='lanczos4x-nearest-visible-rgb-v1', webp_lossless=True, webp_exact=True,
    webp_method=1, webp_quality=50, pipeline_version=1)


def digest(path):
    with Path(path).open('rb') as stream:
        result = hashlib.sha256()
        for chunk in iter(lambda: stream.read(4 * 1024**2), b''):
            result.update(chunk)
    return result.hexdigest()


def write_json(path, data):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_name(path.name + '.tmp')
    temporary.write_text(json.dumps(data, ensure_ascii=False, indent=2) + '\n')
    temporary.replace(path)


def relative_path(value):
    path = PurePosixPath(value)
    if not value or path.is_absolute() or '..' in path.parts or '\\' in value or path.as_posix() != value:
        raise ValueError(f'Unsafe relative path: {value!r}')
    return path


def output_path(row):
    if row.get('path'):
        return relative_path(row['path']).as_posix()
    source = relative_path(row['source'])
    return source.relative_to('assets/art').with_suffix('.webp').as_posix()


def load_tasks(path):
    data = json.loads(Path(path).read_text())
    rows = data if isinstance(data, list) else data['assets']
    seen_ids, seen_outputs = set(), set()
    for row in rows:
        relative_path(row['source']).relative_to('assets/art')
        destination = output_path(row)
        if row['resource'] in seen_ids or destination in seen_outputs:
            raise ValueError(f"Duplicate task/output: {row['resource']} / {destination}")
        seen_ids.add(row['resource'])
        seen_outputs.add(destination)
        if len(row['size']) != 2 or min(row['size']) < 1 or len(row['sha256']) != 64:
            raise ValueError(f"Invalid input metadata: {row['resource']}")
    return rows


def signature(settings):
    return hashlib.sha256(json.dumps(settings, sort_keys=True).encode()).hexdigest()


def compatible(report, settings=DEFAULT_SETTINGS):
    if report.get('model_sha256') != MODEL_SHA256:
        return False
    # Legacy full-frame experiment reports predate these two explicit fields.
    return all(report.get(key, settings[key] if key in ('pipeline_version', 'alpha_method') else None) == value
        for key, value in settings.items())


def ready(record, row, root, settings_signature=None):
    if not record or record.get('status', 'ready') != 'ready':
        return False
    scale = record.get('scale', 4)
    if scale not in (1, 4) or (scale == 1 and record.get('processing') != 'lossless-conversion'):
        return False
    if (record.get('input_sha256') != row['sha256'] or not record.get('lossless_verified')
            or record.get('size') != [n * scale for n in row['size']] or record.get('path') != output_path(row)):
        return False
    if settings_signature and record.get('pipeline_signature') != settings_signature:
        return False
    try:
        path = Path(root) / relative_path(record['path'])
        return path.is_file() and path.stat().st_size == record['bytes'] and digest(path) == record['sha256']
    except (OSError, ValueError, KeyError):
        return False


def bind_record(record, row, settings):
    return {**record, 'status': 'ready', 'source': row['source'], 'path': output_path(row),
        'resources': row.get('resources', [row['resource']]),
        'source_paths': row.get('source_paths', [row['source']]),
        'pipeline_signature': signature(settings), 'review': record.get('review', 'pending')}


def pack_report(rows, results, settings=DEFAULT_SETTINGS, **extra):
    aliases, source_map = {}, {}
    for row in rows:
        for resource in row.get('resources', [row['resource']]):
            aliases[resource] = row['resource']
        for source in row.get('source_paths', [row['source']]):
            source_map[source] = row['resource']
    count = sum(record.get('status', 'ready') == 'ready' for record in results.values())
    return dict(format_version=1, pack_id='clannad-art-animesharp-4x', model='AnimeSharp',
        model_sha256=MODEL_SHA256, **settings, pipeline_signature=signature(settings),
        task_count=len(rows), ready_count=count, aliases=aliases, source_map=source_map,
        results=results, complete=count == len(rows), **extra)
