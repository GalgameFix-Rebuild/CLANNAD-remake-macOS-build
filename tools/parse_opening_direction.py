"""Compile the bounded original opening direction into an auditable event stream.

This deliberately supports only the requested seen0414/seen6900 opening and the
PSC command implementation it calls. Unknown statements are preserved with an
explicit classification instead of disappearing from the output.
"""
from __future__ import annotations

import ast
from collections import Counter
import hashlib
import json
from pathlib import Path
import re

BASE = Path(__file__).resolve().parents[1]
SOURCE = BASE / 'reference/original/scripts/source'
CONFIG = BASE / 'reference/original/config/Gameexe.ini'
OUTPUT = BASE / 'assets/direction/prologue.json'


def sha(path):
    with path.open('rb') as handle:
        return hashlib.file_digest(handle, 'sha256').hexdigest()


def uncomment(text):
    """Remove comments without changing line numbers, respecting quoted strings."""
    out, i, block, quote, line_start = [], 0, False, False, True
    while i < len(text):
        char = text[i]
        if block:
            if text.startswith('*/', i):
                out.extend('  '); i += 2; block = False
            else:
                out.append('\n' if char == '\n' else ' '); i += 1
                if char == '\n': line_start = True
            continue
        if not quote and text.startswith('/*', i):
            out.extend('  '); i += 2; block = True; continue
        if not quote and (text.startswith('//', i) or (line_start and char == ';')):
            end = text.find('\n', i)
            if end < 0:
                out.extend(' ' * (len(text)-i)); break
            out.extend(' ' * (end-i)); i = end; continue
        out.append(char)
        if char == '"' and (i == 0 or text[i-1] != '\\'):
            quote = not quote
        if char == '\n':
            line_start = True
        elif char not in ' \t\r':
            line_start = False
        i += 1
    if block or quote:
        raise ValueError('Unclosed comment or quoted string')
    return ''.join(out)


def source_ref(name, line):
    return {'file': name, 'line': line}


def cleaned_lines(name):
    raw = (SOURCE/name).read_text(encoding='utf-8-sig')
    cleaned = uncomment(raw)
    return [(i, line.strip()) for i, line in enumerate(cleaned.splitlines(), 1)]


def number(value):
    return int(value.strip(), 10)


def safe_condition(expression, psc_no):
    expression = expression.replace('$psc_no', str(psc_no))
    expression = expression.replace('||', ' or ').replace('&&', ' and ')
    tree = ast.parse(expression.strip(), mode='eval')
    def visit(node):
        if isinstance(node, ast.Expression): return visit(node.body)
        if isinstance(node, ast.Constant) and type(node.value) in (bool, int): return node.value
        if isinstance(node, ast.BoolOp):
            values = [bool(visit(v)) for v in node.values]
            return all(values) if isinstance(node.op, ast.And) else any(values)
        if isinstance(node, ast.Compare) and len(node.ops) == 1:
            left, right = visit(node.left), visit(node.comparators[0])
            if isinstance(node.ops[0], ast.Eq): return left == right
            if isinstance(node.ops[0], ast.NotEq): return left != right
        raise ValueError(f'Unsupported PSC condition: {ast.dump(node)}')
    return bool(visit(tree))


def function_tokens(name, command):
    text = uncomment((SOURCE/name).read_text(encoding='utf-8-sig'))
    found = re.search(r'command\s+\$'+re.escape(command)+r'\b[^{}]*\{', text, re.I)
    if not found: raise ValueError(f'{command}: command body not found')
    start, depth, end = found.end(), 1, found.end()
    while end < len(text) and depth:
        if text[end] == '{': depth += 1
        if text[end] == '}': depth -= 1
        end += 1
    if depth: raise ValueError('Unclosed PSC command')
    tokens = []
    for match in re.finditer(r'[{}]|[^{}\n]+', text[start:end-1]):
        token = match[0].strip()
        if token:
            line = text.count('\n', 0, start+match.start())+1
            tokens.append((line, token))
    return tokens


def matching_brace(tokens, start):
    if tokens[start][1] != '{': raise ValueError('Expected opening brace')
    depth = 1
    for i in range(start+1, len(tokens)):
        depth += (tokens[i][1] == '{')-(tokens[i][1] == '}')
        if depth == 0: return i
    raise ValueError('Unclosed block')


def select_statements(tokens, psc_no):
    """Select numeric IF/SWITCH branches without executing engine statements."""
    result, i = [], 0
    while i < len(tokens):
        line, text = tokens[i]
        if re.match(r'IF\s*\(', text, re.I):
            selected = False
            while True:
                line, head = tokens[i]
                if head.upper() == 'ELSE': condition = True
                else: condition = safe_condition(head[head.find('('):], psc_no)
                stop = matching_brace(tokens, i+1)
                if condition and not selected:
                    result.extend(select_statements(tokens[i+2:stop], psc_no))
                    selected = True
                i = stop+1
                if i >= len(tokens) or not re.match(r'ELSE(?:IF)?\b', tokens[i][1], re.I): break
            continue
        if re.match(r'SWITCH\s*\(', text, re.I):
            if text[text.find('('):].replace(' ', '') != '($psc_no)':
                raise ValueError(f'Unsupported switch: {text}')
            stop = matching_brace(tokens, i+1)
            body = tokens[i+2:stop]
            indices, depth = [], 0
            for j, (_, token) in enumerate(body):
                if depth == 0 and re.fullmatch(r'CASE\(\d+\)', token, re.I): indices.append(j)
                depth += (token == '{')-(token == '}')
            for start, finish in zip(indices, indices[1:]+[len(body)]):
                if number(re.search(r'\d+', body[start][1])[0]) == psc_no:
                    result.extend(select_statements(body[start+1:finish], psc_no))
            i = stop+1; continue
        if text.lower() == 'return':
            break
        if text in ('{', '}') or re.match(r'(?:ELSE|CASE)', text, re.I):
            raise ValueError(f'Unexpected control token: {text}')
        result.append((line, text)); i += 1
    return result


def psc_definition(index):
    name = 'seen9076.ss'
    statements = select_statements(function_tokens(name, 'psc_start'), index)
    operations, layers, unknown = [], {}, []
    for line, statement in statements:
        ref = source_ref(name, line)
        if statement.lower() == 'disp':
            operations.append({'kind': 'display_commit', 'source': ref}); continue
        match = re.fullmatch(r'front\.object\[\s*@OBJ_EF_BASE\s*\+\s*(\d+)\s*\]\.(.*)', statement)
        if not match:
            unknown.append({'command': statement, 'source': ref}); continue
        offset, command = number(match[1]), match[2].strip()
        layer = layers.setdefault(offset, {'object_offset': offset, 'object_number': 50+offset,
                                            'source_fields': {}})
        op = {'object_offset': offset, 'source': ref}
        if command == 'init':
            op['kind'] = 'object_reset'
        elif match := re.fullmatch(r'create\((\w+),\s*(\d+)\)', command):
            op.update(kind='object_create', resource=match[1], pattern=number(match[2]))
            layer.update(resource=match[1], initial_pattern=number(match[2]))
            layer['source_fields']['resource'] = ref
        elif match := re.fullmatch(r'load_gan\((\w+)\)', command):
            op.update(kind='load_gan', animation=match[1]); layer['animation'] = match[1]
            layer['source_fields']['animation'] = ref
        elif match := re.fullmatch(r'set_pos\(\s*(-?\d+)\s*,\s*(-?\d+)\s*\)', command):
            op.update(kind='position', x=number(match[1]), y=number(match[2]))
            layer['position'] = [op['x'], op['y']]; layer['source_fields']['position'] = ref
        elif match := re.fullmatch(r'blend\s*=\s*(\d+)', command):
            op.update(kind='blend', blend_id=number(match[1])); layer['blend_id'] = op['blend_id']
            layer['source_fields']['blend_id'] = ref
        elif match := re.fullmatch(r'start_gan\(\s*(\d+)\s*,\s*(\d+)\s*\)', command):
            op.update(kind='start_gan', set=number(match[1]), option=number(match[2]))
            layer.update(start_set=op['set'], start_option=op['option'])
            layer['source_fields']['start_gan'] = ref
        elif match := re.fullmatch(r'disp\s*=\s*(\d+)', command):
            op.update(kind='visibility', visible=bool(number(match[1]))); layer['visible'] = op['visible']
            layer['source_fields']['visible'] = ref
        else:
            unknown.append({'command': statement, 'source': ref}); continue
        operations.append(op)
    if unknown: raise ValueError(f'PSC {index}: unknown selected operations {unknown}')
    return {'index': index, 'source': source_ref(name, 58), 'start_all_parallel': True,
            'operations': operations,
            'reset_objects': [op['object_offset'] for op in operations if op['kind'] == 'object_reset'],
            'layers': [layer for layer in layers.values() if 'resource' in layer],
            'unresolved': []}


def psc_credits():
    """Read the original staff-label comment table, retaining its spelling."""
    records, active, collecting = {}, None, False
    for line, raw in enumerate((SOURCE/'seen9076.ss').read_text(encoding='utf-8-sig').splitlines(), 1):
        if re.match(r'command\s+\$psc_start', raw, re.I): break
        if match := re.match(r'(\d{2}):', raw):
            active, collecting = number(match[1]), False
        elif active is not None and (match := re.fullmatch(r'\[([^\]]+)\]', raw)):
            records[active] = {'heading': match[1], 'names': [], 'source': source_ref('seen9076.ss', line)}
            collecting = True
        elif collecting:
            if not raw.strip(): collecting = False
            else: records[active]['names'].append(raw.strip())
    for value in records.values(): value['names'] = '\n'.join(value['names'])
    return records


def transitions():
    result = {}
    for line, text in cleaned_lines('_system_adv.ss'):
        found = re.match(r'case\((\d+)\)\s+\$wipeNo\s*=\s*(\d+)\s+\$time\s*=\s*(\d+)(.*)', text, re.I)
        if not found: continue
        ident = number(found[1])
        result[str(ident)] = {'effect_id': ident, 'engine_wipe_id': number(found[2]),
                             'duration_ms': number(found[3]),
                             'options': {key: number(value) for key, value in
                                         re.findall(r'\$(speedMode|option\d+)\s*=\s*(-?\d+)', found[4])},
                             'source': source_ref('_system_adv.ss', line)}
    assert result['0']['duration_ms'] == 500
    assert result['4']['duration_ms'] == 2000
    return {key: result[key] for key in ['0', '4']}


def config_windows():
    windows = {}
    for line, text in enumerate(CONFIG.read_text(encoding='utf-8-sig').splitlines(), 1):
        match = re.match(r'#MWND\.(000|002)\.(OPEN|CLOSE)_ANIME_(TYPE|TIME)\s*=\s*(\d+)', text)
        if match:
            record = windows.setdefault(str(number(match[1])), {})
            key = match[2].lower()+'_animation_'+('mode' if match[3] == 'TYPE' else 'ms')
            record[key] = number(match[4])
            record[key+'_source'] = {'file': 'Gameexe.ini', 'line': line}
    return windows


class Compiler:
    def __init__(self):
        story = json.loads((BASE/'assets/story/prologue.json').read_text())
        self.messages = {(node['source']['scene'], node['source']['text_id']): node['id']
                         for node in story['nodes']}
        self.last_hill_text = max(ident for (scene, ident) in self.messages if scene == 'seen0414')
        self.steps, self.coverage = [], []
        self.background = None
        self.prepare_source = None
        self.effects = transitions()
        self.music = {}
        for filename in ['_CL_sys01.inc']:
            for line, statement in cleaned_lines(filename):
                match = re.match(r'#DEFINE\s+([@＠]\S+)\s+(BGM\w+)\s*$', statement, re.I)
                if match: self.music[match[1].replace('＠', '@')] = match[2]

    def emit(self, kind, filename, line, **fields):
        item = {'kind': kind, **fields, 'source': source_ref(filename, line)}
        self.steps.append(item)
        return item

    def unsupported(self, statement, filename, line, classification, reason):
        self.emit('unsupported', filename, line, command=statement,
                  classification=classification, reason=reason)

    def compile_scene(self, scene, label='00'):
        filename = scene+'.ss'
        entered = False
        for line, original in cleaned_lines(filename):
            if not original: continue
            marker = re.fullmatch(r'#Z(\d+)', original)
            if marker:
                if entered: break
                entered = number(marker[1]) == number(label)
                continue
            if not entered: continue
            statement = original.replace('＠', '@')
            if statement.startswith('#'): continue
            before = len(self.steps)
            category = 'resolved'
            if match := re.fullmatch(r'FARCALL\((\w+)\s*,\s*(\d+)\)', statement, re.I):
                self.emit('call', filename, line, scene_file=match[1], label=match[2])
                if (match[1], number(match[2])) != ('seen6900', 0):
                    raise ValueError('Call outside the explicitly supported opening')
                self.compile_scene(match[1], match[2])
            elif statement.lower() == 'return':
                self.emit('return', filename, line, scene_file=scene)
                self.coverage.append({'source': source_ref(filename, line), 'classification': 'resolved'})
                return
            elif match := re.match(r'@mes\(\s*(\d+)\s*,', statement, re.I):
                ident = number(match[1])
                if scene == 'seen0414' and ident > self.last_hill_text: break
                key = (scene, ident)
                if key not in self.messages: raise ValueError(f'Message outside scope: {key}')
                self.emit('message', filename, line, node_id=self.messages[key], text_id=ident,
                          scene_file=scene, wait_for_input='@RET' in statement.upper(),
                          opens_window=True)
                if scene == 'seen0414' and ident == self.last_hill_text:
                    self.coverage.append({'source': source_ref(filename, line), 'classification': 'resolved'})
                    return
            elif match := re.fullmatch(r'@HAIKEI\s*=\s*\((\w+)\)', statement, re.I):
                self.background, self.prepare_source = match[1].upper(), source_ref(filename, line)
                category = 'combined_into_scene'
            elif match := re.fullmatch(r'@(BC00|FG00)\(\s*(\d+)\s*\)', statement, re.I):
                effect = self.effects[str(number(match[2]))]
                self.emit('scene', filename, line, resource=self.background,
                          effect_id=effect['effect_id'], engine_wipe_id=effect['engine_wipe_id'],
                          duration_ms=effect['duration_ms'], wait=True, interruptible=True,
                          close_window=True, prepare_source=self.prepare_source,
                          transition_source=effect['source'], macro=match[1].upper())
            elif match := re.fullmatch(r'@MPLAY\(([^,)]+)(?:,\s*(\d+))?\)', statement, re.I):
                name = match[1].strip()
                resource = self.music.get(name, name if re.fullmatch(r'BGM\w+', name) else None)
                if resource is None: raise ValueError(f'Unresolved music macro {name}')
                self.emit('music', filename, line, resource=resource, fade_ms=number(match[2] or '0'),
                          macro_expression=name)
            elif match := re.fullmatch(r'@MFADE\(\s*(\d+)\s*\)', statement, re.I):
                self.emit('music_fade', filename, line, duration_ms=number(match[1]), wait=False)
            elif match := re.fullmatch(r'TIMEWAIT(_KEY)?\(\s*(\d+)\s*\)', statement, re.I):
                self.emit('wait', filename, line, duration_ms=number(match[2]),
                          interruptible=bool(match[1]))
            elif match := re.fullmatch(r'@KOE\(\s*(\d+)\s*,\s*(\d+)\s*\)', statement, re.I):
                code = number(match[1])
                self.emit('voice', filename, line, voice_id=f'{code:09d}',
                          clip_id=f'{code % 100000:03d}', actor_code=number(match[2]))
            elif match := re.fullmatch(r'@PSC_START\(\s*(\d+)\s*\)', statement, re.I):
                self.emit('psc_start', filename, line, index=number(match[1]))
            elif statement.upper() == '@PSC_END':
                self.emit('psc_end', filename, line)
            elif statement.upper() == 'CLOSE':
                self.emit('window', filename, line, show=False)
            elif statement in ('@幻想世界ウィンドウ()', '@通常ウィンドウ()'):
                fantasy = '幻想' in statement
                self.emit('window', filename, line, style='fantasy' if fantasy else 'normal',
                          window_id=2 if fantasy else 0)
            elif match := re.fullmatch(r'@WIN_ANM_(MOD|TIME)_SET\((\d+)\)', statement, re.I):
                self.emit('window', filename, line,
                          **{'animation_mode' if match[1].upper() == 'MOD' else 'animation_ms': number(match[2])})
            elif match := re.fullmatch(r'@WIN_ANM_(MOD|TIME)_RESET', statement, re.I):
                self.emit('window', filename, line,
                          **{'reset_mode' if match[1].upper() == 'MOD' else 'reset_time': True})
            elif match := re.fullmatch(r'@日付表示\s*=\s*@(しない|する)', statement):
                self.emit('assign', filename, line, variable='@日付表示',
                          value={'literal': int(match[1] == 'する')})
            elif (statement in ['@名前と呼称＿初期化', '@名前＿渚＿女の子', '@名前＿秋生＿男']
                  or re.match(r'@(編目|日付月|日付日|日付曜日)\s*=', statement)
                  or re.fullmatch(r'@日付データ\(\w+\)', statement)
                  or statement.startswith(('@SET_TITLE(', '@アチーブメント(', 'steam.set_achievement('))):
                category = 'nonvisual_metadata'
                self.unsupported(original, filename, line, category,
                                 'Name/date/title/achievement metadata retained; outside bounded visual playback.')
            else:
                category = 'unresolved_visual'
                self.unsupported(original, filename, line, category,
                                 'Unrecognised active statement; requires review before faithful playback.')
            self.coverage.append({'source': source_ref(filename, line), 'classification': category,
                                  'emitted_steps': len(self.steps)-before})

    def result(self):
        self.compile_scene('seen0414')
        messages = [step for step in self.steps if step['kind'] == 'message']
        assert len(messages) == len(self.messages)
        assert {step['node_id'] for step in messages} == set(self.messages.values())
        assert messages[0]['scene_file'] == 'seen6900'
        assert messages[-1]['text_id'] == self.last_hill_text
        credits = psc_credits()
        definitions = [{**psc_definition(i), 'credit': credits[i]} for i in range(7)]
        sources = ['seen0414.ss', 'seen6900.ss', 'seen9076.ss', '_CL_forCLANNAD.ss',
                   '_CL_forCLANNAD.inc', '_system_adv.ss', '_system_adv.inc',
                   '_system_language.inc', '_CL_sys01.inc', '_system_config.ss']
        return {'version': 1, 'scope': f'Original seen0414 Z00 calls seen6900 Z00, then continues through text {self.last_hill_text}.',
                'source_canvas': [1280, 960], 'entry_scene': 'seen0414', 'entry_label': '00',
                'steps': self.steps, 'psc_definitions': definitions,
                'psc_end_definition': {'reset_objects': [0, 1, 2, 3, 10, 11, 12, 13],
                                       'source': source_ref('seen9076.ss', 308)},
                'transitions': self.effects, 'window_defaults': config_windows(),
                'transition_speed': {'default': 'normal', 'normal_multiplier': 1,
                                     'high_multiplier': 0.5, 'disabled_duration_ms': 0,
                                     'source': source_ref('_system_adv.ss', 131),
                                     'default_source': source_ref('_system_config.ss', 738)},
                'coverage': {'message_count': len(messages), 'event_count': len(self.steps),
                             'by_kind': dict(Counter(step['kind'] for step in self.steps)),
                             'by_classification': dict(Counter(row['classification'] for row in self.coverage)),
                             'unresolved_visual': [step for step in self.steps if step.get('classification') == 'unresolved_visual'],
                             'active_source_lines': self.coverage},
                'sources': [{'file': name, 'sha256': sha(SOURCE/name)} for name in sources]+
                           [{'file': 'Gameexe.ini', 'sha256': sha(CONFIG)}],
                'limitations': ['Static bounded compiler, not a general Siglus interpreter.',
                                'Engine window-animation type IDs and unspecified default blend modes retain raw values.',
                                'Layer composition and animation playback must be validated in the Rust runtime.',
                                'Wipe duration assignments are authoritative; older inline comments have contradictory values.']}


def main():
    data = Compiler().result()
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(json.dumps(data, ensure_ascii=False, indent=2)+'\n', encoding='utf-8')
    print(json.dumps({key: value for key, value in data['coverage'].items()
                      if key != 'active_source_lines'}, ensure_ascii=False, indent=2))


if __name__ == '__main__':
    main()
