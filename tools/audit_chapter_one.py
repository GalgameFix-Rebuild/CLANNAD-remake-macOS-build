"""Independently reconcile every active April 14 source line with exported cues.

This reads the original source and the *exported* score, without invoking either
bounded compiler. Passing is T (static evidence), never proof of native timing.
The full line ledger goes to artifacts; a compact scene table goes to docs.
"""
from __future__ import annotations

import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path
import re

from parse_opening_direction import BASE, SOURCE, cleaned_lines, sha


def original_lines():
    """Follow the actual first FARCALL, stopping the child at its first return."""
    for line, text in cleaned_lines('seen0414.ss'):
        if not text:
            continue
        yield 'seen0414.ss', line, text.replace('＠', '@')
        if re.fullmatch(r'FARCALL\(seen6900,\s*00\)', text):
            entered = False
            for child_line, child_text in cleaned_lines('seen6900.ss'):
                if child_text.upper() == '#Z00':
                    entered = True
                if entered and child_text:
                    yield 'seen6900.ss', child_line, child_text.replace('＠', '@')
                    if child_text.lower() == 'return':
                        break


def audit(score=None, story=None):
    score = score or json.loads((BASE/'assets/direction/opening.json').read_text())
    story = story or json.loads((BASE/'assets/story/opening.json').read_text())
    by_source = defaultdict(list)
    for index, event in enumerate(score['steps']):
        by_source[(event['source']['file'], event['source']['line'])].append((index, event))
    nodes = {node['id']: node for node in story['nodes']}
    music = {}
    for _, text in cleaned_lines('_CL_sys01.inc'):
        match = re.fullmatch(r'#DEFINE\s+([@＠]\S+)\s+(BGM\w+)\s*', text, re.I)
        if match:
            music[match[1].replace('＠', '@')] = match[2]
    effects = {}
    for _, text in cleaned_lines('_system_adv.ss'):
        match = re.match(r'case\((\d+)\)\s+\$wipeNo\s*=\s*(\d+)\s+\$time\s*=\s*(\d+)', text, re.I)
        if match:
            effects[int(match[1])] = (int(match[2]), int(match[3]))

    rows, errors, message_ids, scene_rows = [], [], [], []
    background, selected_options = 'KURO', []
    for file, line, text in original_lines():
        staged_background = file == 'seen0414.ss' and line >= 222
        events = by_source[(file, line)]
        kinds = [e['kind'] for _, e in events]
        row = dict(file=file, line=line, event_indices=[i for i, _ in events],
                   event_kinds=kinds, classification='syntax', detail='')

        def require(kind, **fields):
            candidates = [e for _, e in events if e['kind'] == kind]
            if not any(all(e.get(k) == v for k, v in fields.items()) for e in candidates):
                errors.append(f'{file}:{line}: missing/mismatched {kind} {fields}')
            row['classification'] = 'mapped'
            return next(iter(candidates), {})

        if match := re.search(r'@mes\(\s*(\d+)\s*,', text, re.I):
            ident = int(match[1])
            event = require('message', text_id=ident)
            message_ids.append(ident)
            row['detail'] = f'text_id={ident}'
            if '@SIZE(36)' in text:
                node = nodes.get(event.get('node_id'), {})
                if node.get('text_size') != 30.75:
                    errors.append(f'{file}:{line}: expected source 36→41→30.75 text size')
                row['detail'] += '; font=41 original / 30.75 remake'
            if match := re.search(r'@SHAKE\((\d+)\)', text):
                require('shake', pattern=int(match[1]))
        elif match := re.fullmatch(r'@HAIKEI\s*=\s*\((\w+)\)', text, re.I):
            background = match[1].upper()
            if staged_background:
                require('prepare_scene', resource=background)
            row.update(classification='staged_background', detail=background)
        elif match := re.fullmatch(r'@(BC00|FG00)\(\s*(\d+)(.*)\)', text, re.I):
            effect = int(match[2])
            portraits = [p.upper() for p in re.findall(r'CG\w+|FGMS\d+', match[3], re.I)]
            native, duration = effects[effect]
            binding = dict(resource='CURRENT', inherit_filter=True) if staged_background else dict(resource=background)
            event = require('scene', **binding, effect_id=effect,
                            engine_wipe_id=native, duration_ms=duration)
            if event.get('portraits',[]) != portraits:
                errors.append(f'{file}:{line}: portrait composition differs: expected {portraits}')
            row['detail'] = f'{background}'+(' + '+','.join(portraits) if portraits else '')+f'; wipe={effect}/{native}; {duration}ms'
            scene_rows.append(row)
        elif match := re.fullmatch(r'@MPLAY\(([^,)]+)(?:,\s*(\d+))?\)', text):
            resource = music.get(match[1].strip(), match[1].strip())
            require('music', resource=resource, fade_ms=int(match[2] or 0))
            row['detail'] = resource
        elif match := re.fullmatch(r'@MFADE\((\d+)\)', text):
            require('music_fade', duration_ms=int(match[1]))
            row['detail'] = match[1]+'ms asynchronous'
        elif match := re.fullmatch(r'@KOE\((\d+),\s*(\d+)\)', text):
            require('voice', voice_id=f'{int(match[1]):09d}', actor_code=int(match[2]))
            row['detail'] = f'{int(match[1]):09d}'
        elif match := re.fullmatch(r'TIMEWAIT(_KEY)?\((\d+)\)', text):
            require('wait', duration_ms=int(match[2]), interruptible=bool(match[1]))
            row['detail'] = match[2]+'ms'+(' input interruptible' if match[1] else ' fixed')
        elif match := re.fullmatch(r'@日付表示\s*=\s*@(しない|する)', text):
            require('assign', variable='@日付表示', value={'literal': int(match[1]=='する')})
            row['detail'] = 'date badge '+('on' if match[1]=='する' else 'off')
        elif text == '@カレンダー':
            require('calendar_start', id='0414', background='SCLAB00', illustration='SCLAP00',
                    date_resource='SCLA0414_ZH')
            waits = [e['duration_ms'] for _, e in events if e['kind']=='wait']
            if waits != [1000, 1000, 800, 2000]:
                errors.append(f'{file}:{line}: calendar macro wait sequence {waits}')
            row['detail'] = '0414 / SCLAB00 / SCLAP00 / SCLA0414_ZH; 4800ms'
            scene_rows.append(row)
        elif text == '@KEIKA00':
            scenes = [e for _, e in events if e['kind']=='scene']
            if [(e['resource'],e['duration_ms'],e.get('portraits',[])) for e in scenes] != [('KURO',1000,[]),('CURRENT',1000,[])] or not scenes[-1].get('inherit_filter'):
                errors.append(f'{file}:{line}: elapsed-time macro must clear portraits and fade black/back')
            row.update(classification='mapped', detail=f'{background} → KURO → {background}; 1000+1000ms; portraits cleared')
            scene_rows.append(row)
        elif match := re.fullmatch(r'@FULLQUAKE_PAT\((\d+),(\d+),(\d+)\)',text):
            require('shake',pattern=int(match[1]))
            require('wait',duration_ms=400,interruptible=False)
            row['detail']='quake013: 400ms initial phase, then 72ms cycles; deterministic adaptation'
        elif text == '@FULLQUAKE_STOP':
            require('shake',pattern=0)
        elif match := re.fullmatch(r'@PSC_START\((\d+)\)',text):
            require('psc_start',index=int(match[1]))
        elif text == '@PSC_END':
            require('psc_end')
        elif text == 'CLOSE' or text.startswith(('@WIN_ANM_', '@幻想世界ウィンドウ', '@通常ウィンドウ')):
            require('window')
        elif text.startswith('FARCALL('):
            require('call',scene_file='seen6900')
        elif text.lower() == 'return':
            require('return')
        elif text.startswith('JUMP('):
            require('chapter',date='4月15日 · 第二章')
        elif 'SELMSG(' in text:
            require('choice')
        elif '@mes_sel(' in text:
            selected_options.append(int(re.search(r'@mes_sel\((\d+)',text)[1]))
            row['classification']='choice_option'
        elif text.startswith('IF(') or text.startswith('ELSEIF('):
            require('branch')
        elif text.startswith('GOTO '):
            require('goto')
        elif text.startswith('@') and '=' in text and not text.startswith('@日付データ'):
            # Prefix date components are retained metadata; persistent route flags
            # must have explicit assignments. Their value checks live in Rust.
            if any(e['kind']=='assign' for _,e in events):
                require('assign')
            elif any(e['kind']=='unsupported' and e.get('classification')=='nonvisual_metadata' for _,e in events):
                row['classification']='retained_metadata'
            else:
                errors.append(f'{file}:{line}: unclassified assignment')
        elif events:
            if any(e['kind']=='unsupported' and e.get('classification')!='nonvisual_metadata' for _,e in events):
                errors.append(f'{file}:{line}: unresolved active statement')
            row['classification']='retained_metadata' if all(e['kind']=='unsupported' for _,e in events) else 'mapped'
        elif not (text.startswith('#') or text in ['{','}',')','ELSE']):
            errors.append(f'{file}:{line}: active source line has no mapping')
        rows.append(row)

    # Later days call other entries of seen6900. Audit only Z00's natural
    # source range, while still rejecting injected events on inactive lines
    # inside that range.
    source_keys={(r['file'],r['line']) for r in rows}
    limits={file:max(r['line'] for r in rows if r['file']==file) for file in {r['file'] for r in rows}}
    def in_scope(event):
        source=event['source']
        return source['file'] in limits and source['line']<=limits[source['file']]
    actual = [s for s in score['steps'] if s['kind']=='message' and in_scope(s)]
    if len(message_ids)!=len(actual) or len(message_ids)!=299:
        errors.append(f'First chapter message coverage mismatch: source={len(message_ids)}, exported={len(actual)}')
    orphaned=[i for i,s in enumerate(score['steps']) if in_scope(s) and (s['source']['file'],s['source']['line']) not in source_keys]
    if orphaned:errors.append(f'Exported events outside natural first-chapter source scope: {orphaned}')
    counts=Counter(s['kind'] for s in score['steps'] if (s['source']['file'],s['source']['line']) in source_keys)
    return dict(evidence_mode='T',native_playthrough_verified=False,
                scope='seen0414 Z00 in full, including its seen6900 Z00 call until return',
                inputs={str(p.relative_to(BASE)):sha(p) for p in [SOURCE/'seen0414.ss',SOURCE/'seen6900.ss',SOURCE/'_CL_forCLANNAD.ss',SOURCE/'_CL_forCLANNAD.inc',SOURCE/'_system_adv.ss',BASE/'assets/direction/opening.json',BASE/'assets/story/opening.json']},
                source_line_count=len(rows),message_count=len(message_ids),event_counts=dict(counts),
                classification_counts=dict(Counter(r['classification'] for r in rows)),
                choice_text_ids=selected_options,scene_rows=scene_rows,source_ledger=rows,
                errors=errors,static_mapping_ok=not errors)


def markdown(report):
    lines=['# 第一章演出对照验收','',
           '范围：雪原序章（`seen6900 Z00`）及4月14日全日（`seen0414 Z00`），直到跳转4月15日。', '',
           '**本表是源码与导出演出数据的逐行静态核对（T），不等于原版自然播放（N）验收通过。** 原版采集与剩余问题见[观察账本](chapter-one-observations.md)。','',
           '## 可重复检查','',
           '```bash','python3 tools/audit_chapter_one.py --check','```','',
           f"当前：{report['source_line_count']}条有效源行，{report['message_count']}段台词，{sum(report['event_counts'].values())}条导出演出事件。完整逐行映射、输入SHA-256及诊断写入 `artifacts/chapter-one-audit.json`。",'',
           '工具直接读原脚本与导出JSON，不调用章节编译器。分别检查台词编号、背景与人物绑定、转场编号及毫秒数、配音编号及演员、异步配乐淡出、固定与可点击等待、完整日期宏和时间经过宏。分支各自保留源位置，不将不同路线拼接成一条实际游玩记录。','',
           '## 场景及合成顺序','',
           '每一行是原始脚本中的一次画面提交或复合过场；人物表情差分也单列，便于定位漏图或错图。`wipe=脚本编号/引擎编号`。','',
           '| 原脚本位置 | 原资源与时序 | 静态映射 |','|---|---|---|']
    for row in report['scene_rows']:
        lines.append(f"| `{row['file']}:{row['line']}` | {row['detail']} | 已核对 |")
    lines += ['', '## 核对边界','',
              '- 所有映射通过仅表示没有本工具所检查的漏项；不证明原引擎像素、实际输入优先级或音频设备时序。',
              '- wipe101使用确定性溶解；quake013使用原周期/幅度的确定性位移；窗口、日期底板与文字使用16:9重绘布局。这些是已声明适配。',
              '- 同曲再次MPLAY、文字等待、连点、快进、自动播放、暂停和存读档仍须分别保留原版自然路径或最小探针的运行证据。',
              '- 剧情分支和存档可达性另由现有Rust/Python测试验证；此表不把那些测试计为原版自然剧情观测。','']
    return '\n'.join(lines)


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check',action='store_true',help='Check the tracked table instead of rewriting it.')
    args=parser.parse_args()
    report=audit()
    out=BASE/'artifacts/chapter-one-audit.json'
    out.parent.mkdir(parents=True,exist_ok=True)
    out.write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
    table=BASE/'docs/chapter-one-audit.md'
    if not report['static_mapping_ok']:
        raise SystemExit('\n'.join(report['errors']))
    if args.check:
        if table.read_text()!=markdown(report):raise SystemExit('Stale chapter-one-audit.md; run without --check.')
    else:
        table.write_text(markdown(report))
    print(json.dumps({k:report[k] for k in ['source_line_count','message_count','event_counts','static_mapping_ok','native_playthrough_verified']},ensure_ascii=False,indent=2))


if __name__=='__main__':main()
