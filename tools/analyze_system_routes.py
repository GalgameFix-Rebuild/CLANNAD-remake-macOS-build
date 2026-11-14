"""Read-only audit of official configuration routes and unused system templates.

Targets the explicitly identified official PE; no executable or save is changed.
Produces reference/model/system-routes.json from original bytes, objdump,
compiled scene disassembly, the frozen callgraph, and available H records.
"""
from __future__ import annotations

import argparse
from collections import Counter, defaultdict
import hashlib
import json
from pathlib import Path
import re
import struct
import subprocess

BASE = Path(__file__).resolve().parents[1]
ORIGINAL = BASE.parent/'【官方中文】CLANNAD'
SOURCE = BASE/'reference/original/scripts/source'
COMPILED = BASE/'reference/original/scripts/compiled'
CONFIG = BASE/'reference/original/config/Gameexe.ini'
ENGINE = ORIGINAL/'SiglusEngine_Steam.exe'
MODEL = BASE/'reference/model/system-routes.json'
ENGINE_SHA256 = '116a1b6ab5902bb6dc49e25086b1ef6f07d941dbb090b497fb7a158e997dea2d'


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def identity(path):
    return {'path': str(Path(path).relative_to(BASE)) if Path(path).is_relative_to(BASE) else str(path),
            'bytes': Path(path).stat().st_size, 'sha256': digest(path)}


def write_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    temp = path.with_suffix(path.suffix+'.tmp')
    temp.write_text(json.dumps(value, ensure_ascii=False, indent=2)+'\n')
    temp.replace(path)


class PE:
    def __init__(self, blob):
        self.blob = blob
        pe = struct.unpack_from('<I', blob, 0x3c)[0]
        assert blob[pe:pe+4] == b'PE\0\0'
        assert struct.unpack_from('<H', blob, pe+4)[0] == 0x14c
        count = struct.unpack_from('<H', blob, pe+6)[0]
        optional_size = struct.unpack_from('<H', blob, pe+20)[0]
        self.image_base = struct.unpack_from('<I', blob, pe+24+28)[0]
        self.sections = []
        for i in range(count):
            at = pe+24+optional_size+40*i
            name = blob[at:at+8].split(b'\0')[0].decode('ascii')
            _, rva, size, raw = struct.unpack_from('<IIII', blob, at+8)
            self.sections.append({'name': name, 'rva': rva, 'raw_size': size, 'raw_offset': raw})

    def raw(self, va):
        rva = va-self.image_base
        for section in self.sections:
            if section['rva'] <= rva < section['rva']+section['raw_size']:
                return section['raw_offset']+rva-section['rva']
        raise ValueError(hex(va))

    def wide(self, va):
        start = self.raw(va)
        end = start
        while self.blob[end:end+2] != b'\0\0': end += 2
        return self.blob[start:end].decode('utf-16le')

    def assert_bytes(self, va, expected):
        start = self.raw(va)
        actual = self.blob[start:start+len(bytes.fromhex(expected))]
        assert actual.hex() == expected, (hex(va), actual.hex(), expected)


def disassemble(pe, start, stop):
    data = subprocess.check_output(['objdump', '-d', '-Mintel', f'--start-address={start:#x}',
                                    f'--stop-address={stop:#x}', str(ENGINE)], text=True)
    return {'start_va': start, 'end_va': stop, 'file_offset': pe.raw(start),
            'bytes_sha256': hashlib.sha256(pe.blob[pe.raw(start):pe.raw(start)+(stop-start)]).hexdigest(),
            'objdump': data.splitlines()}


def configuration(text):
    from catalog_resources import strip_comments
    from catalog_scripts import lex, delimiters, arguments, literal
    assignments, indexed = [], defaultdict(list)
    for line_no, line in enumerate(strip_comments(text).splitlines(), 1):
        match = re.match(r'^\s*#([A-Za-z0-9_.]+)\s*=\s*(.*?)\s*$', line)
        if not match: continue
        key, rhs = '#'+match[1].upper(), match[2]
        wrapper = 'f('+rhs+')'
        tokens, _, issues = lex(wrapper)
        pairs, balance_issues = delimiters(tokens)
        raw_args = arguments(tokens, pairs, 1, wrapper)
        row = {'key': key, 'line': line_no, 'raw_rhs': rhs,
               'arguments_raw': raw_args, 'literal_arguments': [literal(arg) for arg in raw_args or []],
               'lexical_diagnostics': issues+balance_issues}
        assignments.append(row); indexed[key].append(row)
    return assignments, indexed


def pack_context():
    from siglus_ssu import const as C
    from siglus_ssu.common import parse_i32_header
    from siglus_ssu.pck import _read_pck_scene_lists, _build_disam_pack_context
    path = ORIGINAL/'SceneZH.pck'
    blob = path.read_bytes()
    header = parse_i32_header(blob, C.PACK_HDR_FIELDS, C.PACK_HDR_SIZE)
    names, _ = _read_pck_scene_lists(blob, hdr=header)
    return names, _build_disam_pack_context(blob, hdr=header, scene_names=names)


def scene_bundle(name, context):
    from siglus_ssu.dat import dat_disassembly_bundle
    path = COMPILED/(name+'.dat')
    bundle = dat_disassembly_bundle(path.read_bytes(), str(path), pack_context=context,
                                    emit_text=True, with_trace=True)
    assert bundle and bundle['complete'], name
    return bundle


def clean_event(event):
    return {key: value for key, value in event.items() if key != 'labels'}


def source_excerpt(name, start, end):
    lines = (SOURCE/name).read_text(encoding='utf-8-sig').splitlines()
    return {'file': name, 'start_line': start, 'end_line': end,
            'lines': [{'line': i, 'text': lines[i-1]} for i in range(start, end+1)]}


def initialization(context, graph):
    from catalog_resources import strip_comments
    bundle = scene_bundle('_system_adv', context)
    properties = [row for row in context['inc_property_defs']
                  if row['name'] in ('$char_size_list', '$char_costume_list', '$char_extra_list')]
    assert [row['size'] for row in properties] == [30, 30, 30]
    discarded = [clean_event(event) for event in bundle['trace'] if event.get('line') == 730]
    assert any(event['op'] == 'CD_POP' and event.get('form') == 10 for event in discarded)
    assert not any(event['op'] == 'CD_ASSIGN' for event in discarded)
    constants = {}
    for line in strip_comments((SOURCE/'_system_adv.inc').read_text(encoding='utf-8-sig')).splitlines():
        match = re.match(r'\s*#define\s+@(OBJ_(?:BG|CHAR|FG|EF)_(?:BASE|MAX))\s+(\d+)\s*$', line, re.I)
        if match: constants[match[1].upper()] = int(match[2])
    partitions = []
    for kind, line in [('BG', 741), ('CHAR', 746), ('FG', 751), ('EF', 756)]:
        lower, upper = constants[f'OBJ_{kind}_BASE'], constants[f'OBJ_{kind}_MAX']
        partitions.append({'kind': kind, 'source_line': line, 'lower': lower, 'exclusive_upper': upper,
                           'attempted_back_object_indices': list(range(lower, upper)),
                           'compiled_events': [clean_event(event) for event in bundle['trace']
                                               if event.get('line') == line]})
    assert [row['attempted_back_object_indices'] for row in partitions] == [list(range(10)), list(range(10,30)), [], []]
    targets = ['$obj_initialize', '$messagewindow_buttoncontrol_init', '$messagewindow_button_check', 't_mwnd_btn_load_after']
    references = {name: [edge for edge in graph['edges'] if edge['callee'].lower() == name] for name in targets}
    actual = {name: sum(edge['callsite_count'] for edge in rows if edge['kind'].startswith('expanded_'))
              for name, rows in references.items()}
    assert all(count == 0 for count in actual.values())
    active_callback_literals = []
    from catalog_scripts import lex
    for path in sorted(SOURCE.glob('*.ss')):
        tokens, _, _ = lex(path.read_text(encoding='utf-8-sig'))
        for token in tokens:
            if token.kind == 'string' and token.value[1:-1].lower() == '$messagewindow_button_check':
                active_callback_literals.append({'file': path.name, 'line': token.line, 'column': token.column})
    assert not active_callback_literals
    monitor = scene_bundle('_system_messagewindow_button', context)
    registrations = [clean_event(event) for event in monitor['trace']
                     if event.get('op') == 'CD_COMMAND' and event.get('_call_name', '').endswith(('.start', '.start_real'))]
    assert not registrations
    return {'status': 'statically_unreferenced_template', 'callgraph_references': references,
            'expanded_callsite_counts': actual, 'global_list_declarations': properties,
            'countdown_loops': [{'list': '$char_size_list', 'initial_size': 30, 'indices': list(range(29,-1,-1))},
                                {'list': '$char_costume_list', 'initial_size': 30, 'indices': list(range(29,-1,-1))},
                                {'list': '$char_extra_list', 'returned_size': 30, 'return_value_discarded': True,
                                 'cnt_before_initialization': -1, 'cnt_after_initialization': -2, 'indices': []}],
            'extra_size_compiled_events': discarded, 'partition_loops': partitions,
            'attempted_unique_back_object_indices_if_called_with_shipped_sizes': list(range(30)),
            'attempted_init_calls_if_called_with_shipped_sizes': 90,
            'monitor': {'active_callback_literal_references': active_callback_literals,
                        'compiled_start_calls_in_template_module': registrations,
                        'registration_is_commented': source_excerpt('_system_messagewindow_button.ss', 86, 88)},
            'source': source_excerpt('_system_adv.ss', 713, 758),
            'boundary': 'A bounded static call/registration search, not a claim about arbitrary external injection or dynamically constructed callback names. If invoked, listed indices describe init calls, not every native field reset by init.'}


def h_evidence():
    root = BASE/'reference/verification/harness-v1/runs/system-routes-v1'
    if not (root/'result.json').exists(): return {'status': 'not_available'}
    result = json.loads((root/'result.json').read_text())
    manifest = json.loads((root/'manifest.json').read_text())
    assert result['status'] == 'complete_marker_observed' and manifest['original_inputs_unchanged']
    assert manifest['inputs']['game/SiglusEngine_Steam.exe'] == ENGINE_SHA256
    assert result['Z'][1902] == 10 and result['Z'][1903] == 110
    return {'status': 'positive_configured_route_observed', 'evidence_mode': 'H',
            'manifest': identity(root/'manifest.json'), 'result': identity(root/'result.json'),
            'source': identity(root/'source/probe.ss'), 'config': identity(root/'source/Gameexe.ini'),
            'observed_Z': {'1902': result['Z'][1902], '1903': result['Z'][1903]},
            'meaning': 'call_save_menu entered configured probe Z10; call_load_menu then entered configured Z11; both returned.',
            'boundary': 'This is a positive routing probe, not an observed negative missing-target run or a natural-path original menu recording.'}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--self-test', action='store_true')
    args = parser.parse_args()
    if args.self_test:
        _, rows = configuration('#X=0\n// #X=7\n#X=2\n#Y="// literal"\n')
        assert [row['literal_arguments'] for row in rows['#X']] == [[0], [2]]
        assert rows['#Y'][0]['literal_arguments'] == ['// literal']
        print('Ordered configuration/comment tests passed.')
        return
    if digest(ENGINE) != ENGINE_SHA256: raise RuntimeError('Different official PE; these bounded native addresses require reanalysis.')
    pe = PE(ENGINE.read_bytes())
    pe.assert_bytes(0x6603b0, '53568b3504c5ba00')
    pe.assert_bytes(0x624964, '83ba3c01000000')
    pe.assert_bytes(0x68de67, 'ff87fcdfa400')
    assert pe.wide(0xafc00c) == '#SAVE_SCENE = %s , %d'
    assert pe.wide(0xaf80c4) == '.ss が見つかりませんでした。'
    assignments, keys = configuration(CONFIG.read_text(encoding='utf-8-sig'))
    for key, expected in {'#SAVE_SCENE': ['_system_loadload', 0],
                          '#LOAD_SCENE': ['_system_loadsave', 0], '#LOAD_AFTER_CALL': ['']}.items():
        assert keys[key][-1]['literal_arguments'] == expected, (key, 'Configuration differs; reevaluate routing verdict.')
    names, context = pack_context()
    assert len(names) == 228 and '_system_loadload' not in [name.lower() for name in names]
    graph_path = BASE/'reference/model/script-callgraph.json'
    graph = json.loads(graph_path.read_text())
    load_api = [edge for edge in graph['edges'] if edge['kind'].startswith('expanded_') and edge['callee'] == 'syscom.call_load_menu']
    save_api = [edge for edge in graph['edges'] if edge['kind'].startswith('expanded_') and edge['callee'] == 'syscom.call_save_menu']
    assert not save_api and sum(edge['callsite_count'] for edge in load_api) == 1
    cancel = scene_bundle('_system_cancel', context)
    direct = [clean_event(event) for event in cancel['trace'] if event.get('op') == 'CD_COMMAND'
              and event.get('line') in (196, 203)]
    assert [event['_arg_values'] for event in direct] == [['_system_loadsave', 1, 1, 0], ['_system_loadsave', 1, 0, 0]]
    load_after_bundle = scene_bundle('_system_load_after', context)
    assert not [event for event in load_after_bundle['trace'] if event['op'] == 'CD_COMMAND']
    # Keep exact compiled arguments and source excerpts even if a future source
    # edition moves lines; inventory/identity guards prevent silent substitution.
    selected = ['#SAVE_SCENE', '#LOAD_SCENE', '#LOAD_AFTER_CALL', '#FONT_FILE.CNT',
                '#FONT_FILE.000.NAME', '#CONFIG.FONT.TYPE', '#CONFIG.FONT.NAME',
                '#CONFIG.FONT.FUTOKU', '#CONFIG.FONT.SHADOW']
    report = {'schema_version': 1, 'case_ids': ['VE-CFG-001', 'VE-CFG-002', 'VE-CFG-003'],
        'evidence_modes': ['T_static_source_compiled_PE', 'H_reused_positive_route_probe'],
        'tool': identity(Path(__file__)),
        'objdump_version': subprocess.check_output(['objdump', '--version'], text=True).splitlines()[0],
        'engine': identity(ENGINE), 'config': identity(CONFIG),
        'archive': identity(ORIGINAL/'SceneZH.pck'), 'callgraph': identity(graph_path),
        'compiler_correspondence_evidence': identity(BASE/'reference/verification/compiler-compat/report.json'),
        'configuration': {'assignment_count': len(assignments),
            'duplicate_keys': {key: rows for key, rows in keys.items() if len(rows)>1},
            'selected_ordered_assignments': {key: keys[key] for key in selected},
            'selected_final_literals': {key: keys[key][-1]['literal_arguments'] for key in selected},
            'optional_route_labels': 'The string-only SAVE_SCENE/LOAD_SCENE/LOAD_AFTER_CALL branch overwrites only the name. It leaves the previous label field unchanged; constructor defaults that field to 0.',
            'processing': 'Native reader iterates decoded lines in input order; recognized direct scalar/string assignments overwrite their stored field. Array CNT/resize keys retain their own sequential side effects; this is not a generic deduplicate-all-keys interpreter.'},
        'save_route': {'status': 'missing_configured_target_with_error_branch_not_builtin_fallback',
            'configured_scene': '_system_loadload', 'configured_label': 0, 'scene_exists': False,
            'scene_count': len(names), 'source_scene_exists': (SOURCE/'_system_loadload.ss').exists(),
            'compiled_scene_exists': (COMPILED/'_system_loadload.dat').exists(),
            'source_api_calls': save_api, 'load_api_calls': load_api,
            'config_pointer_va': 0xbac510, 'save_name_offset': 0xf4, 'save_label_offset': 0x10c,
            'load_name_offset': 0x110, 'load_label_offset': 0x128,
            'native_missing_target_message': pe.wide(0xaf80c4),
            'name_lookup': 'ASCII A..Z is lowercased, followed by exact map lookup. There is no spelling repair, fuzzy match, or hardcoded loadload-to-loadsave alias.',
            'native_policy': 'For an available save context: nonempty configured name uses named scene lookup; missing scene enters error reporting. Builtin dialog is chosen for empty configured name or force-builtin flag, not as recovery after missing lookup.',
            'startup': {'status': 'no_script_route_override_found',
                        'source': source_excerpt('_system_start.ss', 18, 27),
                        'boundary': 'Startup toggles syscom enable flags; these are distinct from the configured scene-name fields. Full source/compiled correspondence was established separately.'},
            'custom_pause': {'status': 'bypasses_SAVE_SCENE',
                             'source': source_excerpt('_system_cancel.ss', 192, 204),
                             'compiled_calls': direct,
                             'save_target': ['_system_loadsave', 1, 1, 0],
                             'load_target': ['_system_loadsave', 1, 0, 0]},
            'H_positive_control': h_evidence(),
            'boundary': 'The missing-target failure branch is static PE evidence. The positive H confirms configured dispatch; no negative missing-target screenshot is claimed here.'},
        'load_after': {'status': 'empty_name_skips_hook', 'name': '',
            'name_offset': 0x12c, 'name_length_offset': 0x13c, 'label_offset': 0x144,
            'native_policy': 'The post-load path checks name length at 0x624964 and jumps over hook dispatch when zero; no automatic filename fallback.',
            'unused_source': source_excerpt('_system_load_after.ss', 1, 9),
            'compiled_empty_template': [clean_event(event) for event in load_after_bundle['trace']]},
        'initialization_template': initialization(context, graph),
        'native_evidence': {
            'configuration_newline_split': disassemble(pe, 0x6ad780, 0x6ad88c),
            'configuration_forward_loop': disassemble(pe, 0x68dd45, 0x68de7f),
            'scene_route_parsing': disassemble(pe, 0x68e34b, 0x68e4b9),
            'font_overwrite': disassemble(pe, 0x68ef1c, 0x68f088),
            'vm_save_load_dispatch': disassemble(pe, 0x5662d0, 0x56635d),
            'save_configured_or_builtin': disassemble(pe, 0x6603b0, 0x660410),
            'load_configured_or_builtin': disassemble(pe, 0x6605b0, 0x6605f3),
            'named_scene_missing_error': disassemble(pe, 0x65d6a0, 0x65d75b),
            'exact_scene_lookup': disassemble(pe, 0x6980b0, 0x698167),
            'ASCII_name_normalization': disassemble(pe, 0x6ae600, 0x6ae64f),
            'empty_after_load_hook': disassemble(pe, 0x624950, 0x62498c)},
        'boundaries': ['Original engine profile/history remains unknown; all native offsets are tied to this PE hash.',
            'Configured defaults may later be overridden by user config.sav and actual font availability.',
            'Static absence of explicit script callers/registrations is bounded to the shipped source/compiled model; it is not a general proof about external injection.',
            'Initialization range deductions preserve the original exclusive comparisons and discarded return; they do not silently repair the template.']}
    write_json(MODEL, report)
    print(json.dumps({'output': str(MODEL.relative_to(BASE)), 'scene_count': len(names),
        'save_route': report['save_route']['status'], 'load_after': report['load_after']['status'],
        'initialization': report['initialization_template']['status'], 'H': report['save_route']['H_positive_control']['status']}, ensure_ascii=False))


if __name__ == '__main__': main()
