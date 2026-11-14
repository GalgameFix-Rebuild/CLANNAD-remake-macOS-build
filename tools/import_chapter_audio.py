"""Retain original scope-specific voices byte-for-byte; encode missing BGM once."""
import hashlib
import json
import shutil
import subprocess
from pathlib import Path

BASE=Path(__file__).resolve().parents[1]
ORIGINAL=BASE.parent/'【官方中文】CLANNAD'
OUT=BASE/'assets/audio'

def digest(path):return hashlib.sha256(path.read_bytes()).hexdigest()

def main():
    score=json.loads((BASE/'assets/direction/opening.json').read_text())
    records=json.loads((OUT/'provenance.json').read_text())
    existing={r['output'] for r in records}
    for step in score['steps']:
        if step['kind']!='voice' or len(step['clip_id'])!=9:continue
        ident=step['clip_id'];bank=ident[:4];entry=int(ident[4:])
        src=BASE/f'reference/original/audio/voice/z{bank}_{entry}.ogg'
        dst=OUT/f'voice-{ident}.ogg';shutil.copyfile(src,dst)
        path=str(dst.relative_to(BASE))
        if path not in existing:
            records.append(dict(role=f'original voice {ident}',source_audio=f'koe/z{bank}.ovk',
                                decoded_source=str(src.relative_to(BASE)),output=path,sha256=digest(dst),
                                source_sha256=digest(ORIGINAL/f'koe/z{bank}.ovk')));existing.add(path)
    old={'BGM26A','BGM01','BGM02A'}
    for code in sorted({s['resource'] for s in score['steps'] if s['kind']=='music'}-old):
        dst=OUT/f'{code}.ogg';src=BASE/f'reference/original/audio/bgm/{code}.wav'
        if not dst.exists():
            subprocess.run(['ffmpeg','-hide_banner','-loglevel','error','-y','-i',str(src),
                            '-c:a','libvorbis','-q:a','5',str(dst)],check=True)
        path=str(dst.relative_to(BASE))
        if path not in existing:
            records.append(dict(role='original music',source_audio=f'bgm/{code}.nwa',
                                source_sha256=digest(ORIGINAL/f'bgm/{code}.nwa'),output=path,sha256=digest(dst)))
    (OUT/'provenance.json').write_text(json.dumps(records,ensure_ascii=False,indent=2)+'\n')
    print(f'Audio manifest: {len(records)} retained assets')

if __name__=='__main__':main()
