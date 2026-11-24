"""Refresh album thumbnails and edge luminance from a debug build's art registry."""
import argparse
import json
from pathlib import Path
import re

from PIL import Image, ImageOps

ROOT = Path(__file__).resolve().parents[1]
ALBUM = ROOT / 'assets/cg-gallery'
CELL = (128, 72)
COLUMNS = 12


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('registry', type=Path, help='target/debug/build/.../out/chapter_assets.rs')
    registry = parser.parse_args().registry.read_text()
    art = {key: ROOT / path for key, path in re.findall(
        r'Art \{resource:"([^"]+)",texture:\d+,path:"([^"]+)"', registry)}
    for letter in 'ABCDE':
        folder = 'opening-v4' if letter == 'E' else 'opening-v3'
        art['FGNG01' + letter] = ROOT / 'assets/art' / folder / f'nagisa-{letter.lower()}.png'

    catalog = ALBUM / 'catalog.json'
    groups = json.loads(catalog.read_text())
    frames = [frame for group in groups for frame in group['frames']]
    assert len(frames) == len(set(frames))
    rows = (len(frames) + COLUMNS - 1) // COLUMNS
    atlas = Image.new('RGB', (COLUMNS * CELL[0], rows * CELL[1]))
    linear = [(v / 3294.6 if v <= 10 else ((v / 255 + .055) / 1.055) ** 2.4) for v in range(256)]
    index = 0
    for group in groups:
        dark = 0
        for offset, resource in enumerate(group['frames']):
            with Image.open(art[resource]) as source:
                thumb = ImageOps.fit(source.convert('RGB'), CELL, method=Image.Resampling.LANCZOS)
            atlas.paste(thumb, (index % COLUMNS * CELL[0], index // COLUMNS * CELL[1]))
            edge = [thumb.getpixel((x,y)) for y in range(0,72,3) for x in range(0,128,3)
                    if x < 23 or x > 118 or y < 7 or y > 63]
            light = sum(.2126*linear[r] + .7152*linear[g] + .0722*linear[b] for r,g,b in edge) / len(edge)
            if light < .25:
                dark |= 1 << offset
            index += 1
        group['dark'] = dark
    atlas.save(ALBUM / 'thumbnails.jpg', quality=91, subsampling=0)
    catalog.write_text('[\n' + ',\n'.join('  ' + json.dumps(g,ensure_ascii=False) for g in groups) + '\n]\n')


if __name__ == '__main__':
    main()
