"""Decode only the original true-route memory film for portable native playback.

Reconstruct source30Hz held-frame timing,including the declared final hold;
identical JPEGs share one physical file. There is no soundtrack stream.
"""
from pathlib import Path
import subprocess,json,hashlib,os
ROOT=Path(__file__).resolve().parents[1];A=ROOT/'artifacts/after88';out=ROOT/'assets/cinematics/memories';tmp=A/'source-decoded-frames';source=ROOT/'reference/original/video/SZZC.ogv'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
if (out/'provenance.json').exists():
 data=json.loads((out/'provenance.json').read_text());assert data['source_sha256']==sha(source)
 assert (out/'frames.txt').read_text().splitlines()==data['frames']
 for row in data['canonical_frames']:assert sha(out/row['file'])==row['sha256']
 print('Reused verified source memory movie,shared held frames and exact30Hz index.');raise SystemExit(0)
out.mkdir(exist_ok=True);assert not list(out.glob('*.jpg'));tmp.mkdir(exist_ok=True)

probe=json.loads(subprocess.check_output(['ffprobe','-v','error','-show_entries','stream=codec_type,width,height,r_frame_rate,duration','-of','json',str(source)]));assert probe['streams']==[dict(codec_type='video',width=640,height=480,r_frame_rate='30/1',duration='240.000000')]
subprocess.run(['ffmpeg','-v','error','-i',str(source),'-map','0:v:0','-vf','tpad=stop_mode=clone:stop_duration=1,fps=30','-t','240','-fps_mode','cfr','-q:v','4',str(tmp/'%05d.jpg')],check=True)
files=sorted(tmp.glob('*.jpg'));assert len(files)==7200,len(files);canonical={};physical=[];frames=[]
for i,p in enumerate(files):
 h=sha(p)
 if h not in canonical:
  dest=out/p.name;p.rename(dest);canonical[h]=dest.name;physical.append(dict(file=dest.name,sha256=h))
 else:p.unlink()
 frames.append(canonical[h])
tmp.rmdir()
data=dict(resource='SZZC',source='reference/original/video/SZZC.ogv',source_sha256=sha(source),source_caller='seen6803.ss:432',source_macro='seen9081.ss:#Z03',source_size=[640,480],frame_size=[640,480],fps_numerator=30,fps_denominator=1,duration_ms=240000,source_natural_display_ms=230180,frame_count=7200,canonical_frame_count=len(physical),conversion='Offline JPEG q4 at exact source30Hz and original640x480;identical encoded frames share one physical file. Original silent film uses existing score music,no extra soundtrack or runtime decoder.',frames=frames,canonical_frames=physical)
(out/'frames.txt').write_text('\n'.join(frames)+'\n')
(out/'provenance.json').write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n');print('MEMORY_MOVIE_IMPORTED',len(frames),'timeline frames;',len(physical),'unique files',flush=True)
