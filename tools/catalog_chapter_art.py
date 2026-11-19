"""Measure unmodified generated PNGs for consistent native sprite placement.

Reads alpha for layout only; never crops, repaints, or writes raster pixels.
"""
import hashlib
import json
from pathlib import Path
from PIL import Image

BASE=Path(__file__).resolve().parents[1]

def main():
    manifest=json.loads((BASE/'assets/art/chapter-provenance.json').read_text())
    lighting_path=BASE/'assets/art/scene-lighting/provenance.json'
    lighting=json.loads(lighting_path.read_text())
    layouts=[]
    placements={}
    for row in manifest+lighting:
        path=BASE/row['output'];ident=row['resource']
        assert hashlib.sha256(path.read_bytes()).hexdigest()==row['sha256']
        with Image.open(path) as image:
            assert list(image.size)==row['size']
            if ident.startswith('CG'):
                assert image.mode=='RGBA'
                alpha=image.getchannel('A')
                bounds=alpha.point(lambda value:255 if value>=128 else 0).getbbox()
                assert bounds and alpha.getextrema()==(0,255)
                # Original sprites have identical pose-family framing. Generated
                # variants differ in canvas padding; normalize only the GPU quad.
                top=32 if ident.startswith(('CGSH','CGMS')) else 72 if ident.startswith('CGRY') else 82 if ident.startswith('CGNG1') else 55
                bottom=720
                if any('/'+batch+'/' in row['output'] for batch in ['april16-18','april19-21','april22','april23-25','april26','april27','april28','april29','april30']):
                    with Image.open(BASE/row['reference']) as original:
                        source_bounds=original.getchannel('A').point(lambda value:255 if value>=128 else 0).getbbox()
                    assert source_bounds
                    top=source_bounds[1]*.75;bottom=source_bounds[3]*.75
                    row['source_opaque_bounds']=list(source_bounds)
                if row.get('layout_reference'):
                    top,bottom=placements[row['layout_reference']]
                placements[ident]=(top,bottom)
                layouts.append('\t'.join(map(str,[ident,*bounds,top,bottom])))
                row['opaque_bounds']=list(bounds)
                master='CGSH10B' if ident.startswith('CGSH') else 'CGRY15' if ident.startswith('CGRY') else 'CGNG30'
                folder='chapter-one' if ident.startswith('CGSH') else 'chapter-two'
                if 'references' not in row and not ident.startswith(('CGKT','CGSH','CGFU')):
                    row['references']=([f'assets/art/{folder}/{master}.png'] if ident!=master else [])+[row['reference']]
                    if ident=='CGNG30':row['references'].insert(0,'assets/art/opening-v3/nagisa-d.png')
            else:
                if ident.startswith('SCLAP'):assert .4<image.width/image.height<.6
                else:assert image.width/image.height>1.77 and image.width/image.height<1.79
                row.setdefault('references',[row['reference']])
    (BASE/'assets/art/chapter-layout.tsv').write_text('\n'.join(layouts)+'\n')
    (BASE/'assets/art/chapter-provenance.json').write_text(json.dumps(manifest,ensure_ascii=False,indent=2)+'\n')
    lighting_path.write_text(json.dumps(lighting,ensure_ascii=False,indent=2)+'\n')
    print(f'Validated {len(manifest)} chapter images and {len(lighting)} lighting variants; measured {len(layouts)} sprite placements')

if __name__=='__main__':main()
