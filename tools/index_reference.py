"""Build a read-only resource catalogue and static dialogue concordance.

This does not execute Siglus commands or flatten branches into a new story.
Raw sources remain authoritative for calls, conditions, timing and transitions.
"""
from __future__ import annotations

import argparse
import csv
import json
from pathlib import Path
import re
import struct

from extract_reference import ROOT, SOURCE, digest, write_json

IMAGE_TOKEN = re.compile(r'(?<![A-Za-z0-9_])([A-Za-z_][A-Za-z0-9_]*)(?![A-Za-z0-9_])')
EVENT = re.compile(
    r'[@＠]KOE\(\s*(?P<voice>\d+)\s*,\s*(?P<actor>\d+)'
    r'|[@＠]mes\(\s*(?P<text>\d+)\s*,'
    r'|[@＠]HAIKEI\s*=\s*\((?P<background>[^)]*)\)'
    r'|[@＠]MPLAY\((?P<music>[^)]*)\)', re.IGNORECASE)


def active_line(line):
    # Whole-line comments are common, including disabled copies of commands.
    if line.lstrip().startswith((';', '//')):
        return ''
    return line.split('//', 1)[0]


def write_csv(path, fields, rows):
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open('w', encoding='utf-8-sig', newline='') as handle:
        writer = csv.DictWriter(handle, fieldnames=fields, extrasaction='ignore')
        writer.writeheader()
        writer.writerows(rows)


def translations():
    entries, names, tables = {}, {}, []
    for path in sorted((ROOT/'localization').glob('text*.csv')):
        with path.open(encoding='utf-8-sig', newline='') as handle:
            reader = csv.reader(handle)
            columns = next(reader)
            types = next(reader)
            positions = {key: i for i, key in enumerate(columns)}
            count = 0
            for row in reader:
                if not row:
                    continue
                def value(column):
                    index = positions.get(column)
                    return row[index] if index is not None and index < len(row) else ''
                japanese, chinese = value('0'), value('2')
                if '500' not in positions:
                    if japanese:
                        names[japanese] = chinese
                    count += 1
                    continue
                identifier = value('500')
                if not identifier.isdigit():
                    raise ValueError(f'Invalid text identifier in {path.name}: {row!r}')
                key = int(identifier)
                entry = {'text_id': key, 'speaker_original': value('50'),
                         'japanese': japanese, 'chinese': chinese,
                         'table': path.name, 'table_row': int(row[0])}
                if key in entries:
                    raise ValueError(f'Duplicate localization ID {key}')
                entries[key] = entry
                count += 1
            tables.append({'path': str(path.relative_to(ROOT)), 'columns': columns,
                           'types': types, 'rows': count})
    return entries, names, tables


def image_catalogue(allow_incomplete):
    resources, outputs, missing = [], [], []
    for source in sorted((SOURCE/'g00').glob('*.g00')):
        name = source.stem
        marker = ROOT/'images'/name/'_extraction.json'
        with source.open('rb') as handle:
            header = handle.read(5)
        kind, width, height = struct.unpack('<BHH', header)
        if not marker.is_file():
            missing.append(name)
            continue
        data = json.loads(marker.read_text())
        # Prefixes are useful browsing hints, not verified semantic labels.
        hint = ('background' if name.startswith('BG') else
                'event_cg' if name.startswith('FG') else
                'character' if name.startswith('cg') else 'other')
        row = {'resource': name, 'category_hint': hint, 'g00_type': kind,
               'canvas_width': width, 'canvas_height': height,
               'source': data['source'], 'source_sha256': data['source_sha256'],
               'views': [], 'metadata': []}
        for output in data['outputs']:
            path = ROOT/'images'/name/output['path']
            if not path.is_file():
                raise FileNotFoundError(path)
            relative = str(path.relative_to(ROOT))
            if path.suffix.lower() in ('.png', '.jpg', '.jpeg'):
                row['views'].append(relative)
                outputs.append({'resource': name, 'path': relative,
                                'width': output['width'], 'height': output['height'],
                                'mode': output['mode'], 'bytes': output['bytes']})
            else:
                row['metadata'].append(relative)
        resources.append(row)
    if missing and not allow_incomplete:
        raise RuntimeError(f'{len(missing)} image resources are still extracting; rerun later')
    write_json(ROOT/'catalog/images.json', {'resources': resources, 'missing': missing})
    write_csv(ROOT/'catalog/images.csv',
              ['resource', 'category_hint', 'g00_type', 'canvas_width', 'canvas_height',
               'source', 'source_sha256', 'views', 'metadata'],
              ({**r, 'views': '|'.join(r['views']), 'metadata': '|'.join(r['metadata'])}
               for r in resources))
    write_csv(ROOT/'catalog/image-files.csv',
              ['resource', 'path', 'width', 'height', 'mode', 'bytes'], outputs)
    return {r['resource'].lower(): r for r in resources}, missing, outputs


def music_macros():
    result = {}
    for path in sorted((ROOT/'scripts/source').glob('*.inc')):
        for number, raw in enumerate(path.read_text(encoding='utf-8-sig').splitlines(), 1):
            line = active_line(raw)
            found = re.match(r'\s*#DEFINE\s+([@＠]\S+)\s+(BGM\w+)\s*$', line)
            if found:
                result[found[1]] = {'resource': found[2], 'source': path.name, 'line': number}
    write_json(ROOT/'catalog/music-macros.json', result)
    return result


def build_dialogue(texts, macros):
    all_stems = {p.stem.lower(): p.stem for p in (SOURCE/'g00').glob('*.g00')}
    compiled = {}
    with (ROOT/'voice-index/koe_master.csv').open(encoding='utf-8-sig', newline='') as handle:
        for row in csv.DictReader(handle):
            compiled.setdefault(int(row['koe_no']), []).append(row)
    scenes, all_dialogue, voice_calls, missing_text = [], [], [], []
    for source in sorted((ROOT/'scripts/source').glob('*.ss')):
        dialogue, events, references = [], [], set()
        previous_background, previous_music, pending_voices = None, None, []
        for number, raw in enumerate(source.read_text(encoding='utf-8-sig').splitlines(), 1):
            line = active_line(raw)
            if not line:
                continue
            resources = sorted({all_stems[token.lower()] for token in IMAGE_TOKEN.findall(line)
                                if token.lower() in all_stems})
            if resources:
                events.append({'kind': 'image_reference', 'source_line': number,
                               'resources': resources, 'command': raw})
                references.update(resources)
            for match in EVENT.finditer(line):
                if match['background'] is not None:
                    refs = [all_stems[t.lower()] for t in IMAGE_TOKEN.findall(match['background'])
                            if t.lower() in all_stems]
                    previous_background = {'source_line': number, 'resources': refs,
                                           'expression': match['background']}
                elif match['music'] is not None:
                    expression = match['music'].strip()
                    previous_music = {'source_line': number, 'expression': expression,
                                      'resolved_macro': macros.get(expression)}
                    events.append({'kind': 'music', **previous_music})
                elif match['voice'] is not None:
                    code = int(match['voice'])
                    voice_path = f'audio/voice/z{code // 100000:04d}_{code % 100000}.ogg'
                    candidate = {'voice_id': f'{code:09d}', 'actor_code': match['actor'],
                                 'source_line': number, 'path': voice_path,
                                 'file_exists': (ROOT/voice_path).is_file()}
                    pending_voices.append(candidate)
                    voice_calls.append({'scene': source.stem, **candidate})
                else:
                    identifier = int(match['text'])
                    original = texts.get(identifier)
                    if original is None:
                        missing_text.append({'scene': source.stem, 'line': number,
                                             'text_id': identifier})
                        original = {'text_id': identifier}
                    entry = {'scene': source.stem, 'source_line': number, **original,
                             'voice': pending_voices[0] if len(pending_voices) == 1 else None,
                             'voice_candidates': pending_voices,
                             'preceding_background_in_source': previous_background,
                             'preceding_music_in_source': previous_music}
                    for pending_voice in pending_voices:
                        candidates = compiled.get(int(pending_voice['voice_id']), [])
                        callsite = f"SceneZH.pck!{source.stem}.dat:{pending_voice['source_line']}"
                        verified = next((r for r in candidates if callsite in r['callsite'].split(';')), None)
                        pending_voice['source_line_gap'] = number-pending_voice['source_line']
                        pending_voice['compiled_callsite_verified'] = verified is not None
                        pending_voice['duration_seconds'] = (
                            float(verified['duration_sec']) if verified and verified['duration_sec'] else None)
                        pending_voice['adjacent_line'] = pending_voice['source_line_gap'] == 1
                    dialogue.append(entry)
                    pending_voices = []
        payload = {'scene': source.stem, 'source': str(source.relative_to(ROOT)),
                   'source_sha256': digest(source),
                   'interpretation': 'static source order; calls and branches are not executed',
                   'dialogue': dialogue, 'resource_events': events}
        write_json(ROOT/'scripts/dialogue-zh'/f'{source.stem}.json', payload)
        scenes.append({'scene': source.stem, 'source': payload['source'],
                       'dialogue_file': f'scripts/dialogue-zh/{source.stem}.json',
                       'dialogue_count': len(dialogue),
                       'voice_count': sum(len(d['voice_candidates']) for d in dialogue),
                       'image_resources': sorted(references)})
        all_dialogue.extend(dialogue)
    flat = []
    for row in all_dialogue:
        candidates = row['voice_candidates']
        background = row['preceding_background_in_source'] or {}
        def joined(key):
            return '|'.join(str(v.get(key, '')) for v in candidates)
        flat.append({**row, 'voice_id': joined('voice_id'),
                     'voice_candidate_count': len(candidates),
                     'voice_path': joined('path'),
                     'voice_duration_seconds': joined('duration_seconds'),
                     'voice_line': joined('source_line'),
                     'voice_adjacent_line': joined('adjacent_line'),
                     'compiled_callsite_verified': joined('compiled_callsite_verified'),
                     'preceding_image_resources': '|'.join(background.get('resources', [])),
                     'preceding_image_source_line': background.get('source_line', '')})
    fields = ['scene', 'source_line', 'text_id', 'speaker_original', 'japanese', 'chinese',
              'table', 'table_row', 'voice_candidate_count', 'voice_id', 'voice_path', 'voice_duration_seconds',
              'voice_line', 'voice_adjacent_line', 'compiled_callsite_verified',
              'preceding_image_resources', 'preceding_image_source_line']
    write_csv(ROOT/'catalog/dialogue.csv', fields, flat)
    voice_rows = []
    for row in flat:
        for voice in row['voice_candidates']:
            voice_rows.append({**row, 'voice_id': voice['voice_id'], 'voice_path': voice['path'],
                               'voice_duration_seconds': voice['duration_seconds'],
                               'voice_line': voice['source_line'],
                               'voice_adjacent_line': voice['adjacent_line'],
                               'compiled_callsite_verified': voice['compiled_callsite_verified']})
    write_csv(ROOT/'voice-index/dialogue.csv', fields, voice_rows)
    write_json(ROOT/'catalog/scenes.json', scenes)
    write_json(ROOT/'catalog/voice-calls.json', voice_calls)
    opening = [r for r in all_dialogue if r['scene'] == 'seen0414' and 20 <= r['text_id'] <= 680]
    assert len(opening) == 67, len(opening)
    write_json(ROOT/'opening/seen0414.json', {'scope': 'hill encounter only, not full game prologue',
                                           'dialogue': opening})
    write_csv(ROOT/'opening/seen0414-dialogue.csv', fields,
              (r for r in flat if r['scene'] == 'seen0414' and 20 <= r['text_id'] <= 680))
    readable = ['坂道初遇：官方中文与原资源对照',
                '范围：seen0414.ss，文本编号 20～680；不是整部游戏的完整开场流程。',
                '画面标注仅表示源码前面出现的资源，条件和跨场景调用以原脚本为准。', '']
    for row in opening:
        background = row['preceding_background_in_source'] or {}
        readable.append(f"[{row['text_id']:08d}] seen0414.ss:{row['source_line']}")
        readable.append(f"{row['speaker_original']} {row['chinese']}".strip())
        if row['voice_candidates']:
            readable.append('配音：'+' | '.join(v['path'] for v in row['voice_candidates']))
        if background.get('resources'):
            readable.append('前序画面：'+' / '.join(background['resources']))
        readable.append('')
    (ROOT/'opening/坂道初遇-原剧本对照.txt').write_text('\n'.join(readable), encoding='utf-8')
    missing_voice = [v for v in voice_calls if not v['file_exists']]
    paired = [v for r in all_dialogue for v in r['voice_candidates']]
    write_json(ROOT/'catalog/voice-pairs-requiring-review.json',
               [{'scene': r['scene'], 'source_line': r['source_line'], 'text_id': r['text_id'],
                 'voice_candidates': r['voice_candidates']}
                for r in all_dialogue if len(r['voice_candidates']) > 1 or
                any(not v['adjacent_line'] or not v['compiled_callsite_verified']
                    for v in r['voice_candidates'])])
    voice_ids = {int(v['voice_id']) for v in voice_calls}
    exported = {int(m[1])*100000+int(m[2]) for p in (ROOT/'audio/voice').glob('*.ogg')
                if (m := re.fullmatch(r'z(\d+)_(\d+)', p.stem))}
    validation = {'scenes': len(scenes), 'message_calls': len(all_dialogue),
                  'source_voice_calls': len(voice_calls), 'unique_source_voice_ids': len(voice_ids),
                  'voice_calls_paired_to_next_message': len(paired),
                  'messages_with_alternative_voice_candidates': sum(len(r['voice_candidates']) > 1 for r in all_dialogue),
                  'adjacent_voice_message_pairs': sum(v['adjacent_line'] for v in paired),
                  'compiled_callsite_verified_pairs': sum(v['compiled_callsite_verified'] for v in paired),
                  'missing_localization': missing_text, 'missing_voice_files': missing_voice,
                  'exported_voice_files': len(exported),
                  'voice_files_without_static_source_calls': [f'{v:09d}' for v in sorted(exported-voice_ids)],
                  'warning': 'Static associations are not a branch-aware playback trace. Nonadjacent pairs require review.'}
    write_json(ROOT/'catalog/dialogue-validation.json', validation)
    if missing_text or missing_voice:
        raise RuntimeError('Unresolved dialogue/audio references; see catalogue validation')
    return validation


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--allow-incomplete', action='store_true')
    args = parser.parse_args()
    images, missing, files = image_catalogue(args.allow_incomplete)
    texts, names, tables = translations()
    write_json(ROOT/'catalog/localization-tables.json', tables)
    write_json(ROOT/'catalog/name-translations.json', names)
    validation = build_dialogue(texts, music_macros())
    summary = {'complete_image_extraction': not missing, 'image_resources': len(images),
               'viewable_images': len(files), 'localization_entries_with_global_ids': len(texts),
               'localization_tables': len(tables), **validation}
    write_json(ROOT/'catalog/summary.json', summary)
    (ROOT/'README.md').write_text(
        '# CLANNAD 原素材参考库\n\n'
        '这是开发参考资料。重制程序仍使用现有 Rust 工程。\n\n'
        f"- 图片：{len(images):,} 个 G00 资源，导出 {len(files):,} 张可查看图片，保留切片元数据。\n"
        f"- 剧本：{validation['scenes']} 个场景，{validation['message_calls']:,} 处台词调用，官方中文与日文对照。\n"
        f"- 配音：{validation['exported_voice_files']:,} 个音频文件，另有 51 首配乐和 56 项音效。\n\n"
        '[开场中文对照](opening/坂道初遇-原剧本对照.txt) · '
        '[原图清单](catalog/images.csv) · [全部台词](catalog/dialogue.csv) · '
        '[验证报告](catalog/dialogue-validation.json)\n\n'
        '[详细使用说明](../../docs/original-reference.md)\n\n'
        '静态对照不执行分支。多候选配音、条件和时序需结合原脚本核对。\n', encoding='utf-8')
    print(json.dumps({k: v for k, v in summary.items()
                      if not isinstance(v, (list, dict))}, ensure_ascii=False, indent=2))


if __name__ == '__main__':
    main()
