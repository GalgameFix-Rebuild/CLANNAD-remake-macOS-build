"""Run a minimal script on the supplied original engine in an isolated fixture.

Only the fixture is writable in the engine's mount namespace. No user save or
profile is imported. Resource links resolve to the read-only original directory.
The original engine is executed; this tool is development-only, not a runtime
dependency of the remake. Requires the existing Wine runner, Xvfb and bwrap.
"""
from __future__ import annotations

import argparse
import fcntl
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import time

from siglus_ssu.sav import _parse_global_or_config

BASE = Path(__file__).resolve().parents[1]
ORIGINAL = BASE.parent/'【官方中文】CLANNAD'
ROOT = BASE/'reference/verification/harness-v1'
WINE = Path(os.environ.get('CLANNAD_PROBE_WINE', str(Path.home()/'.local/share/lutris/runners/wine/wine-10.16-staging-amd64-wow64-x86_64/bin/wine')))
DONE = 734921


def sha(path):
    with path.open('rb') as handle:
        return hashlib.file_digest(handle, 'sha256').hexdigest()


def save(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2)+'\n', encoding='utf-8')


def prepare(name, source, overrides):
    if not re.fullmatch(r'[a-z0-9][a-z0-9_-]*', name):
        raise ValueError('Use a simple unique fixture name.')
    run = ROOT/'runs'/name
    run.mkdir(parents=True, exist_ok=False)
    src, game = run/'source', run/'game'
    src.mkdir(); game.mkdir()
    for filename in ('SiglusEngine_Steam.exe', 'steam_api.dll', 'SteamConfig.ini'):
        shutil.copy2(ORIGINAL/filename, game/filename)
    for directory in ('g00', 'dat', 'bgm', 'wav', 'gan', 'koe', 'mov'):
        (game/directory).symlink_to(ORIGINAL/directory, target_is_directory=True)
    shutil.copy2(BASE/'reference/original/scripts/source/暗号.dat', src/'暗号.dat')
    config = (BASE/'reference/original/config/Gameexe.ini').read_text(encoding='utf-8-sig')
    overrides = {'#START_SCENE': '"probe", 00', '#GAMENAME': '"CLANNAD semantics probe"', **overrides}
    for key, value in overrides.items():
        pattern = r'(?m)^'+re.escape(key)+r'\s*=.*$'
        if not re.search(pattern, config):
            raise ValueError(f'No original config key {key}')
        config = re.sub(pattern, lambda _: key+' = '+value, config)
    (src/'Gameexe.ini').write_text(config, encoding='utf-8')
    (src/'probe.ss').write_text(source, encoding='utf-8')
    with (run/'compile.log').open('w') as out:
        subprocess.run([str(BASE/'.build-deps/media-venv/bin/siglus-ssu'), '-c', '--charset', 'utf8',
                        '--serial', str(src), str(game/'SceneZH.pck')],
                       cwd=BASE, stdout=out, stderr=subprocess.STDOUT, check=True, timeout=60)
    shutil.copy2(game/'Gameexe.dat', game/'GameexeZH.dat')
    return run


def wrapped(command, game):
    # A read-only root also protects the original files behind resource links.
    return ['bwrap', '--ro-bind', '/', '/', '--dev-bind', '/dev', '/dev',
            '--bind', str(ROOT), str(ROOT), '--bind', str(ROOT/'tmp'), '/tmp',
            '--ro-bind', '/tmp/.X11-unix', '/tmp/.X11-unix', '--chdir', str(game), '--', *map(str, command)]


def run_probe(run, timeout, audio=False, *, label=None, marker=DONE, phase=None):
    game = run/'game'
    record = run/phase if phase else run
    if phase:
        record.mkdir(exist_ok=False)
    snapshots = record/'inputs'
    snapshots.mkdir(exist_ok=False)
    for path in [run/'source/probe.ss', run/'source/Gameexe.ini', game/'SceneZH.pck', game/'GameexeZH.dat']:
        shutil.copy2(path, snapshots/path.name)
    ROOT.mkdir(parents=True, exist_ok=True); (ROOT/'tmp').mkdir(exist_ok=True)
    display = next(':'+str(n) for n in range(93, 110) if not Path('/tmp/.X11-unix/X'+str(n)).exists())
    env = dict(os.environ, DISPLAY=display, WINEPREFIX=str(ROOT/'wine-prefix'),
               WINEDEBUG='-all', WINEDLLOVERRIDES='winemenubuilder.exe=d', WINEESYNC='0', WINEFSYNC='0')
    original_ids = {name: sha(ORIGINAL/name) for name in ('SiglusEngine_Steam.exe', 'SceneZH.pck', 'GameexeZH.dat')}
    manifest = {'version': 1, 'evidence_mode': 'H', 'fixture_id': run.name,
                'started_utc': datetime.now(timezone.utc).isoformat(),
                'engine_profile': 'unknown', 'compiler_const_profile': 0,
                'entry_label': label,
                'probe_tool_sha256': sha(Path(__file__).resolve()),
                'wine': str(WINE), 'wine_version': subprocess.check_output([str(WINE), '--version'], text=True).strip(),
                'display': display, 'original_hashes_before': original_ids,
                'inputs': {str(p.relative_to(run)): sha(p) for p in [run/'source/probe.ss', run/'source/Gameexe.ini',
                           game/'SceneZH.pck', game/'GameexeZH.dat', game/'SiglusEngine_Steam.exe']},
                'isolation': 'bwrap read-only /; only the owned fixture and its /tmp are writable; no user saves imported',
                'input_snapshot': {str(p.relative_to(record)): sha(p) for p in snapshots.iterdir()},
                'complete_marker': {'bank': 'Z', 'index': 1999, 'value': marker}, 'audio_requested': audio}
    save(record/'manifest.json', manifest)
    xvfb = recorder = process = None
    sink_id = None
    result = None
    started = time.monotonic()
    try:
        with (record/'xvfb.log').open('w') as out:
            xvfb = subprocess.Popen(['Xvfb', display, '-screen', '0', '1280x1000x24', '-nolisten', 'tcp', '-ac'],
                                    stdout=out, stderr=subprocess.STDOUT)
        for _ in range(30):
            if Path('/tmp/.X11-unix/X'+display[1:]).exists(): break
            if xvfb.poll() is not None: raise RuntimeError('Owned Xvfb failed.')
            time.sleep(.05)
        if audio:
            sink = 'clannad_probe_'+str(os.getpid())
            sink_id = subprocess.check_output(['pactl', 'load-module', 'module-null-sink', 'sink_name='+sink,
                                               'rate=44100', 'channels=2'], text=True).strip()
            env['PULSE_SINK'] = sink
            with (record/'audio-capture.log').open('w') as out:
                recorder = subprocess.Popen(['ffmpeg', '-hide_banner', '-loglevel', 'warning', '-y', '-f', 'pulse',
                    '-i', sink+'.monitor', '-ar', '44100', '-ac', '2', '-c:a', 'pcm_s16le', str(record/'audio.wav')],
                    stdout=out, stderr=subprocess.STDOUT)
            time.sleep(.25)
        arguments = [WINE, game/'SiglusEngine_Steam.exe']
        if label is not None:
            arguments += ['/start=probe', '/z_no='+str(label), '/end_start']
        command = wrapped(arguments, game)
        with (record/'engine.log').open('w') as out:
            process = subprocess.Popen(command, env=env, stdout=out, stderr=subprocess.STDOUT)
        savefile = game/'savedata_zh/global.sav'
        while time.monotonic()-started < timeout:
            if savefile.exists():
                try:
                    parsed = _parse_global_or_config(savefile.read_bytes())
                    payload = parsed['payload']
                    if payload['Z'][1999] == marker:
                        result = {'status': 'complete_marker_observed', 'elapsed_wall_seconds': time.monotonic()-started,
                                  'global_sha256': sha(savefile), 'global_version': [parsed['major'], parsed['minor']],
                                  'G': payload['G'], 'Z': payload['Z'], 'global_namae': payload['global_namae']}
                        break
                except (ValueError, RuntimeError, KeyError, TypeError, IndexError, UnicodeError):
                    pass  # Engine may be in the middle of writing its file.
            if process.poll() is not None:
                raise RuntimeError(f'Engine exited without completion marker: {process.returncode}')
            time.sleep(.05)
        if result is None:
            subprocess.run(['import', '-display', display, '-window', 'root', str(record/'failure.png')], timeout=10)
            raise RuntimeError('No native completion marker before timeout; inspect failure.png and engine.log.')
        time.sleep(.2)
    finally:
        if recorder and recorder.poll() is None:
            recorder.send_signal(2)
            try: recorder.wait(timeout=5)
            except subprocess.TimeoutExpired: recorder.kill(); recorder.wait()
        if process:
            # The prefix is owned and its server socket is inside the same /tmp
            # namespace. Never stop another Wine prefix or search/kill by name.
            subprocess.run(wrapped([WINE.parent/'wineserver', '-k'], game), env=env,
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=10)
            try: process.wait(timeout=5)
            except subprocess.TimeoutExpired: process.terminate(); process.wait(timeout=5)
        if sink_id:
            subprocess.run(['pactl', 'unload-module', sink_id], check=True)
        if xvfb:
            xvfb.terminate(); xvfb.wait(timeout=5)
        after = {name: sha(ORIGINAL/name) for name in original_ids}
        manifest['original_hashes_after'] = after
        manifest['original_inputs_unchanged'] = after == original_ids
        save(record/'manifest.json', manifest)
    if not manifest['original_inputs_unchanged']:
        raise RuntimeError('Original input identity changed.')
    shutil.copy2(game/'savedata_zh/global.sav', record/'global.sav')
    if sha(record/'global.sav') != result['global_sha256']:
        raise RuntimeError('Observed global save changed before evidence was archived.')
    save(record/'result.json', result)
    print(json.dumps({'fixture': run.name, 'status': result['status'],
                      'elapsed_wall_seconds': round(result['elapsed_wall_seconds'], 3),
                      'original_inputs_unchanged': True}, indent=2), flush=True)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('name')
    parser.add_argument('source', type=Path)
    parser.add_argument('--config', type=Path, help='JSON map from exact original config keys to replacement RHS.')
    parser.add_argument('--timeout', type=float, default=45)
    parser.add_argument('--audio', action='store_true')
    args = parser.parse_args()
    if not WINE.exists(): raise SystemExit('Configured existing Wine runner is missing.')
    overrides = json.loads(args.config.read_text()) if args.config else {}
    ROOT.mkdir(parents=True, exist_ok=True)
    with (ROOT/'probe.lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        run = prepare(args.name, args.source.read_text(encoding='utf-8'), overrides)
        run_probe(run, args.timeout, args.audio)


if __name__ == '__main__':
    main()
