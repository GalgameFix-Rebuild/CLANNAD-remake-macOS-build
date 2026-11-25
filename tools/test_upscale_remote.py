"""Opt-in real-GPU acceptance test; uses two current images and a private test directory."""
import argparse
import contextlib
import datetime
import io
import json
from pathlib import Path
import shutil
import subprocess
import time
from types import SimpleNamespace
import zipfile

import upscale_assets as app
from upscale_common import load_tasks, write_json


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--host', default='root@cpod-1y47lgd2lhz4-s1.podtcp.compshare.cn')
    parser.add_argument('--port', type=int, default=29334)
    parser.add_argument('--control', default='/tmp/clannad-sr5090-%C')
    parser.add_argument('--remote-root', default='/workspace/clannad-animesharp')
    args = parser.parse_args()
    remote = app.Remote(args)
    tag = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S')
    local = app.BASE / 'artifacts/upscale/validation' / tag
    output = args.remote_root + '/validation/' + tag
    local.mkdir(parents=True)
    manifest = local / ('test-' + tag + '.json')
    rows = [row for row in load_tasks(app.DEFAULT_MANIFEST) if row['resource'] in ['FGNG17A', 'CGNG13D']]
    assert len(rows) == 2
    write_json(manifest, rows)
    app.upload(remote, manifest, rows, 2)
    checks = []
    bad = dict(resource='TEST_MISSING_INPUT', source='assets/art/validation/missing.png',
        sha256='0' * 64, size=[10, 10], alpha=False)
    write_json(manifest, rows + [bad])
    remote.put(manifest, args.remote_root + '/jobs/' + manifest.name)
    for attempt in range(2):
        try:
            app.run_remote(remote, manifest, output, False)
            raise AssertionError('A missing input must return nonzero')
        except subprocess.CalledProcessError:
            report = remote.report(output)
            assert report['ready_count'] == 2 and report['failed'] == 1 and not report['complete']
            if attempt:
                assert report['skipped'] == 2 and report['processed'] == 0
            checks.append('failure-keeps-good-outputs' if not attempt else 'resume-skips-good-outputs')
    write_json(manifest, rows)
    remote.put(manifest, args.remote_root + '/jobs/' + manifest.name)
    remote.python('from pathlib import Path;import sys;Path(sys.argv[1]).write_bytes(b"intentional-test-corruption")',
        output + '/' + rows[0]['path'])
    app.run_remote(remote, manifest, output, False)
    report = remote.report(output)
    assert report['complete'] and report['processed'] == 1 and report['skipped'] == 1
    checks.append('corrupt-output-is-rebuilt')
    with contextlib.redirect_stdout(io.StringIO()) as captured:
        app.run_remote(remote, manifest, output, True)
    launch = json.loads(captured.getvalue())
    for _ in range(90):
        report = remote.report(output)
        if report.get('complete') and report.get('skipped') == 2 and report.get('processed') == 0:
            break
        time.sleep(0.5)
    else:
        raise AssertionError('Background resume did not finish; inspect ' + launch['log'])
    checks.append('detached-run-and-resume')
    pack = local / 'pack'
    app.fetch(remote, rows, output, pack, 2)
    assert not app.verify(rows, pack)
    checks.append('real-transfer-and-sha256-verification')
    archive = local / 'test-pack.zip'
    app.package(rows, pack, archive)
    with zipfile.ZipFile(archive) as bundle:
        assert len(bundle.namelist()) == 3
        assert all(name.startswith('art-upscaled/4x/') for name in bundle.namelist())
    checks.append('player-archive-layout')
    result = dict(passed=True, checks=checks, gpu=report.get('gpu'), resources=[row['resource'] for row in rows])
    write_json(local / 'result.json', result)
    archive.unlink()
    shutil.rmtree(pack)
    remote.python('import shutil,sys;from pathlib import Path;p=Path(sys.argv[1]);assert p.parent.name=="validation";shutil.rmtree(p)', output)
    print(json.dumps({'acceptance': 'passed', 'checks': checks, 'report': str(local / 'result.json')}), flush=True)


if __name__ == '__main__':
    main()
