"""Catalogue every original source without executing the original game.

The raw source is scanned by a stateful lexer with balanced delimiter records.
The installed siglus-ssu CA/LA/SA/MA front end independently supplies expanded,
typed ASTs and command bindings. This is a static source model, not an interpreter.
Run with .build-deps/media-venv/bin/python tools/catalog_scripts.py.
"""
from __future__ import annotations

import argparse
from collections import Counter, defaultdict
from dataclasses import asdict, dataclass
import hashlib
from importlib.metadata import version
import json
from pathlib import Path
import re
import subprocess
import sys
import time

BASE = Path(__file__).resolve().parents[1]
SOURCE = BASE/'reference/original/scripts/source'
MODEL = BASE/'reference/model'
PREPROCESSOR = {'define', 'macro', 'command', 'property', 'replace', 'inc_start', 'inc_end',
                'include', 'if', 'ifdef', 'ifndef', 'else', 'endif', 'undef'}
CONTROL = {'if', 'elseif', 'else', 'switch', 'case', 'default', 'while', 'for',
           'return', 'goto', 'gosub', 'gosubstr', 'continue', 'break',
           'farcall', 'farjump', 'jump'}
ASSIGNMENTS = {'=', '+=', '-=', '*=', '/=', '%=', '&=', '|=', '^=', '<<=', '>>='}
MULTI_SYMBOLS = sorted(['>>>=', '>>>', '<<=', '>>=', '==', '!=', '>=', '<=', '&&', '||',
                        '+=', '-=', '*=', '/=', '%=', '&=', '|=', '^=', '<<', '>>', '->'], key=len, reverse=True)


def canonical(value):
    return value.replace('＠', '@').lower()


def digest(path):
    with path.open('rb') as handle:
        return hashlib.file_digest(handle, 'sha256').hexdigest()


def write_json(path, data, pretty=False):
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_suffix(path.suffix+'.tmp')
    with temporary.open('w', encoding='utf-8') as handle:
        handle.write(json.dumps(data, ensure_ascii=False, indent=2 if pretty else None,
                                separators=None if pretty else (',', ':')))
        handle.write('\n')
    temporary.replace(path)


@dataclass(slots=True)
class Token:
    kind: str
    value: str
    start: int
    end: int
    line: int
    column: int
    end_line: int
    end_column: int

    def source(self):
        return {'line': self.line, 'column': self.column,
                'end_line': self.end_line, 'end_column': self.end_column}


def lex(text):
    tokens, comments, diagnostics = [], [], []
    i, line, column, only_space = 0, 1, 0, True
    symbols = set('()[]{}.,:=+-*/%&|^!<>?;')
    while i < len(text):
        char = text[i]
        if char in ' \t\r\ufeff':
            i += 1; column += 1; continue
        if char == '\n':
            tokens.append(Token('newline', '\n', i, i+1, line, column, line+1, 0))
            i += 1; line += 1; column = 0; only_space = True; continue
        start, start_line, start_column = i, line, column
        kind = 'symbol'
        if text.startswith('//', i) or (char == ';' and only_space):
            end = text.find('\n', i)
            i = len(text) if end < 0 else end
            column += i-start
            comments.append({'kind': 'line', 'line': start_line, 'column': start_column,
                             'end_line': line, 'start': start, 'end': i})
            continue
        if text.startswith('/*', i):
            end = text.find('*/', i+2)
            if end < 0:
                end = len(text)-2
                diagnostics.append({'code': 'UNCLOSED_BLOCK_COMMENT', 'severity': 'error', 'line': line})
            i = min(end+2, len(text))
            segment = text[start:i]
            count = segment.count('\n')
            if count:
                line += count; column = len(segment.rsplit('\n', 1)[1]); only_space = True
            else: column += len(segment)
            comments.append({'kind': 'block', 'line': start_line, 'column': start_column,
                             'end_line': line, 'start': start, 'end': i})
            continue
        if char in ('"', "'"):
            kind, quote = ('string' if char == '"' else 'character'), char
            i += 1; column += 1
            while i < len(text):
                current = text[i]
                if current == '\\' and i+1 < len(text):
                    i += 2; column += 2; continue
                i += 1
                if current == '\n':
                    line += 1; column = 0
                    diagnostics.append({'code': 'NEWLINE_IN_QUOTED_TOKEN', 'severity': 'warning', 'line': start_line})
                else: column += 1
                if current == quote: break
            else:
                diagnostics.append({'code': 'UNCLOSED_QUOTED_TOKEN', 'severity': 'error', 'line': start_line})
        elif char.isdigit():
            kind = 'number'
            i += 1
            while i < len(text) and (text[i].isalnum() or text[i] == '_'): i += 1
            column += i-start
        else:
            multi = next((symbol for symbol in MULTI_SYMBOLS if text.startswith(symbol, i)), None)
            if multi:
                i += len(multi); column += len(multi)
            elif char in symbols:
                i += 1; column += 1
            else:
                kind = 'word'; i += 1
                macro_prefix_only = char in '@＠'
                while i < len(text) and not text[i].isspace() and text[i] not in symbols and text[i] not in '\"\'':
                    # Macros are concatenated without whitespace: @CC@mes(...).
                    # Preserve a leading @@/＠＠ prefix used by actual macro
                    # names, but a new @ after name characters begins a token.
                    if text[i] in '@＠':
                        if not macro_prefix_only: break
                    else:
                        macro_prefix_only = False
                    i += 1
                column += i-start
        only_space = False
        tokens.append(Token(kind, text[start:i], start, i, start_line, start_column, line, column))
    return tokens, comments, diagnostics


def delimiters(tokens):
    stack, pairs, diagnostics = [], {}, []
    opening, closing = {'(': ')', '[': ']', '{': '}'}, {')': '(', ']': '[', '}': '{'}
    for i, token in enumerate(tokens):
        if token.kind != 'symbol': continue
        value = token.value
        if value in opening:
            stack.append(i)
        elif value in closing:
            if stack and tokens[stack[-1]].value == closing[value]:
                start = stack.pop(); pairs[start] = i; pairs[i] = start
            else:
                diagnostics.append({'code': 'RAW_UNMATCHED_CLOSE', 'severity': 'warning',
                                    'line': token.line, 'token': value,
                                    'boundary': 'Raw macros may introduce or consume delimiters during expansion.'})
    for index in stack:
        diagnostics.append({'code': 'RAW_UNMATCHED_OPEN', 'severity': 'warning',
                            'line': tokens[index].line, 'token': tokens[index].value,
                            'boundary': 'Raw macros may introduce or consume delimiters during expansion.'})
    return pairs, diagnostics


def literal(text):
    text = text.strip()
    if re.fullmatch(r'-?\d+', text): return int(text, 10)
    if re.fullmatch(r'0[xX][0-9a-fA-F]+', text): return int(text, 16)
    if re.fullmatch(r'0[bB][01]+', text): return int(text, 2)
    if len(text) >= 2 and text[0] == text[-1] == '"':
        return text[1:-1].replace('\\"', '"').replace('\\n', '\n').replace('\\\\', '\\')
    if re.fullmatch(r'[A-Za-z_][A-Za-z_0-9]*|#[A-Za-z_][A-Za-z_0-9]*', text): return text
    return None


def arguments(tokens, pairs, index, text):
    end = pairs.get(index)
    if end is None: return None
    result, start, depth = [], tokens[index].end, []
    for token in tokens[index+1:end]:
        if token.kind != 'symbol': continue
        if token.value in '([{': depth.append(token.value)
        elif token.value in ')]}' and depth: depth.pop()
        elif token.value == ',' and not depth:
            result.append(text[start:token.start].strip()); start = token.end
    tail = text[start:tokens[end].start].strip()
    if tail or result: result.append(tail)
    return result


def raw_model(text, filename, global_definitions, image_names):
    tokens, comments, diagnostics = lex(text)
    tokens = [token for token in tokens if token.kind != 'newline']
    pairs, issues = delimiters(tokens); diagnostics.extend(issues)
    lines = text.splitlines()
    directives, labels, definitions, calls, controls, blocks, resources = [], [], [], [], [], [], []
    declarations = set()
    directive_token_indices = set()
    for i, token in enumerate(tokens):
        value = canonical(token.value)
        at_line_start = token.column == len(lines[token.line-1])-len(lines[token.line-1].lstrip())
        if token.kind == 'word' and value.startswith('#') and at_line_start:
            name = value[1:]
            if name in PREPROCESSOR:
                row = {'name': name, 'source': token.source(), 'raw': lines[token.line-1].strip()}
                directives.append(row); directive_token_indices.add(i)
                if name in ('define', 'macro', 'command', 'property', 'replace') and i+1 < len(tokens):
                    ident = tokens[i+1]
                    declarations.add(i+1)
                    parameters = None
                    param_i = i+2
                    if param_i < len(tokens) and tokens[param_i].value == '=': param_i += 1
                    if param_i < len(tokens) and tokens[param_i].value == '(':
                        parameters = arguments(tokens, pairs, param_i, text)
                    definitions.append({'kind': name, 'name': ident.value, 'canonical_name': canonical(ident.value),
                                        'parameters_raw': parameters, 'source': ident.source(),
                                        'header': lines[token.line-1].strip()})
            else:
                normalized = '#z'+str(int(name[1:])) if re.fullmatch(r'z\d+', name) else '#'+name
                labels.append({'name': token.value, 'canonical_name': normalized,
                               'kind': 'z_label' if re.fullmatch(r'z\d+', name) else 'label',
                               'line': token.line, 'column': token.column})
        if token.kind == 'word' and value == 'command' and i+1 < len(tokens):
            ident = tokens[i+1]; declarations.add(i+1)
            parameter_i = i+2
            parameters = arguments(tokens, pairs, parameter_i, text) if parameter_i < len(tokens) and tokens[parameter_i].value == '(' else []
            last = pairs.get(parameter_i, i+1)
            body_i = last+1
            while body_i < len(tokens) and tokens[body_i].value not in ('{', ';') and tokens[body_i].line <= tokens[last].line+3:
                body_i += 1
            body_end = pairs.get(body_i)
            definitions.append({'kind': 'command', 'name': ident.value, 'canonical_name': canonical(ident.value),
                                'parameters_raw': parameters, 'source': ident.source(),
                                'end_line': tokens[body_end].end_line if body_end else ident.end_line,
                                'body_start': tokens[body_i].start if body_end else None,
                                'body_end': tokens[body_end].end if body_end else None})
    for i, label in enumerate(labels):
        label['end_line'] = labels[i+1]['line']-1 if i+1 < len(labels) else len(lines)
    # Macro replacements may span multiple lines until the next directive.
    for definition in definitions:
        if 'end_line' not in definition:
            following = [row['source']['line'] for row in directives if row['source']['line'] > definition['source']['line']]
            definition['end_line'] = min(following)-1 if following else len(lines)
            definition['body_raw'] = '\n'.join(lines[definition['source']['line']-1:definition['end_line']])
    def scope_at(line):
        owner = next((d for d in reversed(definitions) if d['source']['line'] <= line <= d['end_line']), None)
        if owner:
            return f"{owner['kind']}:{filename}:{owner['canonical_name']}"
        label = next((label for label in reversed(labels) if label['line'] <= line), None)
        return f"label:{filename}:{label['canonical_name']}" if label else f'file:{filename}'
    for i, token in enumerate(tokens):
        value = canonical(token.value)
        if token.value == '{' and i in pairs:
            end = tokens[pairs[i]]
            before = i-1
            while before >= 0 and tokens[before].line == token.line and tokens[before].value not in ('{', '}', ';'):
                before -= 1
            header_start = tokens[before+1].start if before+1 < i else token.start
            blocks.append({'start_line': token.line, 'end_line': end.line,
                           'start_offset': token.start, 'end_offset': end.end,
                           'header_raw': text[header_start:token.start].strip(),
                           'scope': scope_at(token.line)})
        if token.kind not in ('word', 'string'): continue
        resource_name = token.value.strip('"').lower()
        if resource_name in image_names:
            resources.append({'kind': 'image', 'resource': image_names[resource_name], 'source': token.source(),
                              'scope': scope_at(token.line)})
        is_call = i+1 < len(tokens) and tokens[i+1].value == '(' and i+1 in pairs
        if token.kind == 'word' and value.lstrip('@') in CONTROL:
            record = {'kind': value.lstrip('@'), 'source': token.source(), 'scope': scope_at(token.line),
                      'macro_prefix': token.value[:len(token.value)-len(token.value.lstrip('@＠'))],
                      'arguments_raw': arguments(tokens, pairs, i+1, text) if is_call else None}
            if not is_call and i+1 < len(tokens) and tokens[i+1].line == token.line:
                record['following_token'] = tokens[i+1].value
            controls.append(record)
        if i in declarations or i in directive_token_indices: continue
        if is_call:
            start = i
            while start >= 2 and tokens[start-1].value == '.':
                candidate = start-2
                if tokens[candidate].value == ']' and candidate in pairs:
                    candidate = pairs[candidate]-1
                if candidate < 0 or tokens[candidate].kind != 'word': break
                start = candidate
            callee = text[tokens[start].start:token.end]
            args = arguments(tokens, pairs, i+1, text)
            tail_index = pairs[i+1]+1
            trailing_label = (tokens[tail_index].value if tail_index < len(tokens)
                              and tokens[tail_index].line == tokens[pairs[i+1]].line
                              and tokens[tail_index].value.startswith('#') else None)
            calls.append({'callee': callee, 'canonical_callee': canonical(re.sub(r'\s+', '', callee)),
                          'kind': 'control' if value in CONTROL else 'lexical_call',
                          'arguments_raw': args, 'trailing_label': trailing_label,
                          'source': token.source(), 'scope': scope_at(token.line)})
        elif token.kind == 'word':
            replacement = value
            if i+1 < len(tokens) and value+tokens[i+1].value in global_definitions:
                replacement = value+tokens[i+1].value
            if replacement in global_definitions:
                calls.append({'callee': token.value, 'canonical_callee': replacement,
                              'kind': 'lexical_expansion_reference', 'arguments_raw': None,
                              'source': token.source(), 'scope': scope_at(token.line)})
    for call in calls:
        name = canonical(call['callee']).lstrip('@')
        args = call['arguments_raw'] or []
        if name in ('mes', 'mes_sel', 'mes_str') and args:
            resources.append({'kind': 'text', 'text_id': literal(args[0]), 'expression': args[0],
                              'source': call['source'], 'scope': call['scope']})
        elif name == 'koe' and args:
            resources.append({'kind': 'voice', 'voice_id': literal(args[0]), 'expression': args[0],
                              'source': call['source'], 'scope': call['scope']})
    active_blocks = []
    for block in blocks:
        while active_blocks and block['start_offset'] >= active_blocks[-1]['end_offset']:
            active_blocks.pop()
        block['id'] = f"block:{filename}:{block['start_offset']}"
        block['parent_block'] = active_blocks[-1]['id'] if active_blocks else None
        active_blocks.append(block)
    return {'definitions': definitions, 'labels': labels, 'blocks': blocks,
            'calls': calls, 'control_flow_tokens': controls, 'resource_references': resources,
            'directives': directives, 'comments': comments,
            'lexical_token_count': len(tokens), 'diagnostics': diagnostics}, scope_at


def compact(value):
    if isinstance(value, dict):
        return {str(key): compact(item) for key, item in value.items()
                if item is not None and item != [] and item != {}}
    if isinstance(value, (list, tuple)): return [compact(item) for item in value]
    return value


def walk(value, path='root'):
    pending = [(value, path)]
    while pending:
        item, at = pending.pop()
        if isinstance(item, dict):
            yield item, at
            pending.extend((child, f'{at}.{key}') for key, child in reversed(list(item.items()))
                           if isinstance(child, (dict, list)))
        elif isinstance(item, list):
            pending.extend((child, f'{at}[{i}]') for i, child in reversed(list(enumerate(item)))
                           if isinstance(child, (dict, list)))


def compiler_literal(node, lad, C):
    if not isinstance(node, dict): return None
    if node.get('opr') is not None or node.get('exp_1') is not None or node.get('exp_2') is not None:
        return None
    atom = node.get('atom')
    if atom:
        if atom['type'] == C.LA_T['VAL_INT']: return atom['opt']
        if atom['type'] == C.LA_T['VAL_STR']: return lad['str_list'][atom['opt']]
        if atom['type'] == C.LA_T['Z_LABEL']: return '#z'+str(atom['opt'])
        if atom['type'] == C.LA_T['LABEL']: return '#'+lad['label_list'][atom['opt']]['name']
        return None
    for key in ['exp', 'smp_exp', 'Literal']:
        if isinstance(node.get(key), dict): return compiler_literal(node[key], lad, C)
    return None


def index_ast_structure(root, lad, project, filename, scope_at):
    """Index actual parser nodes, including branches and compiler-native jumps.

    The complete condition expressions and parent/child relationships remain in
    expanded_ast/syntax_ast; ast_path points back to the authoritative structure.
    """
    from siglus_ssu import const as C
    spans = lad.get('atom_span_list', [])
    def source_for(node):
        atom = next((part['atom'] for part, _ in walk(node) if isinstance(part.get('atom'), dict)), {})
        atom_id = atom.get('id', -1)
        source = dict(spans[atom_id]) if 0 <= atom_id < len(spans) else {'line': node.get('node_line')}
        source_id = source.get('source_id', 0)
        source['file'] = Path(project.source_files[source_id][0]).name if source_id in project.source_files else filename
        return source
    types = {C.NT_S_IF: ('if', 'If'), C.NT_S_FOR: ('for', 'For'), C.NT_S_WHILE: ('while', 'While'),
             C.NT_S_SWITCH: ('switch', 'Switch'), C.NT_S_GOTO: ('goto', 'Goto'),
             C.NT_SMP_GOTO: ('goto', 'Goto'),
             C.NT_S_RETURN: ('return', 'Return'), C.NT_S_CONTINUE: ('continue', 'Continue'),
             C.NT_S_BREAK: ('break', 'Break')}
    controls, jumps = [], []
    for node, path in walk(root):
        matching = types.get(node.get('node_type'))
        if matching and isinstance(node.get(matching[1]), dict):
            kind, key = matching
            target = node[key]
            line = node.get('node_line') or source_for(target).get('line', 1)
            row = {'kind': kind, 'line': line, 'source': source_for(target),
                   'scope': scope_at(line), 'node_type': node['node_type'], 'ast_path': path+'.'+key}
            if key == 'Goto':
                row['kind'] = {C.NT_GOTO_GOTO: 'goto', C.NT_GOTO_GOSUB: 'gosub',
                               C.NT_GOTO_GOSUBSTR: 'gosubstr'}.get(target.get('node_type'), 'unknown_jump')
                row['target_literal'] = compiler_literal(target.get('label') or target.get('z_label'), lad, C)
                row['call_argument_literals'] = [compiler_literal(arg.get('exp'), lad, C)
                                                for arg in (target.get('arg_list') or {}).get('arg', [])]
                jumps.append({'callee': row['kind'], 'argument_literals': [row['target_literal']],
                              'expanded_line': line, 'source': row['source'], 'scope': row['scope'],
                              'ast_path': row['ast_path']})
            controls.append(row)
        # IF.sub entries and SWITCH.case entries are not sentence nodes.
        for key in ('If', 'Case', 'Default'):
            marker = node.get(key)
            if not isinstance(marker, dict) or not isinstance(marker.get('atom'), dict): continue
            atom_type = marker['atom'].get('type')
            kind = {C.LA_T.get('IF'): 'if_branch', C.LA_T.get('ELSEIF'): 'elseif',
                    C.LA_T.get('ELSE'): 'else', C.LA_T.get('CASE'): 'case',
                    C.LA_T.get('DEFAULT'): 'default'}.get(atom_type)
            if kind:
                source = source_for(marker)
                line = marker.get('node_line') or source.get('line', 1)
                controls.append({'kind': kind, 'line': line, 'source': source,
                                 'scope': scope_at(line), 'ast_path': path,
                                 'value_literal': compiler_literal(node.get('value'), lad, C)})
    return controls, jumps


def syntax_fallback(result, project, filename, scope_at):
    """Retain the whole SA tree if a later typed binding rejects an API.

    Unbound elements include variable reads as well as potential commands. Their
    exact syntax and source are retained without guessing their engine semantics.
    """
    from siglus_ssu.SA import SA
    from siglus_ssu.lsp import copy_ia_data
    from siglus_ssu import const as C
    if not result.lad: return {}
    sa = SA(copy_ia_data(project.iad), result.lad)
    ok, sad = sa.analize()
    if not ok: return {'syntax_fallback_status': 'failed', 'syntax_fallback_error': compact(sa.last)}
    lad = result.lad
    unbound = []
    spans = lad.get('atom_span_list', [])
    for node, path in walk(sad['root']):
        if not isinstance(node.get('element'), list): continue
        chain = []
        for index, element in enumerate(node['element']):
            atom = (element.get('name') or {}).get('atom')
            if not atom: continue
            name = lad['unknown_list'][atom['opt']] if atom['type'] == C.LA_T['UNKNOWN'] else None
            atom_id = atom.get('id', -1)
            span = dict(spans[atom_id]) if 0 <= atom_id < len(spans) else {'line': element.get('node_line')}
            source_id = span.get('source_id', 0)
            span['file'] = Path(project.source_files[source_id][0]).name if source_id in project.source_files else filename
            chain.append(name or str(atom))
            arg_list = element.get('arg_list') or {}
            unbound.append({'qualified_syntax': '.'.join(chain), 'source': span,
                            'expanded_line': element.get('node_line'), 'ast_path': f'{path}.element[{index}]',
                            'parenthesized_call_syntax': bool(arg_list.get('open_p')),
                            'argument_literals': [compiler_literal(arg.get('exp'), lad, C) for arg in arg_list.get('arg', [])],
                            'binding_status': 'unavailable',
                            'boundary': 'MA failed for this document; this syntactic element may be a property read or command. No API semantics inferred.'})
    controls, jumps = index_ast_structure(sad['root'], lad, project, filename, scope_at)
    return {'status': 'syntax_ast_unbound', 'syntax_fallback_status': 'complete',
            'syntax_ast': compact(sad['root']), 'unbound_elements': unbound,
            'control_flow': controls, 'local_jumps': jumps,
            'string_table': lad['str_list'], 'label_table': lad['label_list'],
            'z_label_table': sad['z_label_list'], 'atom_source_map': spans}


def compiler_model(filename, text, project, scope_at):
    from siglus_ssu import const as C
    from siglus_ssu.lsp import analyze_document
    from dataclasses import asdict
    result = analyze_document(str(SOURCE/filename), text, project, run_bs=False)
    diagnostics = [asdict(item) for item in result.diagnostics]
    symbols = [asdict(item) for item in result.document_symbols]
    for symbol in symbols:
        symbol['path'] = Path(symbol['path']).name if symbol['path'] else filename
    data = {'front_end': 'siglus-ssu CA/LA/SA/MA, run_bs=False',
            'const_profile': C.CONST_PROFILE,
            'status': 'typed_ast' if result.mad else ('preprocessor_definitions' if filename.endswith('.inc') else 'failed'),
            'diagnostics': diagnostics, 'symbols': symbols, 'calls': [], 'control_flow': [],
            'replacement_uses': result.replace_uses, 'directive_tokens': result.directive_tokens}
    if filename.endswith('.inc'):
        data['preprocessor_data'] = compact(project.inc_iad2_by_path.get(str((SOURCE/filename).resolve()), {}))
    if not result.mad:
        if not filename.endswith('.inc'):
            data.update(syntax_fallback(result, project, filename, scope_at))
            # Probe only definitions actually present in another shipped table.
            # Isolate profile changes: the primary project stays on profile 0.
            unknown = next((re.search(r'ELEMENT_UNKNOWN \(([^()]+)\)', row['message'])
                            for row in diagnostics if 'ELEMENT_UNKNOWN (' in row['message']), None)
            if unknown and '.' in unknown[1]:
                parent, name = unknown[1].rsplit('.', 1)
                candidates = [profile for profile, definitions in C._SYSTEM_ELEMENT_DEFS_PROFILES.items()
                              if profile != C.CONST_PROFILE and any(item[1] == parent and item[3] == name for item in definitions)]
                if candidates:
                    probe = subprocess.run([sys.executable, __file__, '--probe-profile', str(candidates[0]),
                                            '--probe-file', filename], capture_output=True, text=True, check=True)
                    data['profile_compatibility_probe'] = {'unknown_element': unknown[1],
                        'profiles_declaring_exact_element': candidates, 'probe': json.loads(probe.stdout),
                        'boundary': 'A successful alternate table binds this source statically; it does not identify the original engine profile or prove runtime behavior.'}
        return data
    lad, mad = result.lad, result.mad
    spans = lad.get('atom_span_list', [])
    for node, path in walk(mad['root']):
        if 'sentense_list' in node: continue
        if node.get('element_type') == C.ET_COMMAND and node.get('_elm_chain'):
            atom = (node.get('name') or {}).get('atom') or {}
            atom_id = atom.get('id', -1)
            source = dict(spans[atom_id]) if 0 <= atom_id < len(spans) else {'line': node.get('node_line')}
            source_id = source.get('source_id', 0)
            if source_id in project.source_files:
                source['file'] = Path(project.source_files[source_id][0]).name
            else: source['file'] = filename
            args = (node.get('arg_list') or {}).get('arg', [])
            binding = mad.get('bindings', {}).get(atom_id)
            data['calls'].append({'callee': '.'.join(node['_elm_chain']),
                                  'expanded_line': node.get('node_line'), 'source': source,
                                  'scope': scope_at(node.get('node_line', 1)),
                                  'argument_literals': [compiler_literal(arg.get('exp'), lad, C) for arg in args],
                                  'argument_forms': [arg.get('node_form') for arg in args],
                                  'binding': list(binding) if binding else None,
                                  'element_code': node.get('element_code'),
                                  'parent_form': node.get('element_parent_form'), 'ast_path': path})
    data['control_flow'], data['local_jumps'] = index_ast_structure(mad['root'], lad, project, filename, scope_at)
    data['expanded_ast'] = compact(mad['root'])
    data['string_table'] = lad['str_list']
    data['label_table'] = lad['label_list']
    data['z_label_table'] = mad['z_label_list']
    data['atom_source_map'] = spans
    data['bindings'] = compact(mad.get('bindings', {}))
    return data


def check_target(callee, arguments_, filename, labels_by_file, scene_names):
    name = canonical(callee).lstrip('@')
    if name not in ('farcall', 'farjump', 'jump', 'goto', 'gosub', 'gosubstr'): return None
    record = {'callee': callee, 'arguments': arguments_, 'source_file': filename}
    if name in ('farcall', 'farjump', 'jump'):
        target_scene = arguments_[0] if arguments_ else None
        label = arguments_[1] if len(arguments_) > 1 else 0
        if not isinstance(target_scene, str) or not re.fullmatch(r'[A-Za-z_][A-Za-z_0-9]*', target_scene):
            return {**record, 'status': 'dynamic_scene', 'reason': 'Scene expression requires execution.'}
        target_file = scene_names.get(canonical(target_scene))
        if not target_file:
            return {**record, 'status': 'dangling_scene', 'target_scene': target_scene}
        record['target_file'] = target_file
        if isinstance(label, int): label = '#z'+str(label)
        if not isinstance(label, str) or not label.startswith('#'):
            return {**record, 'status': 'dynamic_label', 'reason': 'Label expression requires execution.'}
    else:
        target_file = filename
        label = arguments_[0] if arguments_ else None
        if not isinstance(label, str) or not label.startswith('#'):
            return {**record, 'status': 'dynamic_label', 'reason': 'Local jump label requires execution.'}
    label = canonical(label)
    if re.fullmatch(r'#z\d+', label): label = '#z'+str(int(label[2:]))
    record.update(target_file=target_file, target_label=label)
    record['status'] = 'resolved' if label in labels_by_file.get(target_file, set()) else 'dangling_label'
    return record


def self_test():
    text = '; FARCALL(fake,0)\n/* IF(1){\n@mes(2)\n} */\n#Z00\ncommand $foo(property $x:int){\nif($x){print("not // comment { }")}\nFARCALL(seen6900,00)\nGOTO #DONE\n}\n#DONE\nreturn\n'
    model, _ = raw_model(text, 'test.ss', {}, {})
    assert [x['name'] for x in model['labels']] == ['#Z00', '#DONE']
    assert len([x for x in model['calls'] if canonical(x['callee']) == 'farcall']) == 1
    assert len(model['blocks']) == 2
    assert model['definitions'][0]['parameters_raw'] == ['property $x:int']
    assert not model['diagnostics']
    assert check_target('FARCALL', ['seen6900', 0], 'a.ss', {'seen6900.ss': {'#z0'}}, {'seen6900': 'seen6900.ss'})['status'] == 'resolved'
    assert check_target('FARCALL', [None, 0], 'a.ss', {}, {})['status'] == 'dynamic_scene'
    quoted = '/* FOO(fake) */\n@mes(0042, 0, "text // /* ( fake() */")\n; FAKE(1)\n'
    scanned, _ = raw_model(quoted, 'quoted.ss', {}, {})
    assert [row['callee'] for row in scanned['calls']] == ['@mes']
    assert scanned['resource_references'][0]['text_id'] == 42
    bad, _ = raw_model('IF(1){\n@mes(1)\n', 'bad.ss', {}, {})
    assert any(row['code'] == 'RAW_UNMATCHED_OPEN' for row in bad['diagnostics'])
    assert check_target('GOTO', ['#MISSING'], 'a.ss', {'a.ss': {'#z0'}}, {})['status'] == 'dangling_label'
    assert check_target('FARJUMP', ['missing', 0], 'a.ss', {}, {})['status'] == 'dangling_scene'
    gosub, _ = raw_model('GOSUB(L[1], L[2]) #TARGET\n', 'gosub.ss', {}, {})
    assert gosub['calls'][0]['arguments_raw'] == ['L[1]', 'L[2]']
    assert gosub['calls'][0]['trailing_label'] == '#TARGET'
    adjacent, _ = raw_model('@CC@mes(0042, , text)@RET\n＠CC＠mes(0043, , text)\n@@SIZE(20)\n',
                            'adjacent.ss', {'@cc': [], '@ret': []}, {})
    messages = [row for row in adjacent['calls'] if row['canonical_callee'] == '@mes']
    assert [literal(row['arguments_raw'][0]) for row in messages] == [42, 43]
    assert messages[0]['source']['column'] == 3 and messages[1]['source']['column'] == 3
    assert any(row['canonical_callee'] == '@@size' for row in adjacent['calls'])
    quoted_macros, _ = raw_model('print("@CC@mes(123, x, y)")\n', 'quoted_macro.ss', {}, {})
    assert [row['canonical_callee'] for row in quoted_macros['calls']] == ['print']
    parameters, _ = raw_model('#macro @KOE2(@Koe,@Cha) FARCALL(seen9600,01,@Koe,@Cha)\n',
                              'parameter.inc', {'@koe': []}, {})
    koe_mentions = [row for row in parameters['calls'] if row['canonical_callee'] == '@koe']
    assert len(koe_mentions) == 2
    assert all(row['kind'] == 'lexical_expansion_reference' and row['arguments_raw'] is None for row in koe_mentions)
    print('Stateful lexer/delimiter and reference self-tests passed.', flush=True)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--self-test', action='store_true')
    parser.add_argument('--reuse-frontend', action='store_true', help='Reuse ASTs only after validating every source hash against the completed catalog.')
    parser.add_argument('--compiler-compat', action='store_true', help='After preserving the primary audit, add the separately evidenced two-name compatibility frontend.')
    parser.add_argument('--probe-profile', type=int)
    parser.add_argument('--probe-file')
    args = parser.parse_args()
    if args.self_test: self_test(); return
    sys.setrecursionlimit(10000)
    try:
        from siglus_ssu.lsp import _build_project_context
        from siglus_ssu import const as C
    except ImportError as error:
        raise SystemExit('Run with .build-deps/media-venv/bin/python; siglus-ssu is required.') from error
    started = time.monotonic()
    files = sorted([*SOURCE.glob('*.ss'), *SOURCE.glob('*.inc')])
    if args.probe_profile is not None:
        from siglus_ssu.lsp import analyze_document
        C.set_profile(args.probe_profile)
        project = _build_project_context(str(SOURCE.resolve()), {})
        path = SOURCE/args.probe_file
        if path not in files: raise ValueError('Probe file must be an existing source file.')
        result = analyze_document(str(path), path.read_text(encoding='utf-8-sig'), project, run_bs=False)
        print(json.dumps({'const_profile': C.CONST_PROFILE, 'typed_ast': bool(result.mad),
                          'diagnostics': [asdict(row) for row in result.diagnostics]}, ensure_ascii=False))
        return
    if args.reuse_frontend:
        previous_catalog = json.loads((MODEL/'script-catalog.json').read_text(encoding='utf-8'))
        previous_files = {row['file']: row for row in previous_catalog['files']}
        if set(previous_files) != {path.name for path in files} or any(previous_files[path.name]['sha256'] != digest(path) for path in files):
            raise RuntimeError('Source hashes changed; refuse cached frontend reuse.')
        if previous_catalog['compiler_version'] != version('siglus-ssu'):
            raise RuntimeError('Compiler version changed; refuse cached frontend reuse.')
        if previous_catalog.get('const_profile', 0) != C.CONST_PROFILE:
            raise RuntimeError('Const profile changed; refuse cached frontend reuse.')
    project = _build_project_context(str(SOURCE.resolve()), {})
    if project.build_error:
        raise RuntimeError(f'Global include parse failed: {project.build_error}')
    global_defs = {canonical(name): [asdict(item) for item in items] for name, items in project.definitions.items()}
    images = {p.stem.lower(): p.stem for p in (BASE.parent/'【官方中文】CLANNAD/g00').glob('*.g00')}
    if not images:
        images = {p.name.lower(): p.name for p in (BASE/'reference/original/images').iterdir() if p.is_dir()}
    summaries, labels_by_file, scene_names, definitions_by_name = [], {}, {}, defaultdict(list)
    all_references, edges, diagnostic_rows = [], {}, []
    compiler_success = Counter()
    counts = Counter()
    for file_index, path in enumerate(files, 1):
        text = path.read_text(encoding='utf-8-sig')
        raw, scope_at = raw_model(text, path.name, global_defs, images)
        previous = MODEL/'scripts'/(path.name+'.json')
        compiled = json.loads(previous.read_text(encoding='utf-8'))['expanded_compiler'] if args.reuse_frontend else None
        if compiled and compiled.get('status') in ('typed_ast', 'preprocessor_definitions'):
            compiled['const_profile'] = C.CONST_PROFILE
            if compiled.get('expanded_ast'):
                lad = {'atom_span_list': compiled['atom_source_map'], 'str_list': compiled['string_table'],
                       'label_list': compiled['label_table']}
                compiled['control_flow'], compiled['local_jumps'] = index_ast_structure(compiled['expanded_ast'], lad, project, path.name, scope_at)
        else:
            compiled = compiler_model(path.name, text, project, scope_at)
        compiler_success[compiled['status']] += 1
        labels = {row['canonical_name'] for row in raw['labels']}
        for symbol in compiled['symbols']:
            if symbol['kind'] in ('label', 'z_label'):
                labels.add(canonical(symbol['name']))
            if symbol['kind'] == 'command':
                definitions_by_name[canonical(symbol['name'])].append({'file': path.name, 'line': symbol['line'],
                    'kind': 'command', 'declaration_only': path.suffix == '.inc',
                    'scope': symbol['scope'], 'signature': symbol['signature']})
        labels_by_file[path.name] = labels
        if path.suffix == '.ss': scene_names[canonical(path.stem)] = path.name
        for definition in raw['definitions']:
            if definition['kind'] not in ('command', 'property'):
                definitions_by_name[definition['canonical_name']].append({'file': path.name,
                    'line': definition['source']['line'], 'kind': definition['kind']})
            elif definition['kind'] == 'command' and not any(
                    candidate['file'] == path.name and candidate['line'] == definition['source']['line']
                    for candidate in definitions_by_name[definition['canonical_name']]):
                definitions_by_name[definition['canonical_name']].append({'file': path.name,
                    'line': definition['source']['line'], 'kind': 'command',
                    'declaration_only': path.suffix == '.inc', 'parameters_raw': definition['parameters_raw'],
                    'binding_status': 'raw_declaration_only'})
        reference_candidates = []
        for call in raw['calls']:
            name = canonical(call['callee']).lstrip('@')
            values = [literal(arg) for arg in call['arguments_raw'] or []]
            if name in ('goto', 'gosub', 'gosubstr') and call.get('trailing_label'):
                values = [literal(call['trailing_label'])]
            if name in ('farcall', 'farjump', 'jump', 'goto', 'gosub', 'gosubstr'):
                reference_candidates.append({'callee': call['callee'], 'arguments': values, 'line': call['source']['line'],
                                             'origin': 'raw_source', 'scope': call['scope']})
            key = (call['scope'], call['canonical_callee'], call['kind'])
            edge = edges.setdefault(key, {'from': key[0], 'callee': key[1], 'kind': key[2],
                                          'callsite_count': 0, 'examples': []})
            edge['callsite_count'] += 1
            if len(edge['examples']) < 4: edge['examples'].append({'file': path.name, **call['source']})
        for control in raw['control_flow_tokens']:
            if control['kind'] in ('goto', 'gosub', 'gosubstr') and control.get('following_token'):
                reference_candidates.append({'callee': control['kind'], 'arguments': [literal(control['following_token'])],
                                             'line': control['source']['line'], 'origin': 'raw_source', 'scope': control['scope']})
        for call in compiled['calls']:
            if call['callee'] in ('farcall', 'farjump', 'jump', 'goto', 'gosub', 'gosubstr'):
                reference_candidates.append({'callee': call['callee'], 'arguments': call['argument_literals'],
                                             'line': call['expanded_line'], 'origin': 'expanded_compiler', 'scope': call['scope']})
            binding = call.get('binding') or []
            kind = 'expanded_user_command' if binding and binding[0] in ('command', 'local_command') else 'expanded_engine_command'
            key = (call['scope'], call['callee'], kind)
            edge = edges.setdefault(key, {'from': key[0], 'callee': key[1], 'kind': key[2], 'callsite_count': 0, 'examples': []})
            edge['callsite_count'] += 1
            if len(edge['examples']) < 4: edge['examples'].append({'file': path.name, 'line': call['expanded_line']})
        for call in compiled.get('local_jumps', []):
            reference_candidates.append({'callee': call['callee'], 'arguments': call['argument_literals'],
                                         'line': call['expanded_line'], 'origin': 'expanded_compiler', 'scope': call['scope']})
        all_references.extend({'source_file': path.name, **row} for row in reference_candidates)
        diagnostics = raw['diagnostics']+[{'code': 'COMPILER_'+str(row.get('code')),
                                           'severity': {1: 'error', 2: 'warning', 3: 'information', 4: 'hint'}.get(row.get('severity'), row.get('severity')),
                                           'line': row['line'], 'message': row['message']} for row in compiled['diagnostics']]
        diagnostic_rows.extend({'file': path.name, **row} for row in diagnostics)
        model = {'schema_version': 1, 'source': {'file': path.name, 'path': str(path.relative_to(BASE)),
                                               'sha256': digest(path), 'bytes': path.stat().st_size,
                                               'lines': len(text.splitlines()), 'encoding': 'UTF-8/BOM-aware',
                                               'coordinates': 'Lines are 1-based; raw columns/character offsets are 0-based in BOM-stripped, newline-normalized Unicode text. SHA-256 hashes original bytes.'},
                 'raw_source_structure': raw, 'expanded_compiler': compiled,
                 'diagnostics': diagnostics,
                 'interpretation': 'Static structures and bindings only; no branch or original engine execution is implied.'}
        output = MODEL/'scripts'/(path.name+'.json')
        write_json(output, model)
        summary = {'file': path.name, 'model': str(output.relative_to(MODEL)), **model['source'],
                   'compiler_status': compiled['status'], 'labels': len(labels),
                   'definitions': len(raw['definitions']), 'raw_calls': len(raw['calls']),
                   'expanded_calls': len(compiled['calls']), 'expanded_control_flow': len(compiled['control_flow']),
                   'resource_references': len(raw['resource_references']), 'diagnostics': len(diagnostics)}
        summaries.append(summary)
        for key in ['lines', 'bytes', 'labels', 'definitions', 'raw_calls', 'expanded_calls', 'expanded_control_flow', 'resource_references', 'diagnostics']:
            counts[key] += summary[key]
        if file_index % 10 == 0 or file_index == len(files):
            print(f'Catalogued {file_index}/{len(files)}; compiler={dict(compiler_success)} elapsed={time.monotonic()-started:.1f}s', flush=True)
    checked = []
    for row in all_references:
        result = check_target(row['callee'], row['arguments'], row['source_file'], labels_by_file, scene_names)
        if result: checked.append({**result, 'source_line': row['line'], 'origin': row['origin'], 'scope': row['scope']})
    for edge in edges.values():
        key = canonical(edge['callee'])
        candidates = definitions_by_name.get(key, [])
        edge['definition_candidates'] = candidates
        edge['resolution'] = ('engine_builtin' if edge['kind'] == 'expanded_engine_command' else
                              'definition_found' if candidates else
                              'global_declaration_only' if key in global_defs else 'unresolved_lexical_or_dynamic')
    reference_counts = Counter(row['status'] for row in checked)
    callgraph = {'schema_version': 1, 'file_nodes': [f'file:{path.name}' for path in files],
                 'label_nodes': [f'label:{filename}:{label}' for filename, labels in labels_by_file.items() for label in sorted(labels)],
                 'scope_nodes': sorted({edge['from'] for edge in edges.values()}),
                 'definition_index': dict(definitions_by_name), 'global_declarations': global_defs,
                 'edges': list(edges.values()),
                 'scene_transfer_edges': [{'from': row['scope'], 'to': f"label:{row['target_file']}:{row['target_label']}",
                                          'callee': row['callee'], 'source_file': row['source_file'],
                                          'source_line': row['source_line'], 'origin': row['origin']}
                                         for row in checked if row['status'] == 'resolved'],
                 'interpretation': 'Lexical replacement references and compiler-bound calls are separate edge kinds; neither implies execution.'}
    write_json(MODEL/'script-callgraph.json', callgraph)
    write_json(MODEL/'script-reference-checks.json', {'counts': dict(reference_counts),
        'counts_by_origin': {origin: dict(Counter(row['status'] for row in checked if row['origin'] == origin))
                             for origin in sorted({row['origin'] for row in checked})},
        'interpretation': 'Raw and macro-expanded references are separate observations and may describe the same callsite; aggregate counts are not unique runtime transfers.',
        'references': checked}, True)
    write_json(MODEL/'script-diagnostics.json', {'diagnostics': diagnostic_rows}, True)
    catalog = {'schema_version': 1, 'source_root': str(SOURCE.relative_to(BASE)),
               'source_files': len(files), 'source_extensions': dict(Counter(path.suffix for path in files)),
               'compiler_version': version('siglus-ssu'), 'const_profile': C.CONST_PROFILE,
               'tool_sha256': digest(Path(__file__)),
               'compiler_status': dict(compiler_success),
               'counts': dict(counts), 'files': summaries,
               'callgraph': 'script-callgraph.json', 'reference_checks': 'script-reference-checks.json',
               'diagnostics': 'script-diagnostics.json', 'reference_status_counts': dict(reference_counts),
               'diagnostic_counts_by_code': dict(Counter(row['code'] for row in diagnostic_rows)),
               'diagnostic_counts_by_severity': dict(Counter(row['severity'] for row in diagnostic_rows)),
               'compiler_code_tables': {name: value for name, value in vars(C).items()
                                        if name.startswith(('NT_', 'ET_')) and isinstance(value, int)},
               'compiler_lexer_atom_types': C.LA_T,
               'compiler_engine_element_definitions': [
                   {'element_type': item[0], 'parent_form': item[1], 'return_form': item[2],
                    'name': item[3], 'owner': item[4], 'group': item[5], 'code': item[6],
                    'argument_signature_encoded': item[7] if len(item) > 7 else ''}
                   for item in C.SYSTEM_ELEMENT_DEFS],
               'coverage_boundary': [
                   'Raw source lexer preserves quoted strings, excludes comments, and records delimiter blocks, declarations and lexical references.',
                   'Expanded typed ASTs are supplied by the installed Siglus compiler front end; any front-end failure is recorded per file.',
                   'If MA fails after valid syntax, the full unbound SA tree and each unbound syntactic element/source are retained. Alternate profile probes are labeled separately and do not replace the primary profile.',
                   'Global includes are parsed as preprocessor definitions; unused macro bodies remain lexical structures until instantiated.',
                   'Callgraph edges represent potential static calls, not observed execution; dynamic target expressions are not resolved by guessing.',
                   'Raw unmatched delimiters can be intentional macro fragments; compiler diagnostics distinguish expanded syntax failures.',
                   'This model does not implement every original engine command or prove that every branch has been run.'
               ], 'elapsed_seconds': round(time.monotonic()-started, 2)}
    write_json(MODEL/'script-catalog.json', catalog, True)
    print(json.dumps({key: catalog[key] for key in ['source_files', 'compiler_status', 'counts', 'reference_status_counts', 'elapsed_seconds']}, ensure_ascii=False, indent=2))
    if args.compiler_compat:
        from resolve_compiler_compat import apply_catalog_adapter
        apply_catalog_adapter()


if __name__ == '__main__':
    main()
