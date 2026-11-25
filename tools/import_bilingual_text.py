"""Retain official Japanese text alongside the current authored Chinese story.

The separate catalogue leaves the story graph and direction fingerprint intact.
Source IDs, rather than translated strings, identify messages and choice labels.
"""
import csv
import hashlib
import json
from pathlib import Path

BASE = Path(__file__).resolve().parents[1]
OUTPUT = BASE / 'assets/story/japanese.json'

def localize_after_story_speakers(story, score):
    """Fill untranslated speaker fields with the game's Chinese name lookup."""
    with (BASE / 'reference/original/localization/text23.dbs.csv').open(encoding='utf-8-sig') as f:
        names = {}
        for row in csv.reader(f):
            if row[0].isdigit():
                names.setdefault(row[1], row[2])  # The original find_str uses the first entry.
    entry = score['entry_points']['after-story']['cursor']
    for node in story['nodes']:
        route = score['review_routes'].get(node['id'], {})
        if route.get('start_cursor') != entry:
            continue
        parts = node.get('parallel', [node])
        for part in parts:
            speaker = part['speaker']
            part['speaker'] = names.get(speaker, speaker)
        if 'parallel' in node:
            node['speaker'] = ' / '.join(part['speaker'] for part in parts)


def build_catalogue(story, score):
    rows, sources = {}, []
    for path in sorted((BASE / 'reference/original/localization').glob('text*.csv')):
        sources.append(dict(path=str(path.relative_to(BASE)), sha256=hashlib.sha256(path.read_bytes()).hexdigest()))
        with path.open(encoding='utf-8-sig') as handle:
            for row in csv.reader(handle):
                if len(row) >= 5 and row[0].isdigit() and row[-1].isdigit():
                    rows[int(row[-1])] = row

    def original(node):
        if node.get('placeholder'):
            return dict(text=node['japanese_text'], speaker='')
        if node.get('parallel'):
            parts = [original(part) for part in node['parallel']]
            return dict(text='　　'.join(p['text'] for p in parts),
                        speaker=' / '.join(p['speaker'] for p in parts))
        ident = node['source']['text_id']
        row = rows[ident]
        assert row[2], ('Missing Japanese source', node['id'], ident)
        return dict(text=row[2], speaker=row[1].strip('【】'))

    messages = {node['id']: original(node) for node in story['nodes']}
    choices = {}
    for step in score['steps']:
        if step['kind'] == 'choice':
            for option in step['options']:
                ident = option['text_id']
                if step.get('placeholder') or step.get('system_dialog'):
                    choices[str(ident)] = option['japanese_text']
                    continue
                assert rows[ident][2], ('Missing Japanese choice', ident)
                choices[str(ident)] = rows[ident][2]
    return dict(story_id=story['id'], messages=messages, choices=choices,
                source='Official text database, language column 0'+(', and authored preview text' if any(n.get('placeholder') for n in story['nodes']) else ''), sources=sources)


def write_catalogue(story, score):
    catalogue = build_catalogue(story, score)
    OUTPUT.write_text(json.dumps(catalogue, ensure_ascii=False, indent=2) + '\n')
    return catalogue


if __name__ == '__main__':
    story = json.loads((BASE / 'assets/story/opening.json').read_text())
    score = json.loads((BASE / 'assets/direction/opening.json').read_text())
    data = write_catalogue(story, score)
    print(f"Retained Japanese: {len(data['messages'])} messages, {len(data['choices'])} choice labels")
