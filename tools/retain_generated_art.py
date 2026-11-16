"""Retain an unmodified built-in image result and a per-asset provenance record."""
import argparse
import hashlib
import json
import shutil
from pathlib import Path
from PIL import Image

BASE=Path(__file__).resolve().parents[1]

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--jobs',required=True)
    parser.add_argument('--resource',required=True)
    parser.add_argument('--source',required=True)
    parser.add_argument('--batch',default='april16-18')
    args=parser.parse_args()
    rows=json.loads((BASE/args.jobs).read_text())
    job=next(r for r in rows if r['resource']==args.resource)
    source=Path(args.source);dest=BASE/job['output']
    batch=BASE/'artifacts'/args.batch
    staged=batch/'staged'/f'{args.resource}.png'
    staged.parent.mkdir(parents=True,exist_ok=True)
    assert source.is_file() and not dest.exists() and not staged.exists(),dest
    with Image.open(source) as img:
        size=list(img.size)
        assert max(size)>1000 and min(size)>700,size
        if job['alpha']:
            assert img.mode=='RGBA' and img.getchannel('A').getextrema()==(0,255),'Missing transparency'
        elif job['resource'].startswith('SCLAP'):assert .4<size[0]/size[1]<.6,('Expected calendar strip',size)
        else:assert 1.77<size[0]/size[1]<1.79,('Expected 16:9',size)
    shutil.copyfile(source,staged)
    record=dict(job,generator='built-in image_gen',generated_source=str(source),size=size,
                sha256=hashlib.sha256(staged.read_bytes()).hexdigest())
    out=batch/'generated'/f'{args.resource}.json'
    out.parent.mkdir(parents=True,exist_ok=True)
    out.write_text(json.dumps(record,ensure_ascii=False,indent=2)+'\n')
    print(f"Retained {args.resource}: {size[0]}x{size[1]}, alpha={job['alpha']}")

if __name__=='__main__':main()
