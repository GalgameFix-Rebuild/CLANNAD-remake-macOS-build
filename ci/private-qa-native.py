#!/usr/bin/env python3
"""Run existing native validation and smoke entrypoints with private local input."""
import os
from pathlib import Path
import subprocess
import sys


def run(exe, scratch, label, args, timeout, markers):
    home = scratch / ('qa-home-' + label)
    tmp = home / 'tmp'
    tmp.mkdir(parents=True, mode=0o700)
    env = dict(os.environ, HOME=str(home), TMPDIR=str(tmp))
    env.pop('CLANNAD_RESOURCE_ROOT', None)
    env.pop('CLANNAD_PRIVATE_QA_INPUT', None)
    log = home / 'native.log'
    try:
        with log.open('wb') as out:
            result = subprocess.run([str(exe), *args], cwd=home, env=env,
                                    stdout=out, stderr=subprocess.STDOUT,
                                    timeout=timeout, check=False)
    except subprocess.TimeoutExpired:
        print(f'PRIVATE_{label}=FAIL timeout', flush=True)
        return False
    text = log.read_text(errors='replace')
    ok = result.returncode == 0 and all(marker in text for marker in markers)
    # Only output bounded technical summaries, never original media, private
    # paths, complete game logs, or arbitrary source data.
    for line in text.splitlines():
        if line.startswith(('audio_setup result=','original_audio music_tracks=',
                            'original_audio voice_bindings=', 'original_audio voice_samples=',
                            'original_audio result=', 'SMOKE_AUDIO_SETUP_CARD_PRESENTED',
                            'SMOKE_AUDIO_SETUP_OK','SMOKE_OK')):
            print(line[:240], flush=True)
    print(f'PRIVATE_{label}={"PASS" if ok else "FAIL"} exit={result.returncode}', flush=True)
    if not ok:
        for line in text.splitlines():
            if line.startswith(('Error:', 'thread ', '资源核验未通过', '音频来源')):
                print(line.replace(str(scratch), '<private>').replace(str(home), '<private>')[:240])
                break
    return ok


if __name__ == '__main__':
    exe = Path(sys.argv[1]).resolve(strict=True)
    scratch = Path(sys.argv[2]).resolve(strict=True)
    root = scratch / 'original'
    assert root.is_dir()
    arg = ['--original-audio', str(root)]
    if not run(exe, scratch, 'SOURCE_SETUP', ['--check-audio-setup','--force-original-audio', *arg], 180, ['audio_setup result=passed']):
        sys.exit(1)
    if not run(exe, scratch, 'ORIGINAL_AUDIO', ['--check-original-audio', *arg], 480, ['original_audio result=passed']):
        sys.exit(1)
    # macOS smoke tests deliberately require an explicit standard resource
    # root; the two preceding native window probes already cover automatic
    # bundle discovery without this test-only option.
    resources = exe.parent.parent / 'Resources'
    assert resources.is_dir()
    if not run(exe, scratch, 'RUNTIME_SMOKE', ['--smoke-test','--setup-original-audio', '--resource-root', str(resources), *arg], 180,
               ['SMOKE_AUDIO_SETUP_CARD_PRESENTED','SMOKE_AUDIO_SETUP_OK','SMOKE_OK','audio=true']):
        sys.exit(1)
    print('PRIVATE_NATIVE_VALIDATION=PASS (automated path-entry and save/load; Finder gestures and physical Mac pending)')
