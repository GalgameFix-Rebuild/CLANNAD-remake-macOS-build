"""Use the installed ALSA runtime to satisfy alsa-sys's linker-only probe.

No headers are required by alsa-sys (it ships generated bindings). This private
pkg-config entry is only used when the system development package is absent.
It does not install or modify any system files.
"""
from pathlib import Path
import ctypes,ctypes.util,os,subprocess

base=Path(__file__).resolve().parents[1]
if subprocess.run(['pkg-config','--exists','alsa']).returncode==0:
    raise SystemExit(0)
name=ctypes.util.find_library('asound')
if not name:raise SystemExit('ALSA runtime is missing. Install libasound2-dev for a Linux build.')
library=ctypes.CDLL(name)
library.snd_asoundlib_version.restype=ctypes.c_char_p
version=library.snd_asoundlib_version().decode()
candidates=[p for folder in ['/usr/lib/x86_64-linux-gnu','/usr/lib/aarch64-linux-gnu','/usr/lib64','/usr/lib','/lib/x86_64-linux-gnu'] for p in Path(folder).glob('libasound.so.2')]
if not candidates:raise SystemExit('Cannot locate libasound.so.2; install libasound2-dev.')
local=base/'.build-deps/lib'
(local/'pkgconfig').mkdir(parents=True,exist_ok=True)
link=local/'libasound.so'
if not link.exists():link.symlink_to(candidates[0].resolve())
(local/'pkgconfig/alsa.pc').write_text(f'prefix={local}\nlibdir=${{prefix}}\nName: alsa\nDescription: Installed ALSA runtime linker support\nVersion: {version}\nLibs: -L${{libdir}} -lasound\n')
print(f'Private ALSA build support: {version}')
