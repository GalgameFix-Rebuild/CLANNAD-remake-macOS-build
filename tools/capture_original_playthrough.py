"""Capture an unmodified original-game playthrough on an owned X11 display.

No entrypoint override, script recompile, user profile, or user save is used.
Send ordinary mouse/keyboard actions by appending JSON objects to commands.jsonl
in the printed evidence directory. Each action and capture is timestamped.
Only this newly created fixture and its private /tmp are writable to Wine.
"""
from __future__ import annotations

import argparse
import ctypes
import ctypes.util
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import time

BASE = Path(__file__).resolve().parents[1]
ORIGINAL = BASE.parent / '【官方中文】CLANNAD'
ROOT = BASE / 'reference/verification/natural-chapter1'
WINE = Path.home() / '.local/share/lutris/runners/wine/wine-10.16-staging-amd64-wow64-x86_64/bin/wine'
IDENTITY_FILES = ('SiglusEngine_Steam.exe', 'SceneZH.pck', 'GameexeZH.dat', 'steam_api.dll', 'SteamConfig.ini')


def sha(path):
    with Path(path).open('rb') as handle:
        return hashlib.file_digest(handle, 'sha256').hexdigest()


def save(path, data):
    Path(path).write_text(json.dumps(data, ensure_ascii=False, indent=2) + '\n')


def wrapped(command, run):
    return ['bwrap', '--ro-bind', '/', '/', '--dev-bind', '/dev', '/dev',
            '--bind', str(run), str(run), '--bind', str(run / 'tmp'), '/tmp',
            '--ro-bind', '/tmp/.X11-unix', '/tmp/.X11-unix',
            '--chdir', str(run / 'game'), '--', *map(str, command)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('name', help='New unique fixture name; existing evidence is never reused.')
    parser.add_argument('--timeout', type=int, default=2400)
    parser.add_argument('--wine-template', type=Path, help='Optional existing test-only Wine runtime; game registry entries are removed from the private copy.')
    args = parser.parse_args()
    if not re.fullmatch('[a-z0-9][a-z0-9_-]*', args.name):
        raise ValueError('Use a simple unique fixture name')
    run = ROOT / args.name
    run.mkdir(parents=True, exist_ok=False)
    game = run / 'game'
    game.mkdir()
    (run / 'tmp').mkdir()
    (run / 'captures').mkdir()
    if args.wine_template:
        subprocess.run(['cp', '-a', '--reflink=auto', str(args.wine_template), str(run / 'wine-prefix')], check=True)
        registry = run / 'wine-prefix/user.reg'
        raw = registry.read_text()
        raw = re.sub(r'(?ms)^\[Software\\\\VisualArts\\\\SiglusEngine.*?(?=^\[|\Z)', '', raw)
        registry.write_text(raw)
    for name in IDENTITY_FILES:
        shutil.copy2(ORIGINAL / name, game / name)
    for name in ('g00', 'dat', 'bgm', 'wav', 'gan', 'koe', 'mov'):
        (game / name).symlink_to(ORIGINAL / name, target_is_directory=True)
    before = {name: sha(ORIGINAL / name) for name in IDENTITY_FILES}
    assert before == {name: sha(game / name) for name in IDENTITY_FILES}
    display = next(':' + str(i) for i in range(121, 145) if not Path('/tmp/.X11-unix/X' + str(i)).exists())
    env = dict(os.environ, DISPLAY=display, WINEPREFIX=str(run / 'wine-prefix'),
               WINEDEBUG='-all', WINEDLLOVERRIDES='winemenubuilder.exe=d', WINEESYNC='0', WINEFSYNC='0')
    manifest = dict(version=1, evidence_mode='N', fixture_id=args.name,
                    started_utc=datetime.now(timezone.utc).isoformat(),
                    original_hashes_before=before, fixture_hashes=before,
                    script_sha256=sha(__file__), wine=str(WINE), display=display,
                    wine_version=subprocess.check_output([str(WINE), '--version'], text=True).strip(),
                    entrypoint='Original default startup, original title menu, New Game selected through UI.',
                    modified_game_files=[], imported_saves=False, imported_profile=False,
                    wine_runtime_template=str(args.wine_template) if args.wine_template else None,
                    isolation='bwrap read-only root; only this evidence fixture and private /tmp writable',
                    limitations=['Human-readable nodes identified from captured original screen text; input speed is recorded and is not a normal reading-duration reference.'])
    save(run / 'manifest.json', manifest)
    commands = run / 'commands.jsonl'
    commands.touch()
    xvfb = process = recorder = None
    videos = []
    sink_id = None
    conn = None
    started = time.monotonic()
    window = None
    def interrupted(signum, frame):
        raise SystemExit(128 + signum)
    signal.signal(signal.SIGTERM, interrupted)
    try:
        with (run / 'xvfb.log').open('w') as out:
            xvfb = subprocess.Popen(['Xvfb', display, '-screen', '0', '1360x1100x24', '-nolisten', 'tcp', '-ac'], stdout=out, stderr=subprocess.STDOUT)
        for _ in range(50):
            if Path('/tmp/.X11-unix/X' + display[1:]).exists():
                break
            assert xvfb.poll() is None
            time.sleep(.05)
        sink = 'clannad_natural_' + str(os.getpid())
        sink_id = subprocess.check_output(['pactl', 'load-module', 'module-null-sink', 'sink_name=' + sink, 'rate=44100', 'channels=2'], text=True).strip()
        env['PULSE_SINK'] = sink
        with (run / 'audio-capture.log').open('w') as out:
            recorder = subprocess.Popen(['ffmpeg', '-hide_banner', '-loglevel', 'warning', '-y', '-f', 'pulse', '-i', sink + '.monitor', '-ar', '44100', '-ac', '2', '-c:a', 'pcm_s16le', str(run / 'audio.wav')], stdout=out, stderr=subprocess.STDOUT)
        time.sleep(.25)
        with (run / 'engine.log').open('w') as out:
            process = subprocess.Popen(wrapped([WINE, game / 'SiglusEngine_Steam.exe'], run), env=env, stdout=out, stderr=subprocess.STDOUT)
        x11 = ctypes.CDLL(ctypes.util.find_library('X11'))
        xt = ctypes.CDLL(ctypes.util.find_library('Xtst'))
        x11.XOpenDisplay.argtypes = [ctypes.c_char_p]
        x11.XOpenDisplay.restype = ctypes.c_void_p
        x11.XSetInputFocus.argtypes = [ctypes.c_void_p, ctypes.c_ulong, ctypes.c_int, ctypes.c_ulong]
        x11.XFlush.argtypes = [ctypes.c_void_p]
        x11.XCloseDisplay.argtypes = [ctypes.c_void_p]
        x11.XKeysymToKeycode.argtypes = [ctypes.c_void_p, ctypes.c_ulong]
        x11.XKeysymToKeycode.restype = ctypes.c_uint
        xt.XTestFakeMotionEvent.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_ulong]
        xt.XTestFakeButtonEvent.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_int, ctypes.c_ulong]
        xt.XTestFakeKeyEvent.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_int, ctypes.c_ulong]
        conn = x11.XOpenDisplay(display.encode())
        assert conn
        print(json.dumps({'status': 'ready', 'run': str(run), 'display': display}), flush=True)
        consumed = 0
        with (run / 'actions.jsonl').open('a', buffering=1) as log:
            while time.monotonic() - started < args.timeout:
                lines = commands.read_text().splitlines()
                if consumed == len(lines):
                    time.sleep(.05)
                    continue
                action = json.loads(lines[consumed])
                consumed += 1
                record = dict(sequence=consumed, elapsed_seconds=time.monotonic() - started, action=action)
                kind = action['kind']
                if kind == 'stop':
                    log.write(json.dumps(record) + '\n')
                    break
                if kind == 'window':
                    window = int(action['id'], 16)
                    x11.XSetInputFocus(conn, window, 2, 0)
                    x11.XFlush(conn)
                elif kind == 'status':
                    record['tree'] = subprocess.check_output(['xwininfo', '-root', '-tree'], env=env, text=True)
                elif kind == 'capture':
                    filename = f'{consumed:04d}-' + action['name'] + '.png'
                    assert re.fullmatch('[a-zA-Z0-9_.-]+', filename)
                    target = run / 'captures' / filename
                    subprocess.run(['import', '-display', display, '-window', hex(window) if window else 'root', str(target)], check=True, timeout=15)
                    record.update(path=str(target.relative_to(run)), sha256=sha(target))
                elif kind == 'wait':
                    time.sleep(min(float(action['seconds']), 55))
                elif kind == 'video_click':
                    assert window is not None
                    name = action['name']
                    assert re.fullmatch('[a-zA-Z0-9_-]+', name)
                    target = run / (name + '.mp4')
                    info = subprocess.check_output(['xwininfo', '-id', hex(window)], env=env, text=True)
                    x = re.search(r'Absolute upper-left X:\s*(-?\d+)', info)[1]
                    y = re.search(r'Absolute upper-left Y:\s*(-?\d+)', info)[1]
                    width = re.search(r'Width:\s*(\d+)', info)[1]
                    height = re.search(r'Height:\s*(\d+)', info)[1]
                    command = ['ffmpeg', '-hide_banner', '-loglevel', 'warning', '-f', 'x11grab', '-framerate', '15', '-video_size', width + 'x' + height, '-i', display + '+' + x + ',' + y, '-t', str(action.get('seconds', 60)), '-an', '-c:v', 'libx264', '-preset', 'ultrafast', '-crf', '18', '-pix_fmt', 'yuv420p', str(target)]
                    with (run / (name + '.log')).open('w') as out:
                        video = subprocess.Popen(command, env=env, stdout=out, stderr=subprocess.STDOUT)
                    videos.append((video, target, command, consumed))
                    record['video_started_elapsed_seconds'] = time.monotonic() - started
                    time.sleep(.5)
                    xt.XTestFakeMotionEvent(conn, -1, int(action.get('x', 700)), int(action.get('y', 650)), 0)
                    xt.XTestFakeButtonEvent(conn, 1, 1, 0)
                    xt.XTestFakeButtonEvent(conn, 1, 0, 0)
                    x11.XFlush(conn)
                    record['trigger_elapsed_seconds'] = time.monotonic() - started
                    record['video_path'] = str(target.relative_to(run))
                elif kind in ('click', 'key'):
                    for _ in range(int(action.get('count', 1))):
                        if kind == 'click':
                            xt.XTestFakeMotionEvent(conn, -1, int(action.get('x', 640)), int(action.get('y', 470)), 0)
                            button = int(action.get('button', 1))
                            xt.XTestFakeButtonEvent(conn, button, 1, 0)
                            xt.XTestFakeButtonEvent(conn, button, 0, 0)
                        else:
                            key = x11.XKeysymToKeycode(conn, int(action['sym']))
                            xt.XTestFakeKeyEvent(conn, key, 1, 0)
                            xt.XTestFakeKeyEvent(conn, key, 0, 0)
                        x11.XFlush(conn)
                        time.sleep(float(action.get('interval', .1)))
                else:
                    raise ValueError(kind)
                record['completed_elapsed_seconds'] = time.monotonic() - started
                log.write(json.dumps(record, ensure_ascii=False) + '\n')
                save(run / 'latest.json', record)
    finally:
        video_records = []
        for video, path, command, sequence in videos:
            if video.poll() is None:
                video.send_signal(signal.SIGINT)
                video.wait(timeout=10)
            video_records.append(dict(path=str(path.relative_to(run)), action_sequence=sequence, command=command, exit_code=video.returncode, sha256=sha(path) if path.exists() else None))
        save(run / 'videos.json', video_records)
        if conn:
            x11.XCloseDisplay(conn)
        if recorder and recorder.poll() is None:
            recorder.send_signal(2)
            try:
                recorder.wait(timeout=5)
            except subprocess.TimeoutExpired:
                recorder.kill(); recorder.wait()
        if process:
            subprocess.run(wrapped([WINE.parent / 'wineserver', '-k'], run), env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=15)
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.terminate(); process.wait(timeout=5)
        if sink_id:
            subprocess.run(['pactl', 'unload-module', sink_id], check=True)
        if xvfb:
            xvfb.terminate(); xvfb.wait(timeout=5)
        after = {name: sha(ORIGINAL / name) for name in IDENTITY_FILES}
        manifest.update(original_hashes_after=after, original_inputs_unchanged=before == after,
                        finished_utc=datetime.now(timezone.utc).isoformat(), elapsed_seconds=time.monotonic() - started)
        save(run / 'manifest.json', manifest)
        assert before == after


if __name__ == '__main__':
    main()
