"""Verify settings input, reset scope, preview isolation and layouts with temporary user data."""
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
OUT = BASE / 'artifacts/settings-redesign'
OUT.mkdir(parents=True, exist_ok=True)
sys.path.insert(0, str(BASE / 'tools'))
from capture_opening import own_window

display = next(':' + str(i) for i in range(94, 120) if not Path('/tmp/.X11-unix/X' + str(i)).exists())
os.environ['DISPLAY'] = display
env = dict(os.environ, DISPLAY=display)
# Use the desktop's PulseAudio/PipeWire bridge instead of raw ALSA hardware.
audio_config = OUT / 'alsa.conf'
audio_config.write_text('</usr/share/alsa/alsa.conf>\npcm.!default { type pulse }\nctl.!default { type pulse }\n')
env['ALSA_CONFIG_PATH'] = str(audio_config)
xvfb = app = connection = None
with tempfile.TemporaryDirectory(prefix='clannad-font-check-') as data:
    env['XDG_DATA_HOME'] = data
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

        def start(label):
            global app, window, x, y, log_path, clicks, scale
            log_path = OUT / (label + '.log')
            with log_path.open('w') as log:
                app = subprocess.Popen([str(BASE / os.environ.get('CLANNAD_SETTINGS_BINARY','target/release/clannad-remake')), '--x11', '--shot', 'hill.question'], cwd=BASE, env=env, stdout=log, stderr=subprocess.STDOUT)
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
            if label != '14-keyboard-focus':
                xt.XTestFakeMotionEvent(connection, -1, x + 30, y + 20, 0)
                x11.XFlush(connection)
            time.sleep(.9)
            target = OUT / (label + '.png')
            subprocess.run(['import', '-window', window, str(target)], check=True, env=env, timeout=15)
            return Image.open(target).convert('RGB')

        def stop():
            app.terminate()
            app.wait(timeout=5)


        def open_settings():
            assert 'view=Play->Settings' in click(1030, 696)

        def tab(index):
            click(195 + 175 * [0,5,1,2,3,4].index(index), 197)

        def prefs():
            paths = list(Path(data).rglob('settings.json'))
            assert len(paths) == 1, paths
            return json.loads(paths[0].read_text())

        x11.XSetInputFocus.argtypes = [ctypes.c_void_p, ctypes.c_ulong, ctypes.c_int, ctypes.c_ulong]
        x11.XKeysymToKeycode.argtypes = [ctypes.c_void_p, ctypes.c_ulong]
        x11.XKeysymToKeycode.restype = ctypes.c_uint
        xt.XTestFakeKeyEvent.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_int, ctypes.c_ulong]
        def key(sym):
            x11.XSetInputFocus(connection, int(window, 16), 2, 0)
            code=x11.XKeysymToKeycode(connection,sym)
            xt.XTestFakeKeyEvent(connection,code,1,0)
            xt.XTestFakeKeyEvent(connection,code,0,0)
            x11.XFlush(connection)
            time.sleep(.18)

        def drag(x1,y1,x2,y2):
            global clicks
            xt.XTestFakeMotionEvent(connection,-1,x+round(x1*scale),y+round(y1*scale),0)
            xt.XTestFakeButtonEvent(connection,1,1,0)
            x11.XFlush(connection)
            time.sleep(.1)
            for i in range(1,11):
                xt.XTestFakeMotionEvent(connection,-1,x+round((x1+(x2-x1)*i/10)*scale),y+round((y1+(y2-y1)*i/10)*scale),0)
                x11.XFlush(connection)
                time.sleep(.03)
            xt.XTestFakeButtonEvent(connection,1,0,0)
            x11.XFlush(connection)
            clicks += 1
            time.sleep(.3)

        start('native')
        open_settings()
        capture('01-display')
        click(704,355)
        assert prefs()['no_transition_animation']
        click(415,404)
        assert prefs()['no_window_animation']
        drag(560,506,437,506)
        assert prefs()['window_opacity'] < .1
        capture('02-display-transparent')
        click(1050,640)
        capture('03-reset-confirm')
        assert prefs()['no_transition_animation']
        key(0xff0d) # Default focus is Cancel.
        assert prefs()['no_transition_animation']
        click(1050,640)
        click(740,444)
        assert not prefs()['no_transition_animation']
        tab(1)
        capture('04-reading')
        click(418,306)
        click(420,507)
        assert prefs()['instant_text'] and prefs()['audio']['continue_voice']
        click(1000,460)
        tab(2)
        capture('05-sound')
        drag(410,310,480,310)
        assert .6 < prefs()['audio']['volumes'][1] < .7
        audition=click(980,390)
        assert 'audio preview_music id=' in audition
        assert 'audio preview id=' in audition
        assert 'state=paused' in audition.split('audio bgm ',1)[1].splitlines()[0]
        capture('06-audition')
        stopped=click(980,440)
        assert 'audio preview=none' in stopped and 'audio preview_music=none' in stopped
        tab(3)
        capture('07-characters')
        click(850,300)
        assert not prefs()['audio']['character_enabled'][0]
        click(1060,592)
        capture('08-characters-page2')
        tab(4)
        capture('09-system')
        click(1080,320)
        click(1080,430)
        assert prefs()['reduce_cpu'] and prefs()['audio']['keep_device_alive']
        before=prefs()
        click(1030,565)
        capture('10-reset-all')
        key(0xff1b)
        assert prefs()==before
        tab(5)
        capture('11-fonts')
        click(300,348)
        capture('12-font-list')
        key(0xff54)
        key(0xff0d)
        click(710,345)
        font_path=next(Path(data).rglob('font-settings.json'))
        assert json.loads(font_path.read_text())['game_bold']
        capture('13-font-style')
        assert 'view=Settings->Play' in click(1115,111)
        # The outgoing menu keeps game controls inactive until its 320 ms fade ends.
        time.sleep(.4)
        open_settings()
        # Keyboard focus can reach the reading tab without a pointer click.
        key(0xff09)
        key(0xff09)
        key(0xff09)
        key(0xff09)
        key(0xff0d)
        capture('14-keyboard-focus')
        stop()
        start('restart')
        assert prefs()==before
        assert json.loads(font_path.read_text())['game_bold']
        open_settings()
        tab(4)
        click(1030,565)
        click(740,444)
        assert prefs()['audio']['character_enabled']==[True]*20
        assert not json.loads(font_path.read_text())['game_bold']
        tab(0)
        click(420,306)
        stop()
        start('small-window')
        assert scale==.75
        open_settings()
        for i,name in [(0,'display'),(5,'text-fonts'),(1,'reading'),(2,'sound'),(3,'characters'),(4,'system')]:
            tab(i)
            capture('small-'+name)
        print('SETTINGS_REDESIGN_OK drag=true reset_scoped=true reset_cancel=true keyboard=true fonts=true audition_isolated=true restart=true small_window=true',flush=True)
    finally:
        if app and app.poll() is None:
            app.terminate()
            app.wait(timeout=5)
        if connection:
            x11.XCloseDisplay(connection)
        if xvfb:
            xvfb.terminate()
            xvfb.wait(timeout=5)
