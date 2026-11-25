"""Prepare, transfer, resume and package the optional AnimeSharp 4x asset pack."""
import argparse
import concurrent.futures as futures
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
import zipfile

from upscale_common import (DEFAULT_SETTINGS, MODEL_MIRROR, MODEL_SHA256, MODEL_URL,
    bind_record, compatible, digest, load_tasks, output_path, pack_report, ready,
    relative_path, write_json)

BASE = Path(__file__).resolve().parents[1]
DEFAULT_MANIFEST = BASE / 'artifacts/upscale/tasks.json'
DEFAULT_PACK = BASE / 'assets/art-upscaled/4x'


def inventory(destination, resources=None, limit=None):
    from PIL import Image
    build = (BASE / 'build.rs').read_text()
    start = build.index('for folder in [', build.index('let mut arts'))
    folders = re.findall(r'"(assets/art/[^\"]+)"', build[start:build.index('] {', start)])
    files = {path for folder in folders for path in (BASE / folder).glob('*.png')}
    render = (BASE / 'src/render.rs').read_text()
    explicit = re.findall(r'include_bytes!\("\.\./(assets/art/[^\"]+\.png)"\)', render)
    excluded = {'assets/art/title-v1/lights.png': 'Original light atlas, not a redrawn image'}
    files.update(BASE / name for name in explicit if name not in excluded)
    hashes, groups, by_resource = {}, {}, {}
    chapter_files = {path for folder in folders for path in (BASE / folder).glob('*.png')}
    for path in sorted(files):
        real = path.resolve()
        real.relative_to((BASE / 'assets/art').resolve())
        if real not in hashes:
            with Image.open(real) as image:
                hashes[real] = (digest(real), list(image.size), 'A' in image.getbands() or 'transparency' in image.info)
        sha, size, alpha = hashes[real]
        group = groups.setdefault(sha, dict(paths=[], resources=set(), size=size, alpha=alpha))
        group['paths'].append(path)
        if path in chapter_files:
            resource = path.stem.upper()
            if resource in by_resource and by_resource[resource] != sha:
                raise ValueError(f'Different current images use the same resource ID: {resource}')
            by_resource[resource] = sha
            group['resources'].add(resource)
    aliases = dict(re.findall(r'if resource\.eq_ignore_ascii_case\("([^\"]+)"\)\s*\{\s*"([^\"]+)"', build))
    array_aliases = re.search(r'if\s*\[([^]]+)\]\s*\.iter\(\)\s*\.any\(\|alias\|alias\.eq_ignore_ascii_case\(resource\)\)\s*\{\s*"([^\"]+)"', build, re.S)
    if array_aliases:
        aliases.update({name: array_aliases[2] for name in re.findall(r'"([^\"]+)"', array_aliases[1])})
    for alias, canonical in aliases.items():
        if canonical.upper() in by_resource:
            groups[by_resource[canonical.upper()]]['resources'].add(alias.upper())
    rows = []
    for sha, group in groups.items():
        paths = sorted(group['paths'], key=lambda p: (p.is_symlink(), p.as_posix()))
        source = paths[0].relative_to(BASE).as_posix()
        ids = sorted(group['resources'])
        resource = Path(source).stem.upper() if Path(source).stem.upper() in ids else (ids[0] if ids else 'file:' + source)
        row = dict(resource=resource, source=source, sha256=sha, size=group['size'], alpha=group['alpha'],
            resources=ids, source_paths=sorted({p.relative_to(BASE).as_posix() for p in paths}))
        row['path'] = output_path(row)
        if resources and not set(name.upper() for name in resources).intersection({resource.upper(), *ids}):
            continue
        rows.append(row)
    rows.sort(key=lambda row: row['source'])
    if limit:
        rows = rows[:limit]
    if not rows:
        raise ValueError('No matching formal artwork')
    write_json(destination, dict(format_version=1, source_root='assets/art', assets=rows,
        task_count=len(rows), bindings=sum(len(row['resources']) for row in rows),
        excluded=excluded, filtered=bool(resources or limit)))
    load_tasks(destination)
    return rows


class Remote:
    def __init__(self, args):
        self.host, self.port, self.root = args.host, str(args.port), args.remote_root
        self.options = ['-o', 'ControlPath=' + args.control, '-o', 'BatchMode=yes',
            '-o', 'ConnectTimeout=20', '-o', 'StrictHostKeyChecking=accept-new']

    def run(self, argv, payload=None, capture=True):
        result = subprocess.run(['ssh', *self.options, '-p', self.port, self.host, shlex.join(map(str, argv))],
            input=json.dumps(payload) if payload is not None else None, text=True,
            stdout=subprocess.PIPE if capture else None, check=True)
        return result.stdout if capture else None

    def python(self, code, *args, payload=None):
        return self.run(['python3', '-c', code, *args], payload)

    def put(self, local, remote):
        subprocess.run(['scp', '-q', *self.options, '-P', self.port, str(local), self.host + ':' + shlex.quote(str(remote))], check=True)

    def get(self, remote, local):
        subprocess.run(['scp', '-q', *self.options, '-P', self.port, self.host + ':' + shlex.quote(str(remote)), str(local)], check=True)

    def report(self, output):
        return json.loads(self.run(['cat', output + '/manifest.json']))


def upload_tools(remote):
    remote.run(['mkdir', '-p', remote.root + '/bin', remote.root + '/models', remote.root + '/jobs'])
    for local, name in [('upscale_animesharp_fullframe.py', 'upscale_fullframe.py'), ('upscale_common.py', 'upscale_common.py')]:
        remote.put(BASE / 'tools' / local, remote.root + '/' + name)


def setup(remote):
    upload_tools(remote)
    exists = remote.python('from pathlib import Path;import sys;sys.stdout.write(str(Path(sys.argv[1]).exists()))', remote.root + '/bin/uv').strip()
    if exists != 'True':
        uv = shutil.which('uv')
        if not uv:
            raise ValueError('Install uv locally or provide the remote bin/uv first')
        remote.put(uv, remote.root + '/bin/uv')
    remote.run(['chmod', '+x', remote.root + '/bin/uv'])
    code = '''import hashlib, pathlib, subprocess, sys, urllib.request
root=pathlib.Path(sys.argv[1]); uv=str(root/'bin/uv'); python=root/'.venv/bin/python'
if not python.exists(): subprocess.run([uv,'venv',str(root/'.venv'),'--python','/usr/bin/python3'],check=True)
check="import torch,torchvision,spandrel,PIL,numpy,scipy; assert torch.cuda.is_available(); assert torch.__version__=='2.8.0+cu128'"
if subprocess.run([str(python),'-c',check],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL).returncode:
    subprocess.run([uv,'pip','install','--python',str(python),'--index-url','https://pypi.tuna.tsinghua.edu.cn/simple','torch==2.8.0','torchvision==0.23.0','spandrel==0.4.2','pillow==12.3.0','numpy==2.2.6','scipy==1.15.3'],check=True)
target=root/'models/4x-AnimeSharp.pth'; expected=sys.argv[2]
if not target.exists() or hashlib.sha256(target.read_bytes()).hexdigest()!=expected:
    part=target.with_suffix('.pth.part')
    for url in sys.argv[3:]:
        try:
            subprocess.run(['curl','-fL','--connect-timeout','15','--max-time','240',url,'-o',str(part)],check=True)
            if hashlib.sha256(part.read_bytes()).hexdigest()!=expected: raise ValueError('Model checksum mismatch')
            part.replace(target); break
        except Exception as error: print(str(error),file=sys.stderr)
    else: raise SystemExit('No verified model download succeeded')
subprocess.run([str(python),'-c',"import torch; print(torch.__version__,torch.version.cuda,torch.cuda.get_device_name(0))"],check=True)
'''
    remote.run(['python3', '-c', code, remote.root, MODEL_SHA256, MODEL_MIRROR, MODEL_URL], capture=False)


def upload(remote, manifest, rows, transfers):
    upload_tools(remote)
    missing = json.loads(remote.python('''import hashlib,json,sys
from pathlib import Path
root=Path(sys.argv[1]); rows=json.load(sys.stdin)
print(json.dumps([row for row in rows if not (root/'source'/row['source']).is_file() or hashlib.sha256((root/'source'/row['source']).read_bytes()).hexdigest()!=row['sha256']]))
''', remote.root, payload=rows))
    folders = sorted({str(Path(remote.root) / 'source' / Path(row['source']).parent) for row in missing})
    if folders:
        remote.run(['mkdir', '-p', *folders])
    def send(row):
        if digest(BASE / row['source']) != row['sha256']:
            raise ValueError(f"Changed local source: {row['resource']}; regenerate the inventory")
        remote.put(BASE / row['source'], remote.root + '/source/' + row['source'] + '.upload')
    with futures.ThreadPoolExecutor(max_workers=transfers) as pool:
        list(pool.map(send, missing))
    remote.python('''import hashlib,json,sys
from pathlib import Path
root=Path(sys.argv[1])
for row in json.load(sys.stdin):
    path=root/'source'/row['source']; part=path.with_name(path.name+'.upload')
    if not part.exists() or hashlib.sha256(part.read_bytes()).hexdigest()!=row['sha256']: raise ValueError(row['resource'])
    part.replace(path)
''', remote.root, payload=missing)
    job = remote.root + '/jobs/' + manifest.name
    remote.put(manifest, job + '.upload')
    remote.run(['mv', job + '.upload', job])
    print(json.dumps(dict(uploaded=len(missing), reused=len(rows) - len(missing), remote_manifest=job)))


def seed(manifest, rows, source_manifest, pack):
    previous = json.loads(source_manifest.read_text())
    if not compatible(previous):
        raise ValueError('Seed does not match the selected model, full-frame and lossless encoding settings')
    current = json.loads(manifest.read_text()) if manifest.exists() else {}
    results = current.get('results', {}) if compatible(current) else {}
    by_hash = {row['sha256']: row for row in rows}
    count = 0
    for old in previous['results'].values():
        row = by_hash.get(old.get('input_sha256'))
        if not row or not old.get('lossless_verified') or old.get('size') != [n * 4 for n in row['size']]:
            continue
        if digest(BASE / row['source']) != row['sha256']:
            continue
        source = source_manifest.parent / relative_path(old['path'])
        if not source.is_file() or digest(source) != old['sha256']:
            continue
        target = pack / output_path(row)
        target.parent.mkdir(parents=True, exist_ok=True)
        if source.resolve() != target.resolve():
            if source.is_symlink():
                temporary = target.with_suffix('.webp.seed')
                if temporary.exists():
                    temporary.unlink()
                os.link(source.resolve(), temporary)
                temporary.replace(target)
            elif target.exists() and digest(target) == old['sha256']:
                source.unlink()
                source.symlink_to(os.path.relpath(target, source.parent))
            else:
                shutil.move(str(source), str(target))
                source.symlink_to(os.path.relpath(target, source.parent))
        results[row['resource']] = bind_record(old, row, DEFAULT_SETTINGS)
        count += 1
    results = {row['resource']: results[row['resource']] for row in rows
        if row['resource'] in results and ready(results[row['resource']], row, pack)}
    write_json(manifest, pack_report(rows, results, seeded=count))
    print(json.dumps(dict(seeded=count, ready=len(results), total=len(rows))))


def run_remote(remote, manifest, output, background):
    command = ['env', 'OPENBLAS_NUM_THREADS=1', 'OMP_NUM_THREADS=1', remote.root + '/.venv/bin/python', '-u',
        remote.root + '/upscale_fullframe.py', 'run', '--root', remote.root,
        '--samples', remote.root + '/jobs/' + manifest.name, '--output-root', output,
        '--batch', '1', '--layout', 'channels_last', '--workers', '12', '--encoder-backend', 'threads',
        '--webp-method', '1', '--webp-quality', '50']
    if not background:
        remote.run(command, capture=False)
        return
    code = '''import json,subprocess,sys,time
from pathlib import Path
payload=json.load(sys.stdin); root=Path(sys.argv[1]); root.mkdir(parents=True,exist_ok=True)
log=root/('run-'+str(time.time_ns())+'.log')
with log.open('w') as stream:
    process=subprocess.Popen(payload,stdin=subprocess.DEVNULL,stdout=stream,stderr=subprocess.STDOUT,start_new_session=True)
info=dict(pid=process.pid,log=str(log),output=str(root)); (root/'job.json').write_text(json.dumps(info))
print(json.dumps(info))
'''
    print(remote.python(code, output, payload=command).strip())


def seed_remote(remote, manifest, source_manifest, output):
    code = '''import fcntl,json,os,shutil,sys
from pathlib import Path
sys.path.insert(0,sys.argv[1])
from upscale_common import *
root=Path(sys.argv[1]); tasks=load_tasks(sys.argv[2]); source_manifest=Path(sys.argv[3]); output=Path(sys.argv[4])
output.mkdir(parents=True,exist_ok=True)
lock=(output/'.run.lock').open('a'); fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
previous=json.loads(source_manifest.read_text())
if not compatible(previous): raise ValueError('Incompatible seed report')
existing=output/'manifest.json'; current=json.loads(existing.read_text()) if existing.exists() else {}
records=current.get('results',{}) if compatible(current) else {}
by_hash={row['sha256']:row for row in tasks}; count=0
for record in previous['results'].values():
    row=by_hash.get(record.get('input_sha256'))
    if not row or not record.get('lossless_verified') or record.get('size')!=[n*4 for n in row['size']]: continue
    if digest(root/'source'/row['source'])!=row['sha256']: continue
    source=source_manifest.parent/relative_path(record['path']); target=output/output_path(row)
    if not source.is_file() or digest(source)!=record['sha256']: continue
    target.parent.mkdir(parents=True,exist_ok=True)
    if source.resolve()!=target.resolve():
        if source.is_symlink():
            part=target.with_suffix('.webp.seed')
            if part.exists(): part.unlink()
            os.link(source.resolve(),part); part.replace(target)
        else:
            if target.exists() and digest(target)==record['sha256']: source.unlink()
            else: shutil.move(str(source),str(target))
            source.symlink_to(os.path.relpath(target,source.parent))
    records[row['resource']]=bind_record(record,row,DEFAULT_SETTINGS); count+=1
records={row['resource']:records[row['resource']] for row in tasks if row['resource'] in records and ready(records[row['resource']],row,output)}
write_json(existing,pack_report(tasks,records,seeded=count))
print(json.dumps(dict(seeded=count,ready=len(records),total=len(tasks))))
'''
    print(remote.python(code, remote.root, remote.root + '/jobs/' + manifest.name, source_manifest, output).strip())


def fetch(remote, rows, output, pack, transfers):
    report = remote.report(output)
    if not compatible(report):
        raise ValueError('Remote output uses a different model or processing configuration')
    local_file = pack / 'manifest.json'
    old = json.loads(local_file.read_text()) if local_file.exists() else {}
    records = old.get('results', {}) if compatible(old) else {}
    results = {row['resource']: bind_record(records[row['resource']], row, DEFAULT_SETTINGS) for row in rows
        if row['resource'] in records and ready(records[row['resource']], row, pack)}
    jobs = []
    for row in rows:
        record = report.get('results', {}).get(row['resource'], {})
        if (record.get('status', 'ready') == 'ready' and record.get('input_sha256') == row['sha256']
                and record.get('lossless_verified') and record.get('size') == [n * 4 for n in row['size']]):
            if row['resource'] not in results:
                jobs.append((row, record))
    def receive(item):
        row, record = item
        if digest(BASE / row['source']) != row['sha256']:
            raise ValueError(f"Changed source: {row['resource']}; refresh inventory first")
        source = relative_path(record['path']).as_posix()
        target = pack / output_path(row)
        target.parent.mkdir(parents=True, exist_ok=True)
        part = target.with_suffix('.webp.download')
        remote.get(output + '/' + source, part)
        if part.stat().st_size != record['bytes'] or digest(part) != record['sha256']:
            raise ValueError(f"Download checksum mismatch: {row['resource']}")
        part.replace(target)
        return row, record
    with futures.ThreadPoolExecutor(max_workers=transfers) as pool:
        pending = [pool.submit(receive, item) for item in jobs]
        errors = []
        for task in futures.as_completed(pending):
            try:
                row, record = task.result()
                results[row['resource']] = bind_record(record, row, DEFAULT_SETTINGS)
            except Exception as error:
                errors.append(str(error))
            write_json(local_file, pack_report(rows, results, gpu=report.get('gpu'), transfer_errors=errors))
    write_json(local_file, pack_report(rows, results, gpu=report.get('gpu'), transfer_errors=errors))
    print(json.dumps(dict(downloaded=len(jobs) - len(errors), ready=len(results), total=len(rows), errors=errors)))
    if errors:
        raise SystemExit(1)


def verify(rows, pack):
    report = json.loads((pack / 'manifest.json').read_text())
    errors = []
    if not compatible(report):
        errors.append('Incompatible processing settings')
    for row in rows:
        if digest(BASE / row['source']) != row['sha256']:
            errors.append('Changed source: ' + row['resource'])
        elif not ready(report.get('results', {}).get(row['resource']), row, pack):
            errors.append('Missing, stale or corrupt output: ' + row['resource'])
    return errors


def package(rows, pack, destination):
    errors = verify(rows, pack)
    if errors:
        raise ValueError('\n'.join(errors[:20]))
    manifest = json.loads((pack / 'manifest.json').read_text())
    if manifest['task_count'] != len(rows) or not manifest['complete']:
        raise ValueError('Pack manifest is incomplete or belongs to another inventory')
    destination.parent.mkdir(parents=True, exist_ok=True)
    temporary = destination.with_suffix('.zip.tmp')
    prefix = Path('art-upscaled/4x')
    with zipfile.ZipFile(temporary, 'w', compression=zipfile.ZIP_STORED, allowZip64=True) as archive:
        archive.write(pack / 'manifest.json', prefix / 'manifest.json')
        for row in rows:
            path = relative_path(manifest['results'][row['resource']]['path'])
            archive.write(pack / path, prefix / path)
    temporary.replace(destination)
    print(str(destination))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('command', choices=['inventory', 'subset', 'pending', 'setup', 'seed', 'seed-remote', 'upload', 'run', 'fetch', 'verify', 'status', 'stop', 'review', 'package'])
    parser.add_argument('--manifest', type=Path, default=DEFAULT_MANIFEST)
    parser.add_argument('--inventory', type=Path, default=DEFAULT_MANIFEST, help='Existing full inventory used by subset')
    parser.add_argument('--pack', type=Path, default=DEFAULT_PACK)
    parser.add_argument('--resource', action='append')
    parser.add_argument('--limit', type=int)
    parser.add_argument('--seed-manifest', type=Path)
    parser.add_argument('--archive', type=Path, default=BASE / 'dist/clannad-art-animesharp-4x.zip',
                        help='Output ZIP for extraction into the game assets directory')
    parser.add_argument('--host', default='root@cpod-1y47lgd2lhz4-s1.podtcp.compshare.cn')
    parser.add_argument('--port', type=int, default=29334)
    parser.add_argument('--control', default='/tmp/clannad-sr5090-%C')
    parser.add_argument('--remote-root', default='/workspace/clannad-animesharp')
    parser.add_argument('--remote-output', default='/workspace/clannad-animesharp/outputs/4x')
    parser.add_argument('--transfers', type=int, default=3)
    parser.add_argument('--background', action='store_true')
    args = parser.parse_args()
    if args.transfers < 1 or (args.limit is not None and args.limit < 1):
        parser.error('transfer and limit counts must be positive')
    if not re.fullmatch(r'[A-Za-z0-9_.@-]+', args.host):
        parser.error('Invalid SSH host')
    if not Path(args.remote_root).is_absolute() or not Path(args.remote_output).is_absolute():
        parser.error('Remote paths must be absolute')
    remote = Remote(args)
    if args.command in ('subset', 'pending'):
        if args.manifest.resolve() == args.inventory.resolve():
            parser.error('subset output must differ from its full inventory')
        rows = load_tasks(args.inventory)
        if args.command == 'pending':
            current_file = args.pack / 'manifest.json'
            report = json.loads(current_file.read_text()) if current_file.exists() else {}
            rows = [row for row in rows if not (compatible(report) and
                digest(BASE / row['source']) == row['sha256'] and
                ready(report.get('results', {}).get(row['resource']), row, args.pack))]
        if args.resource:
            wanted = {name.upper() for name in args.resource}
            rows = [row for row in rows if wanted.intersection({row['resource'].upper(), *row.get('resources', [])})]
        if args.limit:
            rows = rows[:args.limit]
        if not rows:
            parser.error('No matching tasks')
        write_json(args.manifest, dict(format_version=1, filtered=True, assets=rows, task_count=len(rows)))
        print(json.dumps(dict(tasks=len(rows), manifest=str(args.manifest))))
        return
    if args.command == 'inventory':
        rows = inventory(args.manifest, args.resource, args.limit)
        print(json.dumps(dict(tasks=len(rows), bindings=sum(len(row['resources']) for row in rows), manifest=str(args.manifest))))
        return
    if args.command == 'setup':
        setup(remote)
        return
    if args.command == 'stop':
        print(remote.python('''import json,os,signal,sys
from pathlib import Path
root=Path(sys.argv[1]); info=root/'job.json'
if not info.exists(): raise SystemExit('No managed background job is recorded')
pid=json.loads(info.read_text())['pid']; command=Path(f'/proc/{pid}/cmdline')
args=command.read_bytes().split(b'\\0') if command.exists() else []
if b'--output-root' in args and os.fsencode(str(root)) in args and any(arg.endswith(b'/upscale_fullframe.py') for arg in args):
    os.kill(pid,signal.SIGTERM); print(json.dumps(dict(signalled=pid)))
else: print(json.dumps(dict(running=False)))
''', args.remote_output).strip())
        return
    if args.command == 'status':
        remote.run(['nvidia-smi', '--query-gpu=name,utilization.gpu,memory.used,power.draw', '--format=csv,noheader'], capture=False)
        report = remote.report(args.remote_output)
        print(json.dumps({key: report.get(key) for key in ['task_count', 'ready_count', 'processed', 'skipped', 'failed', 'complete', 'elapsed_seconds']}))
        return
    rows = load_tasks(args.manifest)
    if args.command == 'seed':
        if not args.seed_manifest:
            parser.error('seed requires --seed-manifest')
        seed(args.pack / 'manifest.json', rows, args.seed_manifest, args.pack)
    elif args.command == 'upload':
        upload(remote, args.manifest, rows, args.transfers)
    elif args.command == 'seed-remote':
        if not args.seed_manifest or not args.seed_manifest.is_absolute():
            parser.error('seed-remote requires an absolute remote --seed-manifest')
        seed_remote(remote, args.manifest, str(args.seed_manifest), args.remote_output)
    elif args.command == 'run':
        run_remote(remote, args.manifest, args.remote_output, args.background)
    elif args.command == 'fetch':
        fetch(remote, rows, args.remote_output, args.pack, args.transfers)
    elif args.command == 'verify':
        errors = verify(rows, args.pack)
        print(json.dumps(dict(checked=len(rows), errors=errors), ensure_ascii=False))
        if errors:
            raise SystemExit(1)
    elif args.command == 'review':
        subprocess.run([sys.executable, str(BASE / 'tools/prepare_upscale_review.py'), '--pack-manifest', str(args.pack / 'manifest.json')], check=True)
    elif args.command == 'package':
        package(rows, args.pack, args.archive)


if __name__ == '__main__':
    try:
        main()
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        raise SystemExit(str(error))
