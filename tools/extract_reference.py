"""Export original resources into a development-only reference library.

The source game is only read. No original executable or scene is executed.
Resource decoding uses the installed format-aware siglus-ssu decoder.
Individual image jobs can be resumed using their extraction manifests.
"""
from __future__ import annotations
from concurrent.futures import ThreadPoolExecutor, wait, FIRST_COMPLETED
from pathlib import Path
import argparse
import hashlib
import json
import shutil
import subprocess
import time
from PIL import Image
from siglus_ssu.g00 import extract_one as extract_g00

BASE = Path(__file__).resolve().parents[1]
SOURCE = BASE.parent / '【官方中文】CLANNAD'
ROOT = BASE / 'reference/original'
TOOL = BASE / '.build-deps/media-venv/bin/siglus-ssu'

def digest(path):
    value = hashlib.sha256()
    with path.open('rb') as handle:
        for block in iter(lambda: handle.read(1024 * 1024), b''):
            value.update(block)
    return value.hexdigest()

def write_json(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_suffix(path.suffix + '.tmp')
    temporary.write_text(json.dumps(data, ensure_ascii=False, indent=2), encoding='utf-8')
    temporary.replace(path)

def run(arguments, log, timeout=900):
    log.parent.mkdir(parents=True, exist_ok=True)
    with log.open('w') as handle:
        result = subprocess.run([str(TOOL), *map(str, arguments)], stdout=handle,
                                stderr=subprocess.STDOUT, timeout=timeout)
    if result.returncode:
        raise RuntimeError(log.read_text(errors='replace')[-1800:])

def unpack_scripts():
    raw = ROOT / 'scripts/raw'
    existing = sorted(raw.glob('output_*'))
    if not any(list(p.glob('*.ss')) for p in existing):
        run(['-x', SOURCE/'SceneZH.pck', raw, '--angou', SOURCE/'SiglusEngine_Steam.exe'], ROOT/'logs/scripts.log')
        existing = sorted(raw.glob('output_*'))
    extracted = next(p for p in reversed(existing) if list(p.glob('*.ss')))
    counts = {'original_sources': 0, 'compiled_scenes': 0}
    for p in extracted.rglob('*'):
        if not p.is_file():
            continue
        is_scene = p.suffix == '.dat' and p.name != '暗号.dat'
        folder = 'compiled' if is_scene else 'source'
        dst = ROOT / 'scripts' / folder / p.relative_to(extracted)
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(p, dst)
        counts['compiled_scenes' if is_scene else 'original_sources'] += 1
    assert counts == {'original_sources': 240, 'compiled_scenes': 228}, counts
    if len(list((ROOT/'localization').glob('*.csv'))) != 27:
        run(['-d', '--x', SOURCE/'dat', ROOT/'localization'], ROOT/'logs/localization.log')
    if not (ROOT/'config/Gameexe.ini').exists():
        run(['-x', '--gei', SOURCE/'GameexeZH.dat', ROOT/'config', '--angou', SOURCE/'SiglusEngine_Steam.exe'], ROOT/'logs/configuration.log')
    write_json(ROOT/'scripts/extraction.json', {**counts, 'source_archive': str(SOURCE/'SceneZH.pck'), 'archive_sha256': digest(SOURCE/'SceneZH.pck')})
    return counts

def image_job(source):
    destination = ROOT / 'images' / source.stem
    marker = destination / '_extraction.json'
    stat = source.stat()
    if marker.exists():
        prior = json.loads(marker.read_text())
        if prior['source_bytes'] == stat.st_size and prior['source_mtime_ns'] == stat.st_mtime_ns:
            if all((destination/f['path']).is_file() for f in prior['outputs']):
                return {'kind': 'image', 'name': source.name, 'reused': True}
    destination.mkdir(parents=True, exist_ok=True)
    # Repair only unfinished generated files left by an interrupted extraction.
    for path in destination.glob('*.png'):
        try:
            with Image.open(path) as picture:
                picture.verify()
        except (OSError, ValueError, SyntaxError):
            path.unlink()
    # The CLI starts a process pool for each call. Calling its same decoder here
    # keeps the bounded worker pool and avoids thousands of nested pools.
    extract_g00(str(source), str(destination), trim=False)
    outputs = []
    for path in sorted(destination.rglob('*')):
        if not path.is_file() or path == marker:
            continue
        data = {'path': str(path.relative_to(destination)), 'bytes': path.stat().st_size}
        if path.suffix.lower() in ['.png', '.jpg', '.jpeg']:
            with Image.open(path) as image:
                data.update(width=image.width, height=image.height, mode=image.mode)
                image.verify()
        outputs.append(data)
    if not any(p['path'].lower().endswith(('.png', '.jpg', '.jpeg')) for p in outputs):
        raise RuntimeError(f'{source.name}: extractor produced no viewable image')
    write_json(marker, {'source': str(source.relative_to(SOURCE)), 'source_sha256': digest(source),
                       'source_bytes': stat.st_size, 'source_mtime_ns': stat.st_mtime_ns,
                       'decoder': 'siglus-ssu 0.5.8, g00.extract_one, trim=False', 'outputs': outputs})
    return {'kind': 'image', 'name': source.name, 'outputs': len(outputs)}

def audio_job(source_dir, label):
    destination = ROOT/'audio'/label
    marker = destination/'_extraction.json'
    inputs = sorted(p for p in source_dir.iterdir() if p.suffix.lower() in ['.nwa', '.ovk', '.owp', '.wav'])
    fingerprint = [{'name': p.name, 'bytes': p.stat().st_size, 'mtime_ns': p.stat().st_mtime_ns} for p in inputs]
    if marker.exists():
        prior = json.loads(marker.read_text())
        if prior.get('inputs') == fingerprint and all((destination/n).is_file() for n in prior['outputs']):
            return {'kind': label, 'reused': True, 'files': len(prior['outputs'])}
    destination.mkdir(parents=True, exist_ok=True)
    run(['-s', '--x', source_dir, destination], ROOT/'logs'/f'audio-{label}.log', timeout=3600)
    files = [str(p.relative_to(destination)) for p in sorted(destination.rglob('*'))
             if p.is_file() and p.suffix.lower() in ['.wav', '.ogg']]
    if not files:
        raise RuntimeError(f'{label}: no audio was exported')
    write_json(marker, {'inputs': fingerprint, 'outputs': files, 'count': len(files)})
    return {'kind': label, 'files': len(files)}

def video_job():
    destination = ROOT/'video'
    destination.mkdir(parents=True, exist_ok=True)
    for source in sorted((SOURCE/'mov').iterdir()):
        if source.suffix.lower() == '.omv':
            exported = destination/(source.stem+'.ogv')
            if not exported.is_file():
                run(['-v', '--x', source, destination], ROOT/'logs'/f'video-{source.stem}.log')
            # An existing movie may be from an interrupted prior run.
            subprocess.run(['ffprobe', '-v', 'error', '-show_entries', 'stream=codec_name',
                            '-of', 'json', str(exported)], check=True, capture_output=True)
        elif source.is_file():
            shutil.copy2(source, destination/source.name)
    return {'kind': 'video', 'files': len(list(destination.iterdir()))}

def animation_job():
    destination = ROOT/'animation'
    destination.mkdir(parents=True, exist_ok=True)
    files = list((SOURCE/'gan').glob('*.gan'))
    for source in files:
        dst = destination/source.name
        shutil.copy2(source, dst)
        run(['-a', dst], destination/f'{source.name}.analysis.txt')
    for source in (SOURCE/'gan').glob('*.txt'):
        shutil.copy2(source, destination/source.name)
    return {'kind': 'animation', 'resources': len(files)}

def support_job():
    destination = ROOT/'config/support'
    destination.mkdir(parents=True, exist_ok=True)
    files = [SOURCE/'dat/mode.cgm', SOURCE/'dat/tcdata.tcc']
    for source in files:
        shutil.copy2(source, destination/source.name)
    run(['-a', destination/'mode.cgm'], destination/'mode.cgm.analysis.txt')
    write_json(destination/'manifest.json', {
        'files': [{'source': str(p.relative_to(SOURCE)), 'sha256': digest(p)} for p in files],
        'notes': 'CG gallery metadata analysed; TCC retained as binary, not decoded.'})
    return {'kind': 'support-metadata', 'resources': len(files)}

def voice_index_job():
    destination = ROOT/'voice-index'
    destination.mkdir(parents=True, exist_ok=True)
    marker = destination/'_extraction.json'
    inputs = [SOURCE/'SceneZH.pck', *sorted((SOURCE/'koe').glob('*.ovk'))]
    fingerprint = [{'name': str(p.relative_to(SOURCE)), 'bytes': p.stat().st_size,
                    'mtime_ns': p.stat().st_mtime_ns} for p in inputs]
    if marker.is_file() and (destination/'koe_master.csv').is_file():
        if json.loads(marker.read_text()).get('inputs') == fingerprint:
            return {'kind': 'voice-index', 'reused': True}
    run(['-k', '--stats-only', SOURCE/'SceneZH.pck', SOURCE/'koe', destination,
         '--angou', SOURCE/'SiglusEngine_Steam.exe'], ROOT/'logs/voice-index.log', timeout=3600)
    write_json(marker, {'inputs': fingerprint, 'output': 'koe_master.csv'})
    return {'kind': 'voice-index', 'files': len(list(destination.iterdir()))}

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--workers', type=int, default=4)
    args = parser.parse_args()
    ROOT.mkdir(parents=True, exist_ok=True)
    print('Preparing original scripts and localization...', flush=True)
    script_counts = unpack_scripts()
    protected = {p.name: digest(p) for p in [SOURCE/'SceneZH.pck', SOURCE/'GameexeZH.dat', SOURCE/'SiglusEngine_Steam.exe']}
    images = sorted((SOURCE/'g00').glob('*.g00'))
    jobs = [(audio_job, (SOURCE/'bgm', 'bgm'), 'background music'),
            (audio_job, (SOURCE/'koe', 'voice'), 'voice archives'),
            (audio_job, (SOURCE/'wav', 'sfx'), 'sound effects'),
            (video_job, (), 'movies'), (animation_job, (), 'animation metadata'),
            (voice_index_job, (), 'compiled voice-to-dialogue index'),
            (support_job, (), 'CG gallery and text metadata')]
    jobs += [(image_job, (p,), p.name) for p in images]
    completed, failed, results = 0, [], []
    started = time.monotonic()
    with ThreadPoolExecutor(max_workers=max(1, min(args.workers, 8))) as pool:
        pending = {pool.submit(fn, *values): name for fn, values, name in jobs}
        while pending:
            done, _ = wait(pending, timeout=10, return_when=FIRST_COMPLETED)
            for future in done:
                name = pending.pop(future)
                try:
                    result = future.result()
                    results.append(result)
                    if result['kind'] != 'image':
                        print('Finished:', result, flush=True)
                except Exception as error:
                    failed.append({'resource': name, 'error': str(error)})
                    print('FAILED:', name, str(error)[:250], flush=True)
                completed += 1
            state = {'completed_jobs': completed, 'total_jobs': len(jobs),
                     'completed_images': sum(r['kind']=='image' for r in results),
                     'source_image_resources': len(images), 'failures': failed,
                     'elapsed_seconds': round(time.monotonic()-started, 1)}
            write_json(ROOT/'progress.json', state)
            if not done or completed % 100 == 0:
                print('Progress:', completed, '/', len(jobs), 'failures:', len(failed), flush=True)
    for name, sha in protected.items():
        assert digest(SOURCE/name) == sha, f'Original file changed: {name}'
    summary = {**state, **script_counts, 'jobs': results, 'source_core_sha256': protected,
               'source_game': str(SOURCE), 'source_access': 'read only',
               'source_core_unchanged_verified': True}
    write_json(ROOT/'extraction-report.json', summary)
    print('Extraction finished:', {k: v for k, v in summary.items() if k not in ['jobs','source_core_sha256']}, flush=True)
    if failed:
        raise SystemExit(1)

if __name__ == '__main__':
    main()
