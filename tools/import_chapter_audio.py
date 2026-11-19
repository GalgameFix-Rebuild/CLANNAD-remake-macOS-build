"""Retain original scope-specific voices byte-for-byte; encode missing BGM once."""
import hashlib
import argparse
import json
import re
import shutil
import subprocess
import wave
from pathlib import Path

BASE=Path(__file__).resolve().parents[1]
ORIGINAL=BASE.parent/'【官方中文】CLANNAD'
OUT=BASE/'assets/audio'

def digest(path):
    with path.open('rb') as stream:return hashlib.file_digest(stream,'sha256').hexdigest()

def update_loops():
    path=OUT/'music-loops.json'
    catalog=json.loads(path.read_text())
    existing={r['resource'] for r in catalog['tracks']}
    config=BASE/'reference/original/config/Gameexe.ini'
    for line,text in enumerate(config.read_text(encoding='utf-8-sig').splitlines(),1):
        match=re.match(r'#BGM\.\d+\s*=\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)',text)
        if not match:continue
        resource,file,start,end,loop=match.groups()
        asset=OUT/(resource+'.ogg')
        if resource in existing or not asset.is_file():continue
        with wave.open(str(BASE/f'reference/original/audio/bgm/{file}.wav')) as audio:
            frames=audio.getnframes();rate=audio.getframerate();channels=audio.getnchannels()
        catalog['tracks'].append(dict(theme=resource,resource=resource,asset=str(asset.relative_to(BASE)),
            asset_sha256=digest(asset),source=dict(path=str(config.relative_to(BASE)),line=line,text=text),
            sample_rate=rate,channels=channels,frame_count=frames,start_frame=int(start),
            end_frame=min(int(end),frames),loop_frame=int(loop)))
        existing.add(resource)
    path.write_text(json.dumps(catalog,ensure_ascii=False,indent=2)+'\n')

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--score',default='assets/direction/opening.json')
    parser.add_argument('--from-step',type=int,default=0,help='Import only the added score suffix.')
    args=parser.parse_args()
    assert args.from_step>=0
    score=json.loads((BASE/args.score).read_text())
    score['steps']=score['steps'][args.from_step:]
    records=json.loads((OUT/'provenance.json').read_text())
    existing={r['output'] for r in records}
    source_hashes={}
    for step in score['steps']:
        if step['kind']!='voice' or len(step['clip_id'])!=9:continue
        ident=step['clip_id'];bank=ident[:4];entry=int(ident[4:])
        if bank not in source_hashes:source_hashes[bank]=digest(ORIGINAL/f'koe/z{bank}.ovk')
        src=BASE/f'reference/original/audio/voice/z{bank}_{entry}.ogg'
        dst=OUT/f'voice-{ident}.ogg'
        if str(dst.relative_to(BASE)) not in existing or not dst.is_file():shutil.copyfile(src,dst)
        path=str(dst.relative_to(BASE))
        if path not in existing:
            records.append(dict(role=f'original voice {ident}',source_audio=f'koe/z{bank}.ovk',
                                decoded_source=str(src.relative_to(BASE)),output=path,sha256=digest(dst),
                                source_sha256=source_hashes[bank]));existing.add(path)
    old={'BGM26A','BGM01','BGM02A'}
    raw_sfx_folder=next((p for p in ORIGINAL.iterdir() if p.is_dir() and p.name.lower()=='wav'),None)
    raw_sfx={p.stem.upper():p for p in raw_sfx_folder.iterdir()} if raw_sfx_folder else {}
    decoded_sfx={p.stem.upper():p for p in (BASE/'reference/original/audio/sfx').glob('*.wav')}
    for resource in sorted({s['resource'] for s in score['steps'] if s['kind'] in ['sound','ambient']}):
        src=decoded_sfx[resource]
        dst=OUT/f'effect-{resource}.wav'
        if str(dst.relative_to(BASE)) not in existing or not dst.is_file():shutil.copyfile(src,dst)
        path=str(dst.relative_to(BASE))
        raw=raw_sfx.get(resource)
        record=dict(role='original story sound effect',resource=resource,
                decoded_source=str(src.relative_to(BASE)),output=path,sha256=digest(dst),
                source_audio=str(raw.relative_to(ORIGINAL)) if raw else str(src.relative_to(BASE)))
        if raw:record['source_sha256']=digest(raw)
        if path not in existing:
            records.append(record)
            existing.add(path)
        else:next(r for r in records if r['output']==path).update(record)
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
    update_loops()
    print(f'Audio manifest: {len(records)} retained assets')

if __name__=='__main__':main()
