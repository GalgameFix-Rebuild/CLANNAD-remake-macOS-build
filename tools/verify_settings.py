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
BINARY = BASE / os.environ.get('CLANNAD_SETTINGS_BINARY', 'launch.sh')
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
                app = subprocess.Popen([str(BINARY), '--x11', '--verbose-audio', '--shot', 'hill.question'], cwd=BASE, env=env, stdout=log, stderr=subprocess.STDOUT)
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
            assert 'view=Play->Settings' in click(1074, 704)

        def tab(index):
            click(195 + 175 * [0,5,1,2,3,4].index(index), 197)
            time.sleep(.45)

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

        def record_transitions():
            progress=OUT/'page-transitions.progress'
            progress.unlink(missing_ok=True)
            with (OUT/'page-transitions-ffmpeg.log').open('w') as video_log:
                recorder=subprocess.Popen(['ffmpeg','-y','-hide_banner','-loglevel','warning','-f','x11grab','-framerate','30','-video_size','1280x720','-i',display+'+'+str(x)+','+str(y),'-t','3.0','-progress',str(progress),'-stats_period','0.05','-an','-c:v','libx264','-preset','ultrafast','-crf','22','-pix_fmt','yuv420p',str(OUT/'page-transitions.mp4')],stdout=video_log,stderr=subprocess.STDOUT)
                deadline=time.monotonic()+10
                while not (progress.exists() and re.search(r'frame=[1-9]',progress.read_text())):
                    assert recorder.poll() is None and time.monotonic()<deadline
                    time.sleep(.02)
                for index in [1,2,3,0]:
                    click(195+175*[0,5,1,2,3,4].index(index),197)
                recorder.wait(timeout=15)
                assert recorder.returncode==0
            time.sleep(.5)

        start('native')
        assert 'view=Play->Pause' in click(1158,704)
        time.sleep(.45)
        assert 'view=Pause->Settings' in click(160,495)
        capture('01-display')
        record_transitions()
        click(704,316)
        assert prefs()['no_transition_animation']
        drag(560,496,437,496)
        assert prefs()['window_opacity'] < .1
        capture('02-display-transparent')
        click(430,643)
        capture('03-reset-confirm')
        key(0xff0d)  # Default focus is Cancel.
        assert prefs()['no_transition_animation']
        click(430,643)
        key(0xff53)
        key(0xff0d)
        assert not prefs()['no_transition_animation']
        click(418,556)
        assert prefs()['reduce_cpu']
        tab(1)
        capture('04-reading')
        click(418,306)
        click(420,507)
        assert prefs()['instant_text'] and prefs()['audio']['continue_voice']
        click(1000,460)
        tab(2)
        capture('05-sound')
        drag(570,256,463,256)
        drag(410,310,496,310)
        master, music = prefs()['audio']['volumes'][:2]
        assert abs(master - .5) < .01 and .6 < music < .7
        audition=click(980,390)
        assert 'audio preview_music id=' in audition
        assert 'audio preview id=' in audition
        assert 'state=playing' in audition.split('audio bgm ',1)[1].splitlines()[0]
        capture('06-audition')
        during_preview = click(197,142)
        scene_track = during_preview.split('audio bgm ',1)[1].splitlines()[0]
        assert 'state=playing' in scene_track and 'volume=0.000' in scene_track
        stopped=click(980,390)
        assert 'audio preview=none' in stopped and 'audio preview_music=none' in stopped
        time.sleep(.3)
        restored_track = click(197,142).split('audio bgm ',1)[1].splitlines()[0]
        assert 'state=playing' in restored_track
        assert abs(float(restored_track.split('volume=')[1]) - master * music) < .001
        click(921,485)
        assert prefs()['audio']['mute_unfocused']
        click(1058,485)
        assert not prefs()['audio']['mute_unfocused']
        tab(3)
        capture('07-characters')
        click(680,502)
        assert not prefs()['audio']['character_enabled'][0]
        click(712,297)  # Select Kyou, independently from Nagisa.
        time.sleep(.4)
        drag(750,550,930,550)
        assert prefs()['audio']['character_volumes'][1] > 1.
        assert not prefs()['audio']['character_enabled'][0]
        capture('08-character-selected')
        key(0xff56)  # PageDown scrolls the name list, never changes pages.
        capture('08-characters-scrolled')
        click(1040,409)  # Final row: Ushio has a deliberate empty-avatar state.
        time.sleep(.4)
        capture('08-character-placeholder')
        tab(4)
        capture('09-system')
        assert prefs()['reduce_cpu']
        before=prefs()
        click(580,643)
        capture('10-reset-all')
        key(0xff1b)
        assert prefs()==before
        tab(5)
        capture('11-fonts')
        click(300,372)
        capture('12-font-list')
        key(0xff54)
        key(0xff0d)
        click(710,371)
        font_path=next(Path(data).rglob('font-settings.json'))
        assert json.loads(font_path.read_text())['game_bold']
        capture('13-font-style')
        assert 'view=Settings->Play' in click(1050,643)
        time.sleep(.4)
        open_settings()
        time.sleep(.6)
        for _ in range(5): key(0xff09)
        key(0xff0d)
        capture('14-keyboard-focus')
        stop()
        start('restart')
        assert prefs()==before
        assert json.loads(font_path.read_text())['game_bold']
        open_settings()
        tab(4)
        click(580,643)
        key(0xff53)
        key(0xff0d)
        assert prefs()['audio']['character_enabled']==[True]*20
        assert not json.loads(font_path.read_text())['game_bold']
        # Resize the actual game window; there is no preset size setting anymore.
        x11.XResizeWindow.argtypes=[ctypes.c_void_p,ctypes.c_ulong,ctypes.c_uint,ctypes.c_uint]
        x11.XResizeWindow(connection,int(window,16),960,540)
        x11.XFlush(connection)
        time.sleep(.5)
        scale=.75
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
