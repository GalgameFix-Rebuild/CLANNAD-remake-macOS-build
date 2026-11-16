"""Exercise font selection in an isolated native window and user-data directory."""
import ctypes
import ctypes.util
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time
from PIL import Image

BASE = Path(__file__).resolve().parents[1]
OUT = BASE / 'artifacts/bilingual-preview'
OUT.mkdir(parents=True, exist_ok=True)
BINARY = Path(os.environ.get('CLANNAD_TEXT_BINARY', BASE / 'target/release/clannad-remake'))
sys.path.insert(0, str(BASE / 'tools'))
from capture_opening import own_window

display = next(':' + str(i) for i in range(94, 120) if not Path('/tmp/.X11-unix/X' + str(i)).exists())
os.environ['DISPLAY'] = display
env = dict(os.environ, DISPLAY=display)
xvfb = app = connection = None
with tempfile.TemporaryDirectory(prefix='clannad-font-check-') as data:
    env['XDG_DATA_HOME'] = data
    initial_font = os.environ.get('CLANNAD_TEXT_FONT')
    if initial_font:
        user_fonts = Path.home() / '.local/share/fonts'
        if user_fonts.is_dir():
            (Path(data) / 'fonts').symlink_to(user_fonts, target_is_directory=True)
        font_path = Path(data) / 'clannad-remake/saves/font-settings.json'
        font_path.parent.mkdir(parents=True)
        font_path.write_text(json.dumps({'game': initial_font}))
    try:
        xvfb_log = (OUT / 'xvfb.log').open('w')
        xvfb = subprocess.Popen(['Xvfb', display, '-screen', '0', '1360x800x24', '-nolisten', 'tcp', '-ac'], stdout=xvfb_log, stderr=subprocess.STDOUT)
        deadline = time.monotonic() + 5
        while not Path('/tmp/.X11-unix/X' + display[1:]).exists():
            assert xvfb.poll() is None and time.monotonic() < deadline
            time.sleep(.05)
        x11 = ctypes.CDLL(ctypes.util.find_library('X11'))
        xt = ctypes.CDLL(ctypes.util.find_library('Xtst'))
        x11.XOpenDisplay.argtypes = [ctypes.c_char_p]
        x11.XOpenDisplay.restype = ctypes.c_void_p
        x11.XCloseDisplay.argtypes = [ctypes.c_void_p]
        x11.XFlush.argtypes = [ctypes.c_void_p]
        xt.XTestFakeMotionEvent.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_ulong]
        xt.XTestFakeButtonEvent.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_int, ctypes.c_ulong]
        connection = x11.XOpenDisplay(display.encode())
        assert connection

        def start(label, node="hill.question"):
            global app, window, x, y, log_path, clicks, scale
            log_path = OUT / (label + '.log')
            with log_path.open('w') as log:
                app = subprocess.Popen([str(BINARY), '--x11', '--shot', node], cwd=BASE, env=env, stdout=log, stderr=subprocess.STDOUT)
            deadline = time.monotonic() + 45
            while time.monotonic() < deadline:
                assert app.poll() is None, log_path.read_text()
                window = own_window(app.pid) if 'Renderer:' in log_path.read_text() else None
                if window:
                    info = subprocess.check_output(['xwininfo', '-id', window], text=True, env=env)
                    if 'IsViewable' in info:
                        break
                time.sleep(.1)
            else:
                raise RuntimeError('Native window did not open')
            x = int(re.search(r'Absolute upper-left X:\s*(-?\d+)', info)[1])
            y = int(re.search(r'Absolute upper-left Y:\s*(-?\d+)', info)[1])
            scale = int(re.search(r'Width:\s*(\d+)', info)[1]) / 1280
            clicks = 0
            time.sleep(.8)

        def click(px, py):
            global clicks
            clicks += 1
            xt.XTestFakeMotionEvent(connection, -1, x + round(px * scale), y + round(py * scale), 0)
            xt.XTestFakeButtonEvent(connection, 1, 1, 0)
            xt.XTestFakeButtonEvent(connection, 1, 0, 0)
            x11.XFlush(connection)
            marker = f'[CLICK #{clicks}]'
            deadline = time.monotonic() + 5
            while time.monotonic() < deadline:
                text = log_path.read_text()
                if marker in text and '\n\n' in text.split(marker, 1)[1]:
                    time.sleep(.2)
                    return text.split(marker, 1)[1].split('\n\n', 1)[0]
                assert app.poll() is None
                time.sleep(.02)
            raise RuntimeError('Missing click record: ' + marker)

        def capture(label):
            xt.XTestFakeMotionEvent(connection, -1, x + 30, y + 20, 0)
            x11.XFlush(connection)
            time.sleep(.75)
            target = OUT / (label + '.png')
            subprocess.run(['import', '-window', window, str(target)], check=True, env=env, timeout=15)
            return Image.open(target).convert('RGB')

        def stop():
            app.terminate()
            app.wait(timeout=5)


        def open_settings():
            assert 'view=Play->Settings' in click(1030, 696)

        def prefs():
            paths = list(Path(data).rglob('settings.json'))
            assert len(paths) == 1, paths
            return json.loads(paths[0].read_text())


        def open_fonts():
            assert 'view=Play->Settings' in click(1030, 696)
            click(370, 197)

        def fonts_saved():
            return json.loads(next(Path(data).rglob('font-settings.json')).read_text())

        def close_settings():
            assert 'view=Settings->Play' in click(1115, 111)

        start('native')
        for index, mode in enumerate(['chinese', 'japanese', 'bilingual_chinese', 'bilingual_japanese']):
            open_fonts()
            click(368 + index * 220, 252)
            assert prefs()['text_mode'] == mode
            capture('settings-' + mode)
            if initial_font and index == 0:
                assert fonts_saved()['game'] == initial_font
                click(360, 348)
                capture('long-font-dropdown')
                click(360, 348)
            close_settings()
            capture('play-' + mode)
        open_fonts()
        # Configure Chinese independently.
        click(405, 297)
        click(710, 345)  # Bold
        click(870, 345)  # Outline
        click(1035, 345) # Shadow
        click(280, 403)
        capture('color-editor')
        click(490, 520)  # Warm cream text
        click(870, 254)
        chinese = fonts_saved()
        assert chinese['game_color'] == [255,231,168] and chinese['game_shadow'] and chinese['game_outline']
        # Configure Japanese; existing Chinese values must remain intact.
        click(697, 297)
        click(360, 348)
        capture('japanese-font-dropdown')
        click(300, 431)
        click(870, 345)
        click(1035, 345)
        click(280, 403)
        click(580, 520)  # Sky-blue Japanese text
        click(870, 254)
        click(630, 403)  # Outline colour
        click(850, 520)
        click(870, 254)
        click(980, 403)  # Shadow colour
        click(850, 520)
        click(620, 350)  # RGB slider changes R while keeping G/B independent.
        assert 120 <= fonts_saved()['japanese_shadow_color'][0] <= 145
        click(850, 520)
        click(870, 254)
        saved = fonts_saved()
        assert saved['game_color'] == chinese['game_color']
        assert saved['japanese_color'] == [151,215,255]
        assert saved['japanese_outline_color'] == [16,22,32]
        assert saved['japanese_shadow_color'] == [16,22,32]
        assert saved['japanese'] == 'Noto Serif CJK SC'
        assert not saved['japanese_bold'] and saved['game_bold']
        capture('independent-language-styles')
        click(808, 252)
        close_settings()
        capture('styled-chinese-primary')
        open_fonts()
        click(1028, 252)
        close_settings()
        capture('styled-japanese-primary')
        stop()
        start('restart')
        assert prefs()['text_mode'] == 'bilingual_japanese'
        assert fonts_saved() == saved
        capture('restored-japanese-primary')
        stop()
        start('choices', 'chapter1.02390')
        click(640, 600)
        time.sleep(.4)
        capture('bilingual-choices')
        result = click(640, 360)
        assert 'Choice(0)' in result, result
        time.sleep(.4)
        capture('after-bilingual-choice')
        result = click(465, 696)
        assert 'view=Play->History' in result, result
        capture('bilingual-history')
        click(1115, 111)
        open_fonts()
        click(1040, 640)  # Page reset is scoped to text and font settings.
        capture('reset-text-page-confirmation')
        click(755, 444)
        assert prefs()['text_mode'] == 'chinese'
        assert fonts_saved()['game_color'] is None and not fonts_saved()['japanese_shadow']
        capture('reset-text-page')
        print('BILINGUAL_NATIVE_OK modes=4 primary_below_and_larger=true independent_rgb=true shadows=true fonts=true choices=true history=true restart=true scoped_reset=true',flush=True)
    finally:
        if app and app.poll() is None:
            app.terminate()
            app.wait(timeout=5)
        if connection:
            x11.XCloseDisplay(connection)
        if xvfb:
            xvfb.terminate()
            xvfb.wait(timeout=5)
