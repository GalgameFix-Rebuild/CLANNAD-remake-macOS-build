"""Capture only this tool's own X11 preview windows for local visual review."""
from pathlib import Path
import json
import os
import re
import subprocess
import tempfile
import time

BASE = Path(__file__).resolve().parents[1]
OUTPUT = BASE/'artifacts/opening-v4/screenshots'
SHOTS = ['snow', 'road', 'gate', 'sky', 'nagisa-a', 'nagisa-b', 'nagisa-c', 'nagisa-d', 'nagisa-e', 'uphill', 'gallery']


def own_window(pid):
    tree = subprocess.run(['xwininfo', '-root', '-tree'], capture_output=True, text=True, check=True).stdout
    for line in tree.splitlines():
        if '("clannad-remake" "clannad-remake")' not in line:
            continue
        window = re.search(r'0x[0-9a-fA-F]+', line)[0]
        prop = subprocess.run(['xprop', '-id', window, '_NET_WM_PID'], capture_output=True, text=True).stdout
        found = re.search(r'=\s*(\d+)', prop)
        if found and int(found[1]) == pid:
            return window
    return None


def main():
    OUTPUT.mkdir(parents=True, exist_ok=True)
    records = []
    with tempfile.TemporaryDirectory(prefix='clannad-shot-review-') as saves:
        env = dict(os.environ, XDG_DATA_HOME=saves)
        for shot in SHOTS:
            arguments = ['--gallery'] if shot == 'gallery' else ['--shot', shot]
            with (OUTPUT/f'{shot}.log').open('w') as log:
                app = subprocess.Popen([str(BASE/'target/debug/clannad-remake'), '--x11', *arguments],
                                       cwd=BASE, env=env, stdout=log, stderr=subprocess.STDOUT)
                try:
                    deadline = time.monotonic()+20
                    window = None
                    while window is None and time.monotonic() < deadline:
                        if app.poll() is not None:
                            raise RuntimeError(f'{shot}: preview exited early')
                        window = own_window(app.pid)
                        if window is None:
                            time.sleep(0.1)
                    if window is None:
                        raise RuntimeError(f'{shot}: own preview window not found')
                    time.sleep(1.0)  # Finish the 480ms scene fade and credit entrance.
                    target = OUTPUT/f'{shot}.png'
                    subprocess.run(['import', '-window', window, str(target)], check=True, timeout=15)
                    records.append(dict(shot=shot, screenshot=str(target.relative_to(BASE))))
                    print('Captured', shot, flush=True)
                finally:
                    if app.poll() is None:
                        app.terminate()
                        try:
                            app.wait(timeout=3)
                        except subprocess.TimeoutExpired:
                            app.kill()
                            app.wait()
    (OUTPUT/'index.json').write_text(json.dumps(records, ensure_ascii=False, indent=2)+'\n')


if __name__ == '__main__':
    main()
