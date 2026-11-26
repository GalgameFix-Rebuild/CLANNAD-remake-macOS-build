"""Import the original opening movie and school-route credit rolls.

Frames retain source cadence and 4:3 composition; the native renderer fits
them within 16:9. Offline conversion avoids a runtime ffmpeg dependency.
"""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess

BASE = Path(__file__).resolve().parents[1]
OUT = BASE / 'assets/cinematics'
SOURCE = BASE.parent / '【官方中文】CLANNAD/mov/OP00_HIGH.wmv'

def sha(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()

def record_audio(data):
    path=BASE/'assets/audio/provenance.json'
    rows=json.loads(path.read_text())
    if not any(row['output']=='assets/audio/OP00.ogg' for row in rows):
        rows.append(dict(role='original OP movie soundtrack',source_audio='mov/OP00_HIGH.wmv',
            source_sha256=data['source_sha256'],output='assets/audio/OP00.ogg',
            sha256=data['audio']['sha256'],conversion_provenance='assets/cinematics/provenance.json'))
        path.write_text(json.dumps(rows,ensure_ascii=False,indent=2)+'\n')

def import_credits():
    rows = []
    for variant in ('SR_NAME1', 'SR_NAME2', 'SR_NAME3'):
        for i in range(3):
            src = BASE / f'reference/original/images/{variant}/{variant}_cut{i:03d}.png'
            dst = OUT / f'credits/{variant}_{i}.png'
            dst.parent.mkdir(parents=True, exist_ok=True)
            digest = sha(src)
            if not dst.exists() or sha(dst) != digest:
                shutil.copyfile(src, dst)
            rows.append(dict(path=str(dst.relative_to(BASE)), source=str(src.relative_to(BASE)), sha256=digest))
    return rows

def main():
    frames = OUT / 'op00'
    frames.mkdir(parents=True, exist_ok=True)
    marker = OUT / 'provenance.json'
    if marker.exists():
        data=json.loads(marker.read_text())
        assert data['source_sha256']==sha(SOURCE)
        for row in data['frames'] + data['credits']:
            assert sha(BASE/row['path'])==row['sha256']
        assert sha(BASE/data['audio']['path'])==data['audio']['sha256']
        credits = import_credits()
        if credits != data['credits']:
            data['credits'] = credits
            marker.write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n')
        record_audio(data)
        print('Reused verified OP and credits conversion')
        return
    subprocess.run(['ffmpeg','-hide_banner','-loglevel','error','-i',str(SOURCE),
                    '-map','0:v:0','-vf','scale=960:720','-fps_mode','passthrough',
                    '-q:v','4',str(frames/'%05d.jpg')],check=True)
    audio=BASE/'assets/audio/OP00.ogg'
    subprocess.run(['ffmpeg','-hide_banner','-loglevel','error','-i',str(SOURCE),
                    '-map','0:a:0','-ar','48000','-ac','2','-c:a','libvorbis','-q:a','5',str(audio)],check=True)
    pcm=subprocess.run(['ffmpeg','-hide_banner','-loglevel','error','-i',str(audio),
                        '-f','s16le','-acodec','pcm_s16le','-'],stdout=subprocess.PIPE,check=True).stdout
    count=len(pcm)//4
    loops_path=BASE/'assets/audio/music-loops.json'
    loops=json.loads(loops_path.read_text())
    loops['tracks'].append(dict(theme='OP00',resource='OP00',asset='assets/audio/OP00.ogg',
        asset_sha256=sha(audio),source=dict(path=str(SOURCE),role='original movie soundtrack'),
        sample_rate=48000,channels=2,frame_count=count,start_frame=0,end_frame=count,loop_frame=0))
    loops_path.write_text(json.dumps(loops,ensure_ascii=False,indent=2)+'\n')
    data=dict(source=str(SOURCE),source_sha256=sha(SOURCE),duration_ms=152818,
        fps_numerator=30000,fps_denominator=1001,source_size=[1280,960],frame_size=[960,720],
        conversion='Original OP decoded offline to JPEG quality 4 at source cadence; soundtrack encoded once to Vorbis quality 5. Native 4:3 fit without crop or stretch.',
        frames=[dict(path=str(p.relative_to(BASE)),sha256=sha(p)) for p in sorted(frames.glob('*.jpg'))],
        audio=dict(path='assets/audio/OP00.ogg',sha256=sha(audio),sample_rate=48000,channels=2,frame_count=count),credits=import_credits())
    marker.write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n')
    record_audio(data)
    print(f"Imported {len(data['frames'])} original OP frames, soundtrack and three credit rolls")

if __name__=='__main__':main()
