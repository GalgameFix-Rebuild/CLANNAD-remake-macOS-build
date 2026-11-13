"""Migrate the requested opening excerpt from the official text concordance.

The scene assignments below are reviewed against the eight supplied screenshots.
This is a bounded linear excerpt, not a general Siglus interpreter.
"""
from pathlib import Path
import hashlib
import json

BASE = Path(__file__).resolve().parents[1]
REFERENCE = BASE/'reference/original/scripts/dialogue-zh'


def read(scene, first, last):
    data = json.loads((REFERENCE/f'{scene}.json').read_text())
    return [r for r in data['dialogue'] if first <= r['text_id'] <= last]


def credit(heading, names, right=False):
    return dict(heading=heading, names=names, right=right)


aliases = {290: 'hill.sigh', 320: 'hill.girl', 400: 'hill.nod',
           450: 'hill.question', 590: 'hill.surprised'}
nodes = []
for row in read('seen6900', 1000020, 1000230):
    ident = row['text_id']
    nodes.append(dict(id=f'prologue.{ident}', text=row['chinese'], speaker='',
                      scene='snow', music='fantasy', voice=None,
                      credit=(credit('scenario', 'Jun Maeda\nKai\nYuuichi Suzumoto', True)
                              if ident >= 1000130 else credit('original picture', 'Itaru Hinoue')),
                      source=dict(scene='seen6900', line=row['source_line'], text_id=ident)))
for row in read('seen0414', 20, 640):
    ident = row['text_id']
    scene = ('black' if ident < 40 else 'road' if ident < 160 else
             'gate' if ident < 250 else 'sky' if ident < 320 else
             'nagisa_a' if ident < 400 else 'nagisa_b' if ident < 450 else
             'nagisa_c' if ident < 590 else 'nagisa_d')
    credits = None
    if scene == 'road':
        credits = (credit('music', 'Sinji Orito\nMagome Togoshi\nwith Key') if ident < 100 else
                   credit('graphics', 'Shinory\nNa-Ga\nMochisuke\nTorino', True))
    elif scene == 'gate':
        credits = credit('program / effect', 'Namahamu\nYouhei Sueda')
    voices = row['voice_candidates']
    assert len(voices) <= 1
    speaker = row['speaker_original'].strip('【】')
    speaker = {'女の子': '女孩', '声': '声音'}.get(speaker, speaker)
    nodes.append(dict(id=aliases.get(ident, f'hill.{ident:05d}'),
                      speaker=speaker, text=row['chinese'], scene=scene,
                      music='nagisa' if ident >= 320 else 'town', credit=credits,
                      voice=f"{int(voices[0]['voice_id']) % 100000:03d}" if voices else None,
                      source=dict(scene='seen0414', line=row['source_line'], text_id=ident)))
assert len(nodes) == 85
for i, node in enumerate(nodes):
    node['next'] = nodes[i+1]['id'] if i+1 < len(nodes) else None
payload = dict(id='clannad-original-opening-eight-shots-v3', title='四月十四日 · 初遇',
               start=nodes[0]['id'], preview='hill.girl', nodes=nodes,
               scope='Original prologue and hill encounter through text 640; eight remade illustrations. Later scenes are not included.',
               credit_source='reference/original/scripts/source/seen9076.ss:18',
               source_tables=[dict(path=f'reference/original/scripts/dialogue-zh/{s}.json',
                                   sha256=hashlib.sha256((REFERENCE/f'{s}.json').read_bytes()).hexdigest())
                              for s in ['seen6900','seen0414']])
(BASE/'assets/story/opening.json').write_text(json.dumps(payload, ensure_ascii=False, indent=2)+'\n')
print(f'Migrated {len(nodes)} original messages and {sum(n["voice"] is not None for n in nodes)} voice calls.')
