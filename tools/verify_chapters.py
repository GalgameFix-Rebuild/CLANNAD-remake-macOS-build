"""Exercise the actual chapter hub in an isolated native X11 window and saves."""
import ctypes
from datetime import datetime
import codecs
import ctypes.util
import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import time
from chapter_dates import label as date_label
from capture_opening import own_window

BASE=Path(__file__).resolve().parents[1]
OUT=BASE/'artifacts/april16-18/native'
def read_runtime(path):
    # A live logger can end the current read between UTF-8 code units.
    # Buffer only that incomplete suffix; malformed completed text still fails.
    return codecs.getincrementaldecoder('utf-8')().decode(path.read_bytes(), final=False)

def stop_game(app):
    if app and app.poll() is None:
        app.terminate()
        try:
            app.wait(timeout=5)
        except subprocess.TimeoutExpired:
            app.kill()
            app.wait()

def after_story_positions(entries):
    """Map a checkpoint's original group index to its chapter and card position."""
    chapters = {}
    dates = []
    for index, entry in enumerate(entries):
        if entry.get('calendar'):
            dates.append(index)
            continue
        cards = chapters.setdefault(entry['detail'], [])
        cards.extend(dates)
        dates.clear()
        cards.append(index)
    if dates:
        chapters[next(reversed(chapters))].extend(dates)
    return {index: (chapter, card)
            for chapter, cards in enumerate(chapters.values())
            for card, index in enumerate(cards)}

def main():
    global OUT
    entries=json.loads((BASE/'assets/story/checkpoints.json').read_text())
    groups=sorted({e['group'] for e in entries})
    dates={g:datetime(2003,4 if (g+14 if g<=4 else g+12)<=30 else 5,(g+14 if g<=4 else g+12) if (g+14 if g<=4 else g+12)<=30 else (g+12)-30).date()
           for g in groups if g<=4 or 7<=g<=36}
    months=sorted({d.month for d in dates.values()})
    calendar_month=dates[0].month
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--groups',type=int,nargs='*',choices=groups,default=groups,
                        help='Check the selected groups. Pass no values to check only supplied saves.')
    parser.add_argument('--out',type=Path,default=OUT,help='New evidence directory for a focused check.')
    parser.add_argument('--max-per-group',type=int,help='Check only the first N entries in each selected group.')
    parser.add_argument('--start-at',type=int,default=0,help='Start at this zero-based entry within each group, retaining page positions.')
    parser.add_argument('--nodes',nargs='+',help='Check only these message IDs, retaining their actual hub page positions.')
    parser.add_argument('--saved-scene',type=Path,action='append',default=[],help='Also load and capture a snapshot reached through a tested choice path.')
    parser.add_argument('--resume-save',nargs=2,metavar=('SAVE','NODE'),action='append',default=[],
                        help='Load an old boundary save, wait for NODE, and roll back to the saved line.')
    parser.add_argument('--resume-ending-save',nargs=2,metavar=('SAVE','NODE'),action='append',default=[],
                        help='Load a Finished or timed outro save and wait for End/Finished on NODE without advancing messages.')
    parser.add_argument('--skip-smoke',action='store_true',help='Omit the separate opening smoke test for an incremental review.')
    parser.add_argument('--require-message-rollback',action='store_true',help='Require resumed-save rollback to restore its actual last-message stage.')
    parser.add_argument('--release',action='store_true',help='Check the release executable explicitly.')
    parser.add_argument('--executable',type=Path,help='Check a pinned development executable during concurrent local builds.')
    parser.add_argument('--capture-delay',type=float,default=.35,help='Seconds to let the native frame settle before capture.')
    parser.add_argument('--saved-scene-delay',type=float,help='Seconds to settle a supplied timed snapshot; default remains 1.5 seconds.')
    parser.add_argument('--resume-timeout',type=float,default=12,help='Seconds to wait through an authored transition before the requested message.')
    parser.add_argument('--text-mode',choices=['chinese','japanese','bilingual_chinese','bilingual_japanese'],help='Seed only the isolated check window with this story text mode.')
    parser.add_argument('--story-progress',type=Path,help='Seed an isolated normal-play profile for title entry checks.')
    parser.add_argument('--start-after-story',action='store_true',help='Start After Story from the title before inspection.')
    args=parser.parse_args()
    if args.executable and args.release:parser.error('--executable and --release cannot be combined')
    if args.executable and not args.executable.is_file():parser.error('Missing pinned executable')
    if args.max_per_group is not None and args.max_per_group<1:parser.error('--max-per-group must be positive')
    if args.start_at<0:parser.error('--start-at must not be negative')
    if not 0<=args.capture_delay<=10:parser.error('--capture-delay must be between 0 and 10')
    if args.saved_scene_delay is not None and not 0<=args.saved_scene_delay<=10:parser.error('--saved-scene-delay must be between 0 and 10')
    if not 1<=args.resume_timeout<=300:parser.error('--resume-timeout must be between 1 and 300')
    OUT=args.out.resolve()
    OUT.mkdir(parents=True,exist_ok=True)
    launch=[str(args.executable.resolve())] if args.executable else [str(BASE/'launch.sh')]
    if args.release:launch.append('--release')
    launch.extend(['--x11', '--verbose-audio'])
    # Hold a process lock before Xvfb starts, so parallel focused runs
    # cannot select and later terminate each other's display server.
    import fcntl
    display_lock=None
    for number in range(94,120):
        candidate=open(f'/tmp/clannad-chapter-display-{number}.lock','a+')
        try:fcntl.flock(candidate,fcntl.LOCK_EX|fcntl.LOCK_NB)
        except BlockingIOError:candidate.close();continue
        if Path(f'/tmp/.X11-unix/X{number}').exists():candidate.close();continue
        display_lock=candidate;display=':'+str(number);break
    assert display_lock is not None,'No isolated X11 display available'

    env=dict(os.environ,DISPLAY=display)
    os.environ['DISPLAY']=display
    xvfb=app=None;connection=None;sink_module=None
    with tempfile.TemporaryDirectory(prefix='clannad-chapter-check-') as saves:
        env['XDG_DATA_HOME']=saves
        if args.text_mode:
            target=Path(saves)/'clannad-remake/saves/settings.json';target.parent.mkdir(parents=True,exist_ok=True)
            target.write_text(json.dumps({'text_mode':args.text_mode})+'\n')
        fonts=Path.home()/'.local/share/fonts'
        if fonts.exists():(Path(saves)/'fonts').symlink_to(fonts,target_is_directory=True)
        preferences=Path.home()/'.local/share/clannad-remake/saves/font-settings.json'
        if preferences.exists():
            target=Path(saves)/'clannad-remake/saves/font-settings.json';target.parent.mkdir(parents=True,exist_ok=True)
            shutil.copyfile(preferences,target)
        if args.story_progress:
            profile=json.loads(args.story_progress.read_text())
            target=Path(saves)/'clannad-remake/saves'/json.loads((BASE/'assets/story/opening.json').read_text())['id']/'story-progress.json'
            target.parent.mkdir(parents=True,exist_ok=True)
            target.write_text(json.dumps(profile,ensure_ascii=False)+'\n')
        continue_index=1
        continue_y=374
        try:
            sink='clannad_chapters_'+str(os.getpid())
            sink_module=subprocess.check_output(['pactl','load-module','module-null-sink','sink_name='+sink,'rate=44100','channels=2'],text=True).strip()
            env['PULSE_SINK']=sink
            alsa=OUT/'alsa.conf';alsa.write_text('</usr/share/alsa/alsa.conf>\npcm.!default { type pulse }\nctl.!default { type pulse }\n')
            env['ALSA_CONFIG_PATH']=str(alsa)
            with (OUT/'xvfb.log').open('w') as log:
                xvfb=subprocess.Popen(['Xvfb',display,'-screen','0','1360x800x24','-nolisten','tcp','-ac'],stdout=log,stderr=subprocess.STDOUT)
            deadline=time.monotonic()+5
            while not Path('/tmp/.X11-unix/X'+display[1:]).exists():
                assert xvfb.poll() is None and time.monotonic()<deadline;time.sleep(.05)
            path=OUT/'runtime.log'
            with path.open('w') as log:
                app=subprocess.Popen(launch,cwd=BASE,env=env,stdout=log,stderr=subprocess.STDOUT)
            deadline=time.monotonic()+45
            while time.monotonic()<deadline:
                if app.poll() is not None:raise RuntimeError(read_runtime(path))
                window=own_window(app.pid) if 'Renderer:' in read_runtime(path) else None
                if window:
                    info=subprocess.check_output(['xwininfo','-id',window],text=True,env=env)
                    if 'IsViewable' in info:break
                time.sleep(.1)
            else:raise RuntimeError('No own native window')
            x=int(re.search(r'Absolute upper-left X:\s*(-?\d+)',info)[1]);y=int(re.search(r'Absolute upper-left Y:\s*(-?\d+)',info)[1])
            x11=ctypes.CDLL(ctypes.util.find_library('X11'));xt=ctypes.CDLL(ctypes.util.find_library('Xtst'))
            x11.XOpenDisplay.argtypes=[ctypes.c_char_p];x11.XOpenDisplay.restype=ctypes.c_void_p
            x11.XSetInputFocus.argtypes=[ctypes.c_void_p,ctypes.c_ulong,ctypes.c_int,ctypes.c_ulong]
            x11.XFlush.argtypes=[ctypes.c_void_p];x11.XCloseDisplay.argtypes=[ctypes.c_void_p]
            x11.XKeysymToKeycode.argtypes=[ctypes.c_void_p,ctypes.c_ulong];x11.XKeysymToKeycode.restype=ctypes.c_uint
            xt.XTestFakeMotionEvent.argtypes=[ctypes.c_void_p,ctypes.c_int,ctypes.c_int,ctypes.c_int,ctypes.c_ulong]
            xt.XTestFakeButtonEvent.argtypes=[ctypes.c_void_p,ctypes.c_uint,ctypes.c_int,ctypes.c_ulong]
            xt.XTestFakeKeyEvent.argtypes=[ctypes.c_void_p,ctypes.c_uint,ctypes.c_int,ctypes.c_ulong]
            connection=x11.XOpenDisplay(display.encode());assert connection
            x11.XSetInputFocus(connection,int(window,16),2,0);x11.XFlush(connection)
            seq=0
            def key(sym):
                code=x11.XKeysymToKeycode(connection,sym)
                xt.XTestFakeKeyEvent(connection,code,1,0);xt.XTestFakeKeyEvent(connection,code,0,0)
                x11.XFlush(connection);time.sleep(.12)
            # Button 8 is an unbound side-button probe; middle press toggles dialogue.
            def click(px=640,py=280,button=1):
                nonlocal seq
                seq+=1
                xt.XTestFakeMotionEvent(connection,-1,x+px,y+py,0)
                x11.XFlush(connection);time.sleep(.07)
                xt.XTestFakeButtonEvent(connection,button,1,0);xt.XTestFakeButtonEvent(connection,button,0,0)
                x11.XFlush(connection)
                marker=f'[CLICK #{seq}]';deadline=time.monotonic()+5
                while time.monotonic()<deadline:
                    data=read_runtime(path)
                    if marker in data and '\n\n' in data.split(marker,1)[1]:
                        time.sleep(.08)
                        return data.split(marker,1)[1].split('\n\n',1)[0]
                    assert app.poll() is None;time.sleep(.02)
                raise RuntimeError('Missing flushed click record')
            def capture(name):
                target=OUT/(name+'.png')
                target.parent.mkdir(parents=True,exist_ok=True)
                # Input diagnostics precede presentation; allow the native frame
                # to finish uploading a newly restored scene before capturing it.
                time.sleep(args.capture_delay)
                from x11_capture import capture_window
                capture_window(display,int(window,16),target)
            def wait_for_node(node,timeout=8):
                deadline=time.monotonic()+timeout
                while True:
                    result=click(button=8)
                    if f'->"{node}"' in result:return result
                    assert time.monotonic()<deadline,result
                    time.sleep(.05)
            def wait_for_choice(count):
                deadline=time.monotonic()+8
                while True:
                    result=click(button=8)
                    if f'choice_count={count}' in result:return result
                    assert time.monotonic()<deadline,result
                    time.sleep(.05)
            evidence=[]
            def return_to_hub():
                key(0xff1b)
                returned=click(button=8)
                assert 'view=Pause->Pause' in returned,returned
                # The drawer resets to Continue. Up wraps to Return to Title
                # even while the drawer is moving into the window.
                key(0xff52);key(0xff0d)
                deadline=time.monotonic()+15;returned=click(button=8)
                assert 'view=TitleConfirm->TitleConfirm' in returned,returned
                while 'view=TitleConfirm->TitleConfirm' in returned:
                    assert time.monotonic()<deadline,returned
                    key(0xff53);key(0xff0d);time.sleep(.2);returned=click(button=8)
                assert 'view=Title->Title' in returned,returned
                deadline=time.monotonic()+15
                while True:
                    returned=click(960,continue_y)
                    if f'action=TitleSelect({continue_index})' in returned:break
                    assert 'view=Title->Title' in returned and time.monotonic()<deadline,returned
                    time.sleep(.15)
                deadline=time.monotonic()+15
                while True:
                    returned=click(button=8)
                    if 'view=Continue->Continue' in returned:break
                    assert time.monotonic()<deadline,returned
                    time.sleep(.1)
            click()
            if args.start_after_story:
                capture('title-after-story')
                selected=click(960,432)
                assert 'action=TitleSelect(2)' in selected,selected
                deadline=time.monotonic()+40
                notice=title=False
                while True:
                    result=click(button=8)
                    if not notice and 'source=_system_dialog.ss:83' in result:
                        capture('normal-after-story-inherit-notice');notice=True
                    if not title and 'fantasy=Some(FantasyTitle { number: 11' in result and 'text_started_ms: Some' in result:
                        time.sleep(.7);capture('normal-after-story-fantasy-title');title=True
                    if 'dialogue_message="fantasy.01007910"' in result and 'gate=Message' in result:break
                    assert time.monotonic()<deadline,result
                    time.sleep(.1)
                assert notice and title,(notice,title)
                assert 'review_mode=false' in result,result
                capture('normal-after-story-entry')
                evidence.append(dict(entry=dict(node_id='fantasy.01007910',normal_after_story=True),diagnostics=result,reading='normal-after-story-entry.png'))
                return_to_hub()
            else:
                click(960,continue_y);time.sleep(1.2)
                assert 'view=Continue->Continue' in click(button=8)
            capture('continue-first-chapter')
            def saved_files(name):
                return {p.relative_to(saves):p.read_bytes() for p in Path(saves).rglob(name)}
            progress_before=saved_files('story-progress.json')
            continue_before=saved_files('slot-0.json')
            choices_verified=False
            quick_choice_owner=None
            in_after_story=False
            chapter_offset=0
            for group in args.groups:
                group_entries=[e for e in entries if e['group']==group]
                positions=after_story_positions(group_entries) if group==37 else {}
                group_entries=list(enumerate(group_entries))[args.start_at:]
                if args.nodes:group_entries=[(i,e) for i,e in group_entries if e['node_id'] in args.nodes]
                if args.max_per_group is not None:group_entries=group_entries[:args.max_per_group]
                if in_after_story:
                    result=click(202,614)
                    assert 'action=ReviewGroup(0)' in result,result
                    calendar_month=dates[0].month
                    in_after_story=False
                if group in dates:
                    date=dates[group]
                    while calendar_month!=date.month:
                        forward=calendar_month<date.month
                        result=click(291 if forward else 251,230)
                        assert 'action=ReviewGroup(' in result,result
                        calendar_month=months[months.index(calendar_month)+(1 if forward else -1)]
                    cell=date.replace(day=1).weekday()+date.day-1
                    result=click(105+(cell%7)*32,314+(cell//7)*33)
                else:
                    result=click(245,537) if group==37 else click(202,579 if group==5 else 620)
                assert f'action=ReviewGroup({group})' in result,result
                in_after_story=group==37
                time.sleep(.35)
                page=0
                selected_chapter=None
                previous_location=None
                for ordinal,(index,entry) in enumerate(group_entries):
                    if in_after_story:
                        chapter,index=positions[index]
                        if chapter!=selected_chapter:
                            while chapter_offset!=chapter//7:
                                direction=1 if chapter_offset<chapter//7 else -1
                                result=click(290 if direction==1 else 114,555)
                                assert f'action=ReviewChapterPage({direction})' in result,result
                                chapter_offset+=direction
                            result=click(200,312+(chapter%7)*34)
                            assert f'action=ReviewChapter(Some({chapter}))' in result,result
                            page=0
                            selected_chapter=chapter
                    while page<index//6:
                        result=click(1142,636)
                        assert 'action=ReviewPage(1)' in result,result
                        page+=1
                        time.sleep(.15)
                    location=(selected_chapter,page)
                    if ordinal and location!=previous_location:
                        time.sleep(.2)
                        prefix=f'continue-group-{group}'
                        if in_after_story:prefix+=f'-chapter-{selected_chapter+1}'
                        capture(f'{prefix}-page-{page+1}')
                    previous_location=location
                    if ordinal==0:capture(f'continue-group-{group}')
                    pos=index%6
                    result=click(559+429*(pos%2),288+124*(pos//2))
                    if entry.get('calendar'):
                        assert f'calendar id={entry["calendar"]}' in result,result
                        deadline=time.monotonic()+20
                        while 'date_visible=true' not in result:
                            assert time.monotonic()<deadline, result
                            time.sleep(.15)
                            result=click(button=8)
                        key(0xffc2)
                        time.sleep(.8);key(0xffc6)
                        restored=click(button=8)
                        assert f'calendar id={entry["calendar"]}' in restored and 'date_visible=true' in restored,restored
                        time.sleep(1.0)
                    else:
                        assert f'->"{entry["node_id"]}"' in result,(entry,result)
                        time.sleep(.35)
                    result=click(button=8)
                    assert 'review_mode=true' in result
                    day=14+group if group<=4 else 12+group if 7<=group<=36 else None
                    if day is not None and not entry.get('calendar'):
                        assert f'chapter={date_label(day)} ' in result,(entry,result)
                    assert 'dynamic:chapter_asset' not in result
                    if entry.get('resource'):
                        # Sprites and full-scene CGs use different diagnostic layouts.
                        # Match the resource and asset on one actual render-binding line.
                        bindings=[line.strip() for line in result.splitlines()
                                  if line.strip().startswith(('render base ','portrait layer=','performance portrait '))]
                        assert any(f'resource={entry["resource"]} ' in line and ' asset=' in line
                                   for line in bindings),result
                    badge_expected={
                        'prologue.1000160':False,'hill.girl':False,
                        'chapter1.00700':True,'chapter1.00990':False,
                        'chapter1.01080':True,'chapter1.02210':False,
                        'chapter2.03030':True,
                    }.get(entry['node_id'])
                    if badge_expected is not None and not entry.get('calendar'):
                        assert f'date_badge_visible={str(badge_expected).lower()}' in result,result
                    ambience=next(line for line in result.splitlines() if 'audio ambience ' in line)
                    assert 'state=playing' not in ambience,ambience
                    shot=f'group-{group}/'+('calendar-'+entry['calendar'] if entry.get('calendar') else entry['node_id'])
                    capture(shot)
                    record=dict(entry=entry,diagnostics=result,reading=shot+'.png')
                    evidence.append(record)
                    if entry['node_id']=='chapter17.fuko.04059080':
                        key(0x0068)
                        record['animation_frames']=[]
                        for frame in range(12):
                            name=f'group-{group}/sunohara-facial-{frame:02d}'
                            capture(name)
                            record['animation_frames'].append(name+'.png')
                        key(0x0068)
                    if entry.get('resource'):
                        key(0x0068) # H reveals the full sprite for art review.
                        time.sleep(.25)
                        capture(shot+'-art')
                        record['hidden_dialogue']=shot+'-art.png'
                        key(0x0068)
                    # Check the lower option first, then restore and pick the upper one.
                    choice_targets={
                        'after-story.19012370':('after-story.19012620','after-story.19012420'),
                        'after-story.19015810':('after-story.19016110','after-story.19015860'),
                        'after-story.19016140':('after-story.19016590','after-story.19016190'),
                        'after-story.19019730':('after-story.19020210','after-story.19019780'),
                        'after-story.19021420':('after-story.19022300','after-story.19021470'),
                        'after-story.19023950':('after-story.19024130','after-story.19024000'),
                        'after-story.19028880':('after-story.19028970','after-story.19028930'),
                        'after-story.19038580':('after-story.19038790','after-story.19038630'),
                        'sanae.13004310':('sanae.13006050','sanae.13004360'),
                        'yoshino.14005820':('yoshino.14005880','yoshino.14005980'),
                        'yoshino.14006120':('yoshino.14006240','yoshino.14006170'),
                        'yoshino.14009210':('yoshino.14009330','yoshino.14009260'),
                        'yoshino.14010560':('yoshino.14010620','yoshino.14010940'),
                        'after-story.19040820':('after-story.19041600','after-story.19040870'),
                        'after-story.19043950':('after-story.19044390','after-story.19044000'),
                        'after-story.19047630':('after-story.19047690','after-story.19047740'),
                        'after-story.19047900':('after-story.19048840','after-story.19047950'),
                        'after-story.19048110':('after-story.19048690','after-story.19048160'),
                        'after-story.19052190':('after-story.19052990','after-story.19052240'),
                        'chapter1.02520':('chapter1.02610','chapter1.02900'),
                        'chapter14.nagisa.18063710':('chapter14.nagisa.18064110','chapter14.nagisa.18063760'),
                        'chapter15.69880':('chapter15.71120','chapter15.69930'),
                        'chapter16.kotomi.03049010':('chapter16.kotomi.03049150','chapter16.kotomi.03049060'),
                        'chapter17.fuko.04061470':('chapter17.fuko.04061740','chapter17.fuko.04061520'),
                        'chapter18.ryou.02055690':('chapter18.ryou.02055810','chapter18.ryou.02055740'),
                        'chapter17.yukine.08037170':('chapter17.yukine.08037370','chapter17.yukine.08037220'),
                        'chapter21.tomoyo.05054110':('chapter21.tomoyo.05054640','chapter21.tomoyo.05054160'),
                        'chapter22.kotomi.03074570':('chapter22.kotomi.03075190','chapter22.kotomi.03074620'),
                        'chapter23.tomoyo.05062140':('chapter23.tomoyo.05063240','chapter23.tomoyo.05062190'),
                        'chapter25.kotomi.03087270':('chapter25.kotomi.03087580','chapter25.kotomi.03087330'),
                        'chapter28.fuko.04084470':('chapter28.fuko.04085080','chapter28.fuko.04084520'),
                        'chapter28.tomoyo.05072930':('chapter28.tomoyo.05074060','chapter28.tomoyo.05072980'),
                        'chapter28.tomoyo.05075590':('chapter28.tomoyo.05076980','chapter28.tomoyo.05075640'),
                        'chapter28.kotomi.03100970':('chapter28.kotomi.03101350','chapter28.kotomi.03101020'),
                        'chapter28.nagisa.18140560':('chapter28.nagisa.18140710','chapter28.nagisa.18140610'),
                        'chapter28.nagisa.18143520':('chapter28.nagisa.18143580','chapter28.nagisa.18143970'),
                        'chapter27.kotomi.03098800':('chapter27.kotomi.03099040','chapter27.kotomi.03098850'),
                        'chapter24.ryou.02081740':('chapter24.ryou.02081860','chapter24.ryou.02081790'),
                    }.get(entry['node_id'])
                    if choice_targets and not entry.get('calendar'):
                        click();wait_for_choice(2)
                        if group in [16, 17, 18, 19, 20, 22, 23, 24, 25, 26, 27, 28, 29, 37]:
                            capture(f'group-{group}/choice')
                        key(0xffc2) # F5, explicit save at choice.
                        click(600,502);wait_for_node(choice_targets[0])
                        key(0xffc6) # F9, exact choice restored.
                        assert 'choice_count=2' in click(button=8)
                        click(600,454);wait_for_node(choice_targets[1])
                        if group in [16, 17, 18, 19, 20, 22, 23, 24, 25, 26, 27, 28, 29, 37]:
                            key(0xffc2) # Save a branch together with its rollback history.
                            key(0xff08) # Backspace returns to the line before the choice.
                            assert f'->"{entry["node_id"]}"' in click(button=8)
                            key(0xffc6)
                            assert choice_targets[1] in click(button=8)
                            key(0xff08)
                            assert f'->"{entry["node_id"]}"' in click(button=8)
                            click();wait_for_choice(2)
                            key(0xffc2)
                        choices_verified=True
                        quick_choice_owner=entry['node_id']
                    three_choice_targets={
                        'after-story.19050490':('after-story.19050760','after-story.19050600','after-story.19050550'),
                        'after-story.19025250':('after-story.19026020','after-story.19025650','after-story.19025310'),
                        'after-story.19025330':('after-story.19026020','after-story.19025650','after-story.19025390'),
                        'after-story.19025730':('after-story.19026020','after-story.19025810','after-story.19025390'),
                    }.get(entry['node_id'])
                    if three_choice_targets and not entry.get('calendar'):
                        click();wait_for_choice(3)
                        capture(f'group-{group}/choice-three-{entry["node_id"]}')
                        key(0xffc2)
                        for option,(choice_y,target) in enumerate(zip([502,454,406],three_choice_targets)):
                            if option:
                                key(0xffc6);wait_for_choice(3)
                            click(600,choice_y);wait_for_node(target)
                        key(0xffc2) # Keep the upper branch and its actual rollback stage.
                        key(0xff08);assert f'->"{entry["node_id"]}"' in click(button=8)
                        key(0xffc6);assert three_choice_targets[2] in click(button=8)
                        key(0xff08);assert f'->"{entry["node_id"]}"' in click(button=8)
                        click();wait_for_choice(3);key(0xffc2)
                        choices_verified=True
                        quick_choice_owner=entry['node_id']
                    if entry['node_id']=='fuko-prank8.04016280' and not entry.get('calendar'):
                        click();assert 'choice_count=5' in click(button=8)
                        capture('group-17/choice-five')
                        key(0xffc2)
                        click(600,502);assert 'fuko-prank8.04017620' in click(button=8)
                        key(0xffc6);assert 'choice_count=5' in click(button=8)
                        click(600,502);assert 'fuko-prank8.04017620' in click(button=8)
                        key(0xff08);assert f'->"{entry["node_id"]}"' in click(button=8)
                        click();assert 'choice_count=5' in click(button=8)
                        key(0xffc2)
                        choices_verified=True
                        quick_choice_owner=entry['node_id']
                    return_to_hub()
                    (OUT/'checkpoints.json').write_text(json.dumps(evidence,ensure_ascii=False,indent=2)+'\n')
                print(f'CHECKPOINT_GROUP_OK group={group} count={len(group_entries)}',flush=True)
            if args.nodes:
                missing=set(args.nodes)-{r['entry']['node_id'] for r in evidence}
                assert not missing, f'Requested checkpoint messages were not checked: {sorted(missing)}'
            # F5 above deliberately creates one quick save; all later review jumps
            # and return-to-title/close actions must preserve that exact position.
            if choices_verified:
                quick=list(Path(saves).rglob('slot-0.json'));assert len(quick)==1
                saved=json.loads(quick[0].read_text())
                assert saved['node_id']==quick_choice_owner and saved['review'], 'Review autosave replaced explicit save'
            elif args.groups:
                assert saved_files('slot-0.json')==continue_before,'Review changed the normal continue slot'
            if args.groups:
                assert saved_files('story-progress.json')==progress_before,'Review changed permanent story progress'
            assert read_runtime(path).count('[CLICK #')==seq
            def load_fixture(fixture):
                saved=json.loads(fixture.read_text())
                target=Path(saves)/'clannad-remake/saves'/saved['story_id']/'slot-0.json'
                target.parent.mkdir(parents=True,exist_ok=True)
                shutil.copyfile(fixture,target)
                key(0xffc6)
                return saved
            for fixture in args.saved_scene:
                saved=load_fixture(fixture)
                time.sleep(args.saved_scene_delay if args.saved_scene_delay is not None else (.2 if fixture.stem.startswith('may12-additive-') else 1.5))
                result=click(button=8)
                if (saved['direction']['gate']['kind'] in {'time','message','choice'}
                        and args.saved_scene_delay is not None and args.saved_scene_delay<1):
                    # Loading from a menu pauses the authored clock until its
                    # exit animation finishes. Capture the resumed stage, not
                    # the cached menu surface; preserve the actual save clock.
                    deadline=time.monotonic()+8
                    while True:
                        clock_line=next(line for line in result.splitlines() if 'timeline=' in line and 'time_ms=' in line)
                        clock_value=int(clock_line.split('time_ms=',1)[1].split()[0])
                        if clock_value>saved['direction']['now_ms']:break
                        assert time.monotonic()<deadline,result
                        time.sleep(.03);result=click(button=8)
                assert f'->"{saved["node_id"]}"' in result,result
                view='End' if saved['direction']['gate']['kind']=='finished' else 'Play'
                assert f'view={view}->{view}' in result,result
                resource=saved['direction']['state']['resource']
                assert f'resource={resource} ' in result,result
                if fixture.stem=='ryou-delayed-expression':
                    assert 'resource=CGKY20 ' in result,result
                if fixture.stem=='ring-playing':
                    assert any('id=RING ' in line and 'state=playing' in line for line in result.splitlines()),result
                if fixture.stem in ['after14-engine-driving','yoshino.14005550']:
                    assert any('id=ENGINE ' in line and 'state=playing' in line for line in result.splitlines()),result
                if fixture.stem=='ring-stopped':
                    assert not any('id=RING ' in line and 'state=playing' in line and float(re.search(r'volume=([0-9.]+)',line)[1])>0 for line in result.splitlines()),result
                if fixture.stem=='knock-mid-fade':
                    assert 'KNOCK' in result,result
                if fixture.stem=='may11-kotomi-continue-choice':
                    assert 'choice_count=2' in result,result
                    key(0xffc2)
                    click(600,502);wait_for_node('chapter28.kotomi.03102760')
                    capture('saved-scenes/may11-kotomi-continue-branch')
                    key(0xffc6);assert 'choice_count=2' in click(button=8)
                    click(600,454);wait_for_node('chapter28.kotomi.03102580')
                    key(0xffc6);assert 'choice_count=2' in click(button=8)
                if fixture.stem=='may14-nagisa-carry':
                    assert 'choice_count=2' in result,result
                    click(600,454);time.sleep(2.5)
                    assert 'view=Title->Title' in click(button=8)
                    capture('saved-scenes/may14-carry-yes')
                    load_fixture(fixture);time.sleep(.5)
                    assert 'choice_count=2' in click(button=8)
                    click(600,502);time.sleep(2.5)
                    assert 'view=Title->Title' in click(button=8)
                    capture('saved-scenes/may14-carry-no')
                    load_fixture(fixture);time.sleep(.5)
                if fixture.stem=='narration-after-kendo':
                    assert 'audio voice=none' in result,result
                shot='saved-scenes/'+fixture.stem
                capture(shot)
                key(0x0068);time.sleep(.25);capture(shot+'-art');key(0x0068)
                record=dict(entry=dict(node_id=saved['node_id'],resource=resource,fixture=str(fixture)),diagnostics=result,reading=shot+'.png',hidden_dialogue=shot+'-art.png')
                evidence.append(record)
                effects=saved['direction']['state']['effects']
                if effects.get('movie'):
                    movie_resource=effects['movie']['resource']
                    assert f'render overlay resource={movie_resource} frame=' in result,result
                    if movie_resource=='OP00':
                        assert 'audio bgm id=OP00 ' in result and 'state=playing' in result,result
                        advanced=click()
                        if fixture.stem=='op-first-view':
                            assert 'blocked_wait' in advanced and 'render overlay resource=OP00 frame=' in advanced,advanced
                        elif fixture.stem=='op-rewatch':
                            advanced=wait_for_node('fantasy.01005160')
                            assert 'movie=None' in advanced and 'cursor_hidden=false' in advanced,advanced
                            capture(shot+'-returned')
                    elif movie_resource=='SZZC':
                        assert 'audio bgm id=BGM26A ' in result and 'state=playing' in result,result
                        assert 'asset=assets/cinematics/memories/' in result and 'cursor_hidden=true' in result,result
                        advanced=click()
                        if saved['direction']['gate'].get('interruptible'):
                            if saved['direction']['state']['flags'].get('@渚は助けた',0)==1:
                                assert 'movie_fade_to_white=Some(' in advanced,advanced
                            else:
                                assert 'resource: "SZZD00"' in advanced,advanced
                        else:assert 'blocked_wait' in advanced,advanced
                        capture(shot+'-after-key')
                    else:raise AssertionError(movie_resource)
                    record['advance']=advanced
                if fixture.stem in ['common-ending-old-live-bad1','common-ending-real-bad0','common-ending-00090800']:
                    target='school-ending.00090780'if fixture.stem.endswith('old-live-bad1')else'school-ending.00090810'
                    advanced=result
                    for _ in range(14):
                        advanced=click()
                        if fixture.stem.endswith('real-bad0'):assert not any(f'->"school-ending.{n}"'in advanced for n in ['00090780','00090790','00090800']),advanced
                        if f'->"{target}"'in advanced:break
                    assert f'->"{target}"'in advanced,advanced
                    if fixture.stem.endswith('old-live-bad1'):assert 'return_stack=[65195]'in advanced,advanced
                    else:assert 'return_stack=[]'in advanced,advanced
                    record['source_guard_continuation']=advanced;capture(shot+'-source-continuation')
                    if fixture.stem=='common-ending-00090800':
                        key(0xff08);rolled=click(button=8)
                        assert '->"school-ending.00090800"'in rolled and 'return_stack=[65195]'in rolled,rolled
                        record['callee_rollback']=rolled;capture(shot+'-callee-rollback')
                if effects.get('caption_voice'):
                    clip,started=effects['caption_voice']
                    assert f'caption_voice={clip} started_ms={started} ' in result,result
                    voice_line=next(line for line in result.splitlines()if f'audio voice id={clip} ' in line)
                    assert 'original=koe/z8000.ovk' in voice_line,voice_line
                    if 'state=not_loaded'in voice_line:
                        duration=float(subprocess.check_output(['ffprobe','-v','error','-show_entries','format=duration','-of','default=noprint_wrappers=1:nokey=1',str(BASE/f'assets/audio/voice-{clip}.ogg')],text=True))*1000
                        assert saved['direction']['now_ms']-started>=duration,voice_line
                    else:assert any(f'state={state}'in voice_line for state in ['playing','finished']),voice_line
                    elapsed=int(re.search(r'caption_voice=\d+ started_ms=\d+ elapsed_ms=(\d+)',result)[1])
                    position=int(re.search(r'position_ms=(\d+)',voice_line)[1])
                    assert abs(position-elapsed)<1500,(elapsed,position,voice_line)
                    pcm=effects.get('ambient',{}).get('0')
                    if pcm and pcm.get('resource')=='SIZEN'and pcm.get('fade_to',1)>0:
                        assert 'audio ambient0 id=SIZEN 'in result and 'asset=assets/audio/effect-SIZEN.wav'in result,result
                    record['caption_voice_resume']=dict(clip=clip,elapsed_ms=elapsed,audio_position_ms=position)
                if fixture.stem=='after89-last-auto-0':
                    deadline=time.monotonic()+12
                    while True:
                        coda=click(button=8);clock=int(re.search(r'\btime_ms=(\d+)',coda)[1])
                        if 'resource=FGNG20 ' in coda and clock-saved['direction']['now_ms']>=7250:break
                        assert time.monotonic()<deadline,coda
                        time.sleep(.05)
                    assert 'true_credits=Some(' not in coda,coda
                    record['coda_full_CG']=coda;capture(shot+'-FGNG20-full')
                if effects.get('true_credits') is not None:
                    assert 'true_credits=Some(' in result and 'cursor_hidden=true' in result,result
                    elapsed=saved['direction']['now_ms']-effects['true_credits']
                    if elapsed<280000:assert 'audio bgm id=BGM34 ' in result and 'state=playing' in result,result
                    if fixture.stem.startswith('after89-actual-replay-'):
                        advanced=click();assert 'true_credits_skip_fade=Some(' in advanced,advanced
                        record['advance']=advanced;deadline=time.monotonic()+12
                        while 'view=Title->Title' not in advanced:
                            assert time.monotonic()<deadline,advanced
                            time.sleep(.1);advanced=click(button=8)
                        record['after_true_credit_skip']=advanced;capture(shot+'-skipped-ending')
                    elif fixture.stem=='after89-timed-initial-whitefade':
                        advanced=click();assert 'blocked_wait' in advanced and 'true_credits=Some(' in advanced,advanced
                        record['advance']=advanced;capture(shot+'-after-blocked-key')
                if effects.get('route_credits') is not None:
                    flags = saved['direction']['state']['flags']
                    roll = 'SR_NAME1' if flags.get('@アナキーエンドロール') == 1 else 'SR_NAME2' if flags.get('@ことみエンドロール') == 1 else 'SR_NAME3'
                    assert all(f'resource={roll}_{i} ' in result for i in range(3)),result
                    advanced=click()
                    if fixture.stem in ['mei-credits','mei-credits-intro']:assert 'blocked_wait' in advanced and 'route_credits=Some(' in advanced,advanced
                    elif fixture.stem=='mei-credits-rewatch':
                        assert 'route_credits=None' in advanced,advanced
                        deadline=time.monotonic()+4
                        while 'light_gain=Some(' not in advanced:
                            assert time.monotonic()<deadline,advanced
                            time.sleep(.05)
                            advanced=click(button=8)
                        capture(shot+'-skipped')
                    record['advance']=advanced
                if effects.get('light_gain') is not None:
                    assert f'resource={effects.get("light_gain_resource") or "SHGET00"} ' in result,result
                    deadline=time.monotonic()+4
                    while True:
                        audio=click(button=8)
                        if 'audio pcm0 id=HGET ' in audio and 'state=playing' in audio:break
                        assert time.monotonic()<deadline,audio
                        time.sleep(.05)
                    record['light_sound']=audio
                    capture(shot+'-orb')
                print(f'SAVED_SCENE_OK {fixture.stem} resource={resource}',flush=True)
            terminal_messages = set()
            if args.resume_ending_save:
                terminal_messages.update(json.loads((BASE/'assets/direction/opening.json').read_text())['terminal_messages'])
            resumes=[(fixture,node,False) for fixture,node in args.resume_save]
            resumes += [(fixture,node,True) for fixture,node in args.resume_ending_save]
            for fixture, node, ending in resumes:
                fixture=Path(fixture)
                saved=load_fixture(fixture)
                if node=='fantasy.01004420' and not (OUT/'fantasy-title-vii.png').is_file():
                    deadline=time.monotonic()+10
                    while True:
                        intro=click(button=8)
                        fantasy_line=next((line for line in intro.splitlines() if 'fantasy=Some(FantasyTitle { number: 7' in line),'')
                        if 'text_started_ms: Some' in fantasy_line:
                            time.sleep(.7);capture('fantasy-title-vii');break
                        assert time.monotonic()<deadline,intro
                        time.sleep(.05)
                expected_view = 'Title' if ending and node in terminal_messages else 'End' if ending else 'Play'
                view_marker = f'view={expected_view}->{expected_view}'
                deadline=time.monotonic()+args.resume_timeout
                while True:
                    result=click(button=8)
                    if (f'->"{node}"' in result
                            and (not ending or (view_marker in result and 'gate=Finished' in result))):break
                    assert time.monotonic()<deadline, result
                    time.sleep(.2)
                assert view_marker in result,result
                shot='resumed-saves/'+fixture.stem
                capture(shot)
                if ending:
                    source_gate=saved['direction']['gate']['kind']
                    assert source_gate in {'finished','time'},saved['direction']['gate']
                    # Finished optional chapters and timed post-message outros
                    # can retain the same message while transitioning. Require
                    # the expected screen and Finished gate without advancing messages.
                    evidence.append(dict(entry=dict(node_id=node,fixture=str(fixture)),
                                         diagnostics=result,reading=shot+'.png',ending_resume=True,ending_source_gate=source_gate))
                    (OUT/'checkpoints.json').write_text(json.dumps(evidence,ensure_ascii=False,indent=2)+'\n')
                    print(f'RESUME_ENDING_SAVE_OK {fixture.stem} -> {node}',flush=True)
                    continue
                key(0xff08)
                rollback=click(button=8)
                assert f'->"{saved["node_id"]}"' in rollback,rollback
                record=dict(entry=dict(node_id=node,fixture=str(fixture)),diagnostics=result,rollback=rollback,reading=shot+'.png')
                if args.require_message_rollback:
                    pending=saved['direction_pending']
                    assert pending['gate']['kind']=='message' and 'gate=Message' in rollback,rollback
                    assert f'resource={pending["state"]["resource"]} ' in rollback,rollback
                    capture(shot+'-rollback');record['rollback_reading']=shot+'-rollback.png'
                evidence.append(record)
                (OUT/'checkpoints.json').write_text(json.dumps(evidence,ensure_ascii=False,indent=2)+'\n')
                print(f'RESUME_SAVE_OK {fixture.stem} -> {node}',flush=True)
            stop_game(app)
            if not args.skip_smoke:
                with (OUT/'smoke.log').open('w') as log:
                    result=subprocess.run([*launch,'--smoke-test'],cwd=BASE,env=env,stdout=log,stderr=subprocess.STDOUT,timeout=60)
                assert result.returncode==0,(OUT/'smoke.log').read_text()[-3000:]
            (OUT/'checkpoints.json').write_text(json.dumps(evidence,ensure_ascii=False,indent=2)+'\n')
            checked=len(evidence)
            print(f'CHAPTERS_NATIVE_OK checkpoints={checked} groups={args.groups} choices_save_restore={choices_verified} review_progress_isolated={bool(args.groups)}',flush=True)
        finally:
            if connection:x11.XCloseDisplay(connection)
            stop_game(app)
            if xvfb:xvfb.terminate();xvfb.wait(timeout=5)
            if sink_module:subprocess.run(['pactl','unload-module',sink_module],check=True)
            display_lock.close()
            (OUT/'cleanup.json').write_text(json.dumps(dict(app_returncode=app.returncode if app else None,xvfb_returncode=xvfb.returncode if xvfb else None,isolated_resources_closed=True))+'\n')

if __name__=='__main__':main()
