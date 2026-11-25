"""Benchmark and run AnimeSharp on whole images; encode lossless WebP on the GPU host."""
import argparse
import concurrent.futures as futures
import gc
import json
import multiprocessing
import statistics
import subprocess
import time
from collections import defaultdict, deque
from pathlib import Path

import numpy as np
from PIL import Image
from upscale_common import (MODEL_SHA256, DEFAULT_SETTINGS, bind_record, compatible,
    digest, load_tasks, output_path, pack_report, ready, signature, write_json)


def prepare(root, row):
    from scipy.ndimage import distance_transform_edt
    source = root / 'source' / row['source']
    if digest(source) != row['sha256']:
        raise ValueError(f"Changed input: {row['resource']}")
    with Image.open(source) as image:
        image.load()
        rgba = np.array(image.convert('RGBA'))
        rgb = rgba[:, :, :3].copy()
        alpha = rgba[:, :, 3].copy() if rgba[:, :, 3].min() < 255 else None
        if alpha is not None:
            clear = alpha == 0
            if clear.all():
                raise ValueError(f"Fully transparent input: {row['resource']}")
            if clear.any():
                nearest = distance_transform_edt(clear, return_distances=False, return_indices=True)
                rgb[clear] = rgb[nearest[0][clear], nearest[1][clear]]
        return {'row': row, 'rgb': rgb, 'alpha': alpha, 'icc': image.info.get('icc_profile')}


def tensor_for(prepared, layout):
    array = np.stack([item['rgb'] for item in prepared]).transpose(0, 3, 1, 2).copy()
    return torch.from_numpy(array).to(device='cuda', dtype=torch.float16,
        memory_format=layout).div_(255)


def encode(pixels, prepared, output_root, method, quality):
    start = time.perf_counter()
    row = prepared['row']
    image = Image.fromarray(pixels)
    expected_size = (prepared['rgb'].shape[1] * 4, prepared['rgb'].shape[0] * 4)
    if image.size != expected_size:
        raise ValueError(f"Incorrect 4x dimensions: {row['resource']}")
    if prepared['alpha'] is not None:
        image.putalpha(Image.fromarray(prepared['alpha']).resize(image.size, Image.Resampling.LANCZOS))
    relative = Path(output_path(row))
    destination = output_root / relative
    destination.parent.mkdir(parents=True, exist_ok=True)
    temporary = destination.with_suffix('.webp.tmp')
    options = {'lossless': True, 'exact': True, 'method': method, 'quality': quality}
    if prepared['icc']:
        options['icc_profile'] = prepared['icc']
    image.save(temporary, format='WEBP', **options)
    with Image.open(temporary) as decoded:
        if not np.array_equal(np.asarray(image.convert('RGBA')), np.asarray(decoded.convert('RGBA'))):
            raise ValueError(f"Lossless WebP pixel mismatch: {row['resource']}")
        if decoded.info.get('icc_profile') != prepared['icc']:
            raise ValueError(f"ICC mismatch: {row['resource']}")
    temporary.replace(destination)
    return {'resource': row['resource'], 'source': row['source'], 'input_sha256': row['sha256'],
        'path': relative.as_posix(), 'sha256': digest(destination), 'bytes': destination.stat().st_size,
        'input_size': [prepared['rgb'].shape[1], prepared['rgb'].shape[0]],
        'size': list(image.size), 'alpha': prepared['alpha'] is not None,
        'encode_verify_seconds': round(time.perf_counter() - start, 3), 'lossless_verified': True,
        'inference_seconds': prepared.get('inference_seconds')}


def benchmark(args, model, rows):
    row = next(item for item in rows if item['resource'] == 'BG018')
    prepared = prepare(args.root, row)
    records = []
    for name, layout in [('contiguous', torch.contiguous_format), ('channels_last', torch.channels_last)]:
        model.model.to(memory_format=layout)
        for batch in args.batches:
            tensor = result = None
            record = {'layout': name, 'batch': batch, 'input_size': row['size']}
            try:
                tensor = tensor_for([prepared] * batch, layout)
                torch.cuda.empty_cache()
                torch.cuda.reset_peak_memory_stats()
                with torch.inference_mode():
                    result = model(tensor)
                    if not torch.isfinite(result).all().item():
                        raise ValueError('Non-finite model output')
                    del result
                    result = None
                    torch.cuda.synchronize()
                    timings = []
                    for _ in range(args.repeats):
                        start = time.perf_counter()
                        result = model(tensor)
                        torch.cuda.synchronize()
                        timings.append(time.perf_counter() - start)
                        del result
                        result = None
                seconds = statistics.median(timings)
                record.update(status='ready', seconds=round(seconds, 4),
                    images_per_second=round(batch / seconds, 4),
                    peak_vram_mib=round(torch.cuda.max_memory_allocated() / 1024**2),
                    reserved_vram_mib=round(torch.cuda.max_memory_reserved() / 1024**2))
            except torch.OutOfMemoryError:
                record.update(status='out_of_memory')
            records.append(record)
            print(json.dumps(record), flush=True)
            del tensor, result
            gc.collect()
            torch.cuda.empty_cache()
            write_json(args.root / 'benchmark.json', {'gpu': torch.cuda.get_device_name(),
                'torch': torch.__version__, 'cuda': torch.version.cuda, 'whole_frame': True,
                'model_sha256': MODEL_SHA256, 'results': records})
            if record['status'] == 'out_of_memory':
                break


def run(args, model, rows):
    args.output_root.mkdir(parents=True, exist_ok=True)
    settings = {**DEFAULT_SETTINGS, 'layout': args.layout,
        'webp_method': args.webp_method, 'webp_quality': args.webp_quality}
    manifest = args.output_root / 'manifest.json'
    old = json.loads(manifest.read_text()) if manifest.exists() else {}
    results, remaining = {}, []
    for row in rows:
        record = old.get('results', {}).get(row['resource'])
        if compatible(old, settings) and ready(record, row, args.output_root):
            results[row['resource']] = bind_record(record, row, settings)
        else:
            remaining.append(row)
    extra = dict(gpu=torch.cuda.get_device_name(), torch=torch.__version__, cuda=torch.version.cuda,
        batch=args.batch, webp_workers=args.workers, encoder_backend=args.encoder_backend,
        skipped=len(results), processed=0, failed=0, batches=[])
    report = pack_report(rows, results, settings, **extra)
    write_json(manifest, report)
    print(json.dumps({'event': 'resume', 'skipped': len(results), 'remaining': len(remaining)}), flush=True)
    if not remaining:
        print(json.dumps({'event': 'complete', 'skipped': len(results), 'processed': 0}), flush=True)
        return
    layout = torch.channels_last if args.layout == 'channels_last' else torch.contiguous_format
    model.model.to(memory_format=layout)
    groups = defaultdict(list)
    for row in remaining:
        groups[tuple(row['size'])].append(row)
    jobs = [group[start:start + args.batch] for group in groups.values()
        for start in range(0, len(group), args.batch)]
    pending = deque()
    start = time.perf_counter()
    torch.cuda.reset_peak_memory_stats()

    def save():
        report['ready_count'] = sum(r.get('status') == 'ready' for r in results.values())
        report['complete'] = report['ready_count'] == len(rows)
        report['elapsed_seconds'] = round(time.perf_counter() - start, 3)
        write_json(manifest, report)

    def failure(row, error):
        results[row['resource']] = dict(status='error', input_sha256=row['sha256'],
            path=output_path(row), error=f'{type(error).__name__}: {error}')
        report['failed'] += 1
        save()
        print(json.dumps({'event': 'error', 'resource': row['resource'], 'error': str(error)}), flush=True)

    def collect(item):
        future, row = item
        try:
            result = bind_record(future.result(), row, settings)
            results[row['resource']] = result
            report['processed'] += 1
            save()
            print(json.dumps({'event': 'encoded', **result}), flush=True)
        except Exception as error:
            failure(row, error)

    def prepare_group(group):
        prepared = []
        for row in group:
            try:
                prepared.append(prepare(args.root, row))
            except Exception as error:
                prepared.append({'row': row, 'error': error})
        return prepared

    encoders = (futures.ProcessPoolExecutor(max_workers=args.workers, mp_context=multiprocessing.get_context('spawn'))
        if args.encoder_backend == 'processes' else futures.ThreadPoolExecutor(max_workers=args.workers))
    with futures.ThreadPoolExecutor(max_workers=2) as prefetch, encoders:
        prepared_jobs = deque(prefetch.submit(prepare_group, group) for group in jobs[:2])
        for index, group in enumerate(jobs):
            prepared = prepared_jobs.popleft().result()
            if index + 2 < len(jobs):
                prepared_jobs.append(prefetch.submit(prepare_group, jobs[index + 2]))
            for item in prepared:
                if 'error' in item:
                    failure(item['row'], item['error'])
            prepared = [item for item in prepared if 'error' not in item]
            if not prepared:
                continue
            tensor = output = None
            try:
                tensor = tensor_for(prepared, layout)
                torch.cuda.synchronize()
                infer_start = time.perf_counter()
                with torch.inference_mode():
                    output = model(tensor)
                    if not torch.isfinite(output).all().item():
                        raise ValueError('Non-finite model output')
                    torch.cuda.synchronize()
                    infer_seconds = time.perf_counter() - infer_start
                    pixels = output.clamp_(0, 1).mul_(255).round_().byte().permute(0, 2, 3, 1).contiguous().cpu().numpy()
            except Exception as error:
                for item in prepared:
                    failure(item['row'], error)
                del tensor, output
                torch.cuda.empty_cache()
                continue
            batch_record = {'resources': [item['row']['resource'] for item in prepared], 'inference_seconds': round(infer_seconds, 3)}
            report['batches'].append(batch_record)
            print(json.dumps({'event': 'inferred', **batch_record}), flush=True)
            del tensor, output
            for image_pixels, item in zip(pixels, prepared):
                item['inference_seconds'] = round(infer_seconds / len(prepared), 3)
                pending.append((encoders.submit(encode, image_pixels, item, args.output_root, args.webp_method, args.webp_quality), item['row']))
            del pixels, prepared
            while pending and (pending[0][0].done() or len(pending) >= args.workers * 2):
                collect(pending.popleft())
        while pending:
            collect(pending.popleft())
    report.update(elapsed_seconds=round(time.perf_counter() - start, 3),
        peak_vram_mib=round(torch.cuda.max_memory_allocated() / 1024**2),
        images_per_second=round(report['processed'] / (time.perf_counter() - start), 4))
    save()
    print(json.dumps({'event': 'complete', **{key: value for key, value in report.items() if key not in ('results', 'batches', 'aliases', 'source_map')}}), flush=True)
    if not report['complete']:
        raise SystemExit(1)


def main():
    global torch
    import torch
    from spandrel import ModelLoader
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode', choices=['benchmark', 'run'])
    parser.add_argument('--root', type=Path, required=True)
    parser.add_argument('--output-root', type=Path)
    parser.add_argument('--samples', type=Path)
    parser.add_argument('--batches', type=int, nargs='+', default=[1, 2, 3])
    parser.add_argument('--repeats', type=int, default=2)
    parser.add_argument('--batch', type=int, default=1)
    parser.add_argument('--layout', choices=['contiguous', 'channels_last'], default='channels_last')
    parser.add_argument('--workers', type=int, default=12)
    parser.add_argument('--encoder-backend', choices=['threads', 'processes'], default='threads')
    parser.add_argument('--webp-method', type=int, default=1)
    parser.add_argument('--webp-quality', type=int, default=50, help='Lossless encoder effort; does not change pixels')
    args = parser.parse_args()
    if args.mode == 'run' and args.output_root is None:
        parser.error('run requires --output-root')
    if min(args.batches + [args.batch, args.workers, args.repeats]) < 1:
        parser.error('batch, worker and repeat counts must be positive')
    rows = load_tasks(args.samples or args.root / 'samples.json')
    if args.mode == 'run':
        import fcntl
        import signal
        def interrupted(_signal, _frame):
            raise KeyboardInterrupt('Stop requested; completed files remain resumable')
        signal.signal(signal.SIGTERM, interrupted)
        args.output_root.mkdir(parents=True, exist_ok=True)
        lock = (args.output_root / '.run.lock').open('a')
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            raise SystemExit('Another process is already writing this output directory')
    torch.set_num_threads(2)
    torch.backends.cudnn.benchmark = True
    torch.backends.cudnn.benchmark_limit = 4
    weights = args.root / 'models/4x-AnimeSharp.pth'
    assert digest(weights) == MODEL_SHA256, 'Incorrect model weights'
    model = ModelLoader().load_from_file(str(weights)).cuda().eval()
    assert model.scale == 4 and model.supports_half
    model = model.half()
    metrics_path = (args.output_root if args.mode == 'run' else args.root) / ('gpu-run.csv' if args.mode == 'run' else 'gpu-benchmark.csv')
    metrics_path.parent.mkdir(parents=True, exist_ok=True)
    with metrics_path.open('w') as metrics:
        monitor = subprocess.Popen(['nvidia-smi', '--query-gpu=timestamp,utilization.gpu,memory.used,power.draw',
            '--format=csv,noheader,nounits', '-l', '1'], stdout=metrics, stderr=subprocess.DEVNULL)
        try:
            if args.mode == 'benchmark':
                benchmark(args, model, rows)
            else:
                run(args, model, rows)
        finally:
            monitor.terminate()
            monitor.wait(timeout=5)


if __name__ == '__main__':
    main()
