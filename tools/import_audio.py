"""Import only the explicitly retained audio; never read old scripts or artwork."""
from pathlib import Path
import hashlib,json,shutil,subprocess

BASE=Path(__file__).resolve().parents[1]
ORIGINAL=BASE.parent/'【官方中文】CLANNAD'
TOOL=BASE/'.build-deps/media-venv/bin/siglus-ssu'
WORK=BASE/'.build-deps/audio-work'
OUT=BASE/'assets/audio'
OUT.mkdir(parents=True,exist_ok=True)
manifest=[]

def decode(source,destination):
    result=subprocess.run([str(TOOL),'-s','--x',str(source),str(destination)],capture_output=True,text=True)
    if result.returncode:raise RuntimeError(result.stdout+result.stderr)

def record(source,output,role):
    manifest.append({'role':role,'source_audio':str(source.relative_to(ORIGINAL)),
       'source_sha256':hashlib.sha256(source.read_bytes()).hexdigest(),
       'output':str(output.relative_to(BASE)),'sha256':hashlib.sha256(output.read_bytes()).hexdigest()})

for code,name in [('BGM01','town.ogg'),('BGM02A','nagisa.ogg'),('BGM26A','fantasy.ogg'),('BGM30','title.ogg')]:
    src=ORIGINAL/'bgm'/f'{code}.nwa';decode(src,WORK)
    subprocess.run(['ffmpeg','-hide_banner','-loglevel','error','-y','-i',str(WORK/f'{code}.wav'),'-c:a','libvorbis','-q:a','5',str(OUT/name)],check=True)
    record(src,OUT/name,'original music')

src=ORIGINAL/'koe/z0414.ovk';decode(src,WORK/'voice')
for entry in range(0,241,20):
    dst=OUT/f'voice-{entry:03}.ogg'
    shutil.copy2(WORK/'voice'/f'z0414_{entry}.ogg',dst)
    record(src,dst,f'original Nagisa voice, entry {entry}')

for code,name in [('SIZEN','nature.wav'),('FOOTSTEP','footstep.wav'),('TRET','title-select.wav'),('S00','choice-hover.wav')]:
    src=ORIGINAL/'wav'/f'{code}.nwa';decode(src,WORK)
    shutil.copy2(WORK/f'{code}.wav',OUT/name)
    record(src,OUT/name,'original sound effect')

(OUT/'provenance.json').write_text(json.dumps(manifest,ensure_ascii=False,indent=2),encoding='utf-8')
print(f'Imported {len(manifest)} original audio assets. No old image, script or program file was read.')
