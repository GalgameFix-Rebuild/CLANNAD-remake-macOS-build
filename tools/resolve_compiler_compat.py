"""Audit the shipped bytecode and apply two explicit compiler name aliases.

No game code is executed. Inputs under reference/original and the official
installation are read only. Generated compiler inputs/output stay in reference/
verification/compiler-compat. Run with the existing media-venv interpreter.
"""
from __future__ import annotations

import argparse
from collections import Counter, defaultdict
from contextlib import contextmanager, redirect_stderr, redirect_stdout
from dataclasses import asdict
import hashlib
from importlib.metadata import version
import json
from pathlib import Path
import shutil
import sys

BASE = Path(__file__).resolve().parents[1]
SOURCE = BASE/'reference/original/scripts/source'
COMPILED = BASE/'reference/original/scripts/compiled'
OUT = BASE/'reference/verification/compiler-compat'
REPORT = OUT/'report.json'
ADAPTER_ID = 'profile0-keylist-clear-next-v1'
ALIAS_SPECS = [('__clear', 'clear', 3), ('__next', 'next', 5)]


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def canonical_hash(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, ensure_ascii=False,
                                    separators=(',', ':')).encode()).hexdigest()


def write_json(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_suffix(path.suffix+'.tmp')
    temporary.write_text(json.dumps(data, ensure_ascii=False, indent=2)+'\n')
    temporary.replace(path)


def identity(path):
    return {'path': str(Path(path).resolve()), 'sha256': sha(path), 'bytes': Path(path).stat().st_size}


def alias_descriptor():
    from siglus_ssu import const as C
    if C.CONST_PROFILE != 0:
        raise RuntimeError('The adapter supports only the preserved primary profile 0.')
    aliases = []
    for original_name, source_name, code in ALIAS_SPECS:
        expected = (1, 'keylist', 'void', original_name, 0, 0, code, '0:;')
        actual = [tuple(item) for item in C.SYSTEM_ELEMENT_DEFS if item[1] == 'keylist' and item[3] == original_name]
        if actual != [expected]:
            raise RuntimeError(f'Unsupported underlying declaration: {original_name}: {actual!r}')
        alias = (*expected[:3], source_name, *expected[4:])
        matching_profiles = [profile for profile, entries in C._SYSTEM_ELEMENT_DEFS_PROFILES.items()
                             if alias in entries]
        if not matching_profiles or C._FORM_CODE['keylist'] != 1511 or C._FORM_CODE['void'] != 0:
            raise RuntimeError('Alias form/signature compatibility could not be established.')
        conflicts = [tuple(item) for item in C.SYSTEM_ELEMENT_DEFS if item[1] == 'keylist' and item[3] == source_name]
        if conflicts and conflicts != [alias]:
            raise RuntimeError(f'Conflicting alias declaration: {source_name}')
        aliases.append({'source_name': source_name, 'original_profile_name': original_name,
                        'parent_form': 'keylist', 'parent_form_code': 1511,
                        'element_type': 1, 'element_code': code, 'owner': 0, 'group': 0,
                        'return_form': 'void', 'return_form_code': 0,
                        'argument_signature_encoded': '0:;', 'argument_list_id': 0,
                        'argument_count': 0, 'matching_profiles': matching_profiles,
                        'tuple': list(alias)})
    return {'id': ADAPTER_ID, 'base_const_profile': 0, 'aliases': aliases,
            'engine_profile': 'unknown',
            'scope': 'Only keylist clear/next source-name aliases; all other profile constants and original source bytes are preserved.'}


@contextmanager
def keylist_alias_adapter():
    """Add exactly two same-form/same-code names in this process, then restore."""
    from siglus_ssu import const as C
    descriptor = alias_descriptor()
    original = C.SYSTEM_ELEMENT_DEFS
    form_hash = canonical_hash(C._FORM_CODE)
    before = canonical_hash(original)
    additions = [tuple(alias['tuple']) for alias in descriptor['aliases']
                 if tuple(alias['tuple']) not in original]
    C.SYSTEM_ELEMENT_DEFS = [*original, *additions]
    descriptor.update(table_before_sha256=before,
                      table_after_sha256=canonical_hash(C.SYSTEM_ELEMENT_DEFS),
                      added_element_count=len(additions), form_table_sha256=form_hash)
    try:
        yield descriptor
        assert C.CONST_PROFILE == 0 and canonical_hash(C._FORM_CODE) == form_hash
        assert C.SYSTEM_ELEMENT_DEFS == [*original, *additions]
    finally:
        C.SYSTEM_ELEMENT_DEFS = original


def compile_python(text, filename, project):
    """Compile through actual CA/LA/SA/MA/BS without running a scene."""
    from siglus_ssu.BS import BS, copy_ia_data, set_shuffle_seed
    from siglus_ssu.CA import CharacterAnalizer
    from siglus_ssu.LA import la_analize
    from siglus_ssu.SA import SA
    from siglus_ssu.MA import MA
    from siglus_ssu.lsp import _format_unknown_element_message
    iad = copy_ia_data(project.iad)
    pcad = {'global_inc_command_cnt': iad['inc_command_cnt']}
    ca = CharacterAnalizer(sidecar=True)
    if not ca.analize_file(text, iad, pcad):
        return {'status': 'CA_failed', 'line': ca.get_error_line(), 'diagnostic': ca.get_error_str()}, None
    lad, error = la_analize(pcad)
    if error: return {'status': 'LA_failed', 'diagnostic': error}, None
    sa = SA(iad, lad)
    ok, sad = sa.analize()
    if not ok: return {'status': 'SA_failed', 'diagnostic': sa.last}, None
    ma = MA(iad, lad, sad)
    ok, mad = ma.analize()
    if not ok:
        return {'status': 'MA_failed', 'line': (ma.last.get('atom') or {}).get('line'),
                'diagnostic': _format_unknown_element_message(ma.last)}, None
    bs = BS()
    output = {}
    set_shuffle_seed(1)
    if not bs.compile(iad, lad, mad, output):
        return {'status': 'BS_failed', 'diagnostic': bs.last_error}, None
    blob = output['out_scn']
    return {'status': 'compiled', 'bytes': len(blob), 'dat_sha256': hashlib.sha256(blob).hexdigest(),
            'default_argument_fills': output.get('default_arg_fills', [])}, blob


def official_key_evidence():
    from siglus_ssu import const as C
    from siglus_ssu.dat import dat_disassembly_bundle
    path = COMPILED/'_system_language.dat'
    blob = path.read_bytes()
    bundle = dat_disassembly_bundle(blob, str(path), emit_text=True, with_trace=True)
    if not bundle or not bundle['complete']: raise RuntimeError('Official module disassembly is incomplete.')
    rows = []
    for line, expected_code in [(223, 3), (247, 5)]:
        trace = [{key: value for key, value in event.items() if key != 'labels'}
                 for event in bundle['trace'] if event.get('line') == line]
        call = next(event for event in trace if event['op'] == 'CD_COMMAND')
        assert call['element_code'] == expected_code and call['ret_form'] == 0
        assert call['arg_list_id'] == 0 and call['arg_layout'] == [] and call['named_ids'] == []
        assert call['read_flag'] is None
        assert [event['value'] for event in trace if event['op'] == 'CD_PUSH'] == [24, expected_code]
        dis_start = next(i for i, text in enumerate(bundle['dis']) if f'CD_NL {line}' in text)
        file_offset = bundle['header']['scn_ofs']+call['ofs']
        rows.append({'source_file': '_system_language.ss', 'source_line': line,
                     'scene_offset': call['ofs'], 'file_offset': file_offset,
                     'trace': trace, 'disassembly': bundle['dis'][dis_start:dis_start+6],
                     'encoded_command_hex': blob[file_offset:file_offset+17].hex(),
                     'global_key_property_code': 24, 'inferred_parent_form': 'keylist',
                     'parent_form_code': C._FORM_CODE['keylist'],
                     'attribution': 'Parent form follows the global.key property chain and the fixed profile declaration, not a name embedded in the DAT.'})
    return {'artifact': identity(path), 'source': identity(SOURCE/'_system_language.ss'),
            'complete': True, 'calls': rows,
            'boundary': 'The DAT encodes codes/arguments and source lines, not the spellings clear/__clear. Symbol names shown by the disassembler come from the selected table.'}


def profile_matrix():
    from siglus_ssu import const as C
    import siglus_ssu as runtime
    from siglus_ssu.lsp import _build_project_context
    text = (SOURCE/'_system_language.ss').read_text(encoding='utf-8-sig')
    rows = []
    for profile in range(11):
        C.set_profile(profile)
        project = _build_project_context(str(SOURCE.resolve()), {})
        primitives = {}
        for member in ['clear', 'next']:
            result, _ = compile_python(f'#Z00\nkey.{member}\nreturn\n', f'probe_{member}.ss', project)
            primitives[member] = result
        module, _ = compile_python(text, '_system_language.ss', project)
        rows.append({'profile': profile, 'scene_string_xor_multiplier': runtime._SCENE_STRING_XOR_MULTIPLIER,
                     'keylist_form_code': C._FORM_CODE['keylist'],
                     'declarations': [list(item) for item in C.SYSTEM_ELEMENT_DEFS
                                      if item[1] == 'keylist' and item[6] in (3, 5)],
                     'primitive_probes': primitives, 'module_probe': module})
        print(f'Profile {profile}: {module["status"]}', flush=True)
    C.set_profile(0)
    return rows


def pck_items(path):
    from siglus_ssu.pck import iter_pck_scene_dat_items
    return list(iter_pck_scene_dat_items(path.read_bytes(), str(path), scene_exe_el=b''))


def native_build():
    """Invoke and observe the installed Rust compile backend on staged copies."""
    from siglus_ssu import compiler
    from siglus_ssu.native_ops import is_native_available
    if not is_native_available(): raise RuntimeError('Installed native backend is unavailable; no identity claim can be made.')
    inputs = OUT/'native-input'
    inputs.mkdir(parents=True, exist_ok=True)
    manifest = []
    for source in sorted([*SOURCE.glob('*.inc'), *SOURCE.glob('*.ss')]):
        target = inputs/source.name
        shutil.copy2(source, target)
        manifest.append({'file': source.name, 'sha256': sha(source)})
    output = OUT/'native-build.pck'
    observed = []
    original_function = compiler.compile_project_native
    def observed_native(config):
        result = original_function(config)
        observed.append({key: value for key, value in result.items() if key not in ('stats',)})
        return result
    compiler.compile_project_native = observed_native
    try:
        with keylist_alias_adapter() as adapter:
            with (OUT/'native-build.log').open('w') as log, redirect_stdout(log), redirect_stderr(log):
                rc = compiler.main(['--charset', 'utf8', '--no-angou', '--no-lzss', '--serial',
                                    '--set-shuffle', '1', str(inputs), str(output)], collect_statistics=False)
    finally:
        compiler.compile_project_native = original_function
    if rc != 0 or not observed or not observed[-1].get('handled') or not observed[-1].get('ok'):
        raise RuntimeError(f'Native build did not complete: rc={rc}, observed={observed}; see native-build.log')
    return {'status': 'compiled', 'return_code': rc, 'backend_observations': observed,
            'input_manifest': manifest, 'input_files': len(manifest), 'output': identity(output),
            'log': identity(OUT/'native-build.log'), 'adapter': adapter}, output


def normalized_comparisons(native_pck, python_module):
    from siglus_ssu import const as C
    from siglus_ssu.dat import compare_scn_payload, dat_disassembly_bundle
    from siglus_ssu.pck import _build_disam_pack_context, _read_pck_scene_lists
    from siglus_ssu.common import parse_i32_header
    official_pck = BASE.parent/'【官方中文】CLANNAD/SceneZH.pck'
    original_blob = official_pck.read_bytes()
    header = parse_i32_header(original_blob, C.PACK_HDR_FIELDS, C.PACK_HDR_SIZE)
    names, _ = _read_pck_scene_lists(original_blob, hdr=header)
    original_context = _build_disam_pack_context(original_blob, hdr=header, scene_names=names)
    rows, generated_language = [], None
    for item in pck_items(native_pck):
        name = item['scene_name']
        name = Path(name).stem
        original_path = COMPILED/(name+'.dat')
        if not original_path.exists(): raise RuntimeError(f'Unexpected native scene: {name}')
        generated = item['blob']
        original = original_path.read_bytes()
        result = compare_scn_payload(original, generated, pack_context1=original_context,
                                     pack_context2=item['pack_context'], scene_name=name)
        rows.append({'scene': name, 'status': result, 'byte_identical': original == generated,
                     'original_sha256': sha(original_path), 'generated_sha256': hashlib.sha256(generated).hexdigest()})
        if name == '_system_language': generated_language = generated
    assert len(rows) == 228 and generated_language is not None
    # Python pipeline receives the same global declarations. Compare its runtime
    # payload separately; symbol spelling is never part of the encoded command.
    language_original = (COMPILED/'_system_language.dat').read_bytes()
    language_comparison = compare_scn_payload(language_original, python_module, scene_name='_system_language')
    native_python = compare_scn_payload(generated_language, python_module, scene_name='_system_language')
    (OUT/'python-adapted-system-language.dat').write_bytes(python_module)
    (OUT/'native-adapted-system-language.dat').write_bytes(generated_language)
    bundle = dat_disassembly_bundle(generated_language, pack_context={}, emit_text=False, with_trace=True)
    key_calls = [event for event in bundle['trace'] if event.get('op') == 'CD_COMMAND' and event.get('line') in (223, 247)]
    return {'official_archive': identity(official_pck), 'scene_count': len(rows),
            'status_counts': dict(Counter(row['status'] for row in rows)), 'scenes': rows,
            'python_module_vs_official': language_comparison, 'native_module_vs_python': native_python,
            'native_key_calls': key_calls,
            'normalization': 'Installed compare_scn_payload: bytecode, labels, routing/property/name metadata, read flags and logical strings; physical string shuffle/container source chunks are not runtime equivalence requirements.',
            'boundary': 'Static normalized compiled payload equality is evidence about represented instructions/data; it does not execute primitives or prove native algorithms.'}


def build_report():
    import siglus_ssu
    from siglus_ssu import const as C, native_ops
    from siglus_ssu.lsp import _build_project_context
    OUT.mkdir(parents=True, exist_ok=True)
    if C.CONST_PROFILE != 0: C.set_profile(0)
    report = {'schema_version': 1, 'case_ids': ['VE-BUILD-001', 'VE-BUILD-002'],
              'evidence_type': 'T_static_compile_and_disassembly', 'game_executed': False,
              'tool': {'package_version': version('siglus-ssu'), 'python_version': sys.version,
                       'python_executable': identity(sys.executable),
                       'native_extension': identity(native_ops.native_accel.__file__),
                       'compiler_module': identity(Path(siglus_ssu.__file__).parent/'compiler.py'),
                       'const_module': identity(C.__file__), 'resolver': identity(__file__),
                       'cataloger': identity(BASE/'tools/catalog_scripts.py')},
              'official_key_calls': official_key_evidence()}
    report['profile_matrix'] = profile_matrix()
    with keylist_alias_adapter() as descriptor:
        project = _build_project_context(str(SOURCE.resolve()), {})
        result, python_module = compile_python((SOURCE/'_system_language.ss').read_text(encoding='utf-8-sig'), '_system_language.ss', project)
        assert result['status'] == 'compiled'
    report['adapter'] = descriptor
    report['adapted_python_module'] = result
    report['native_build'], pck = native_build()
    report['normalized_comparisons'] = normalized_comparisons(pck, python_module)
    report['engine_profile'] = 'unknown'
    report['original_compiler_build'] = 'unknown: the package contains source/compiled scenes but no authenticated original compiler binary/build identity.'
    report['remaining_boundaries'] = ['No original-engine key input consumption experiment was executed.',
        'Alias equivalence is confined to the two verified keylist declarations; a whole alternate const profile was not selected.',
        'Static payload equality cannot identify the historical compiler build or establish runtime/native algorithm equivalence.']
    report['status'] = 'static_compatibility_evidence_complete'
    write_json(REPORT, report)
    return report


def apply_catalog_adapter(report_path=REPORT):
    """Update one model and small indexes; never reread/rewrite 227 large ASTs."""
    from siglus_ssu import const as C
    from siglus_ssu.lsp import _build_project_context
    from catalog_scripts import compiler_model, raw_model, check_target
    report_path = Path(report_path)
    report = json.loads(report_path.read_text())
    if report['adapter']['id'] != ADAPTER_ID or report['tool']['resolver']['sha256'] != sha(__file__):
        raise RuntimeError('Adapter evidence is stale or belongs to another adapter/tool.')
    if report['tool']['cataloger']['sha256'] != sha(BASE/'tools/catalog_scripts.py'):
        raise RuntimeError('Cataloger changed since evidence collection.')
    if report['tool']['package_version'] != version('siglus-ssu'):
        raise RuntimeError('Compiler version differs from the validated evidence.')
    if report['normalized_comparisons']['status_counts'] != {'same': 228}:
        raise RuntimeError('Full source/official payload correspondence was not established.')
    for row in report['native_build']['input_manifest']:
        if sha(SOURCE/row['file']) != row['sha256']:
            raise RuntimeError(f'Original source changed since evidence collection: {row["file"]}')
    target = '_system_language.ss'
    model_root = BASE/'reference/model'
    target_path = model_root/'scripts'/(target+'.json')
    model = json.loads(target_path.read_text())
    primary_hash = canonical_hash(model['expanded_compiler'])
    assert model['source']['sha256'] == sha(SOURCE/target)
    text = (SOURCE/target).read_text(encoding='utf-8-sig')
    _, scope_at = raw_model(text, target, {}, {})
    with keylist_alias_adapter() as adapter:
        project = _build_project_context(str(SOURCE.resolve()), {})
        adapted = compiler_model(target, text, project, scope_at)
        assert adapted['status'] == 'typed_ast' and not adapted['diagnostics']
    adapter.update(evidence_path=str(report_path.relative_to(BASE)), evidence_sha256=sha(report_path),
                   tool_path=str(Path(__file__).relative_to(BASE)), tool_sha256=sha(__file__),
                   affected_source_files=[target], unadapted_frontend_sha256=primary_hash)
    adapted['compatibility_adapter'] = adapter
    model['schema_version'] = 2
    model['adapted_compiler'] = adapted
    assert canonical_hash(model['expanded_compiler']) == primary_hash
    write_json(target_path, model)

    catalog_path = model_root/'script-catalog.json'
    catalog = json.loads(catalog_path.read_text())
    baseline_statuses = catalog['compiler_status']
    effective_statuses = Counter(baseline_statuses)
    effective_statuses[model['expanded_compiler']['status']] -= 1
    effective_statuses[adapted['status']] += 1
    catalog['schema_version'] = 2
    catalog['effective_compiler_status'] = {key: value for key, value in effective_statuses.items() if value}
    counts = dict(catalog['counts'])
    counts['expanded_calls'] += len(adapted['calls'])-len(model['expanded_compiler']['calls'])
    counts['expanded_control_flow'] += len(adapted['control_flow'])-len(model['expanded_compiler']['control_flow'])
    effective_diagnostics = len(model['raw_source_structure']['diagnostics'])+len(adapted['diagnostics'])
    counts['diagnostics'] += effective_diagnostics-len(model['diagnostics'])
    catalog['effective_counts'] = counts
    for row in catalog['files']:
        is_target = row['file'] == target
        row['model_schema_version'] = 2 if is_target else 1
        row['effective_compiler_status'] = adapted['status'] if is_target else row['compiler_status']
        row['effective_expanded_calls'] = len(adapted['calls']) if is_target else row['expanded_calls']
        row['effective_expanded_control_flow'] = len(adapted['control_flow']) if is_target else row['expanded_control_flow']
        row['effective_diagnostics'] = effective_diagnostics if is_target else row['diagnostics']
    catalog['compatibility_adapters'] = [adapter]
    catalog['tool_sha256'] = sha(BASE/'tools/catalog_scripts.py')
    catalog['compatibility_tool_sha256'] = sha(__file__)
    catalog['statistics_interpretation'] = {
        'compiler_status/counts/diagnostics': 'Preserved unadapted primary profile-0 audit.',
        'effective_compiler_status/effective_counts': 'Use the explicit adapted_compiler only for the verified two-name compatibility scope.',
        'engine_profile': 'unknown'}

    graph_path = model_root/'script-callgraph.json'
    graph = json.loads(graph_path.read_text())
    graph['schema_version'] = 2
    graph['edges'] = [edge for edge in graph['edges']
                      if (edge.get('provenance') or {}).get('adapter_id') != ADAPTER_ID]
    for name, candidates in graph['definition_index'].items():
        graph['definition_index'][name] = [candidate for candidate in candidates
            if (candidate.get('provenance') or {}).get('adapter_id') != ADAPTER_ID]
    provenance = {'frontend': 'adapted_compiler', 'adapter_id': ADAPTER_ID,
                  'evidence_path': adapter['evidence_path'], 'evidence_sha256': adapter['evidence_sha256']}
    for symbol in adapted['symbols']:
        if symbol['kind'] == 'command':
            graph['definition_index'].setdefault(symbol['name'].lower(), []).append({
                'file': target, 'line': symbol['line'], 'kind': 'command', 'declaration_only': False,
                'scope': symbol['scope'], 'signature': symbol['signature'], 'provenance': provenance})
    additions = {}
    for call in adapted['calls']:
        binding = call.get('binding') or []
        kind = 'expanded_user_command' if binding and binding[0] in ('command', 'local_command') else 'expanded_engine_command'
        key = (call['scope'], call['callee'], kind)
        candidates = graph['definition_index'].get(call['callee'].lower(), [])
        edge = additions.setdefault(key, {'from': key[0], 'callee': key[1], 'kind': key[2],
            'callsite_count': 0, 'examples': [], 'definition_candidates': candidates,
            'resolution': 'engine_builtin' if kind == 'expanded_engine_command' else
                          'definition_found' if candidates else 'unresolved_lexical_or_dynamic',
            'provenance': provenance})
        edge['callsite_count'] += 1
        if len(edge['examples']) < 4:
            edge['examples'].append({'file': target, 'line': call['expanded_line']})
    graph['edges'].extend(additions.values())
    graph['scope_nodes'] = sorted({edge['from'] for edge in graph['edges']})
    graph['compatibility_adapters'] = [adapter]
    graph['adapter_interpretation'] = 'All preexisting raw/expanded edges are retained; newly bound edges carry provenance.frontend=adapted_compiler and the adapter evidence identity.'

    references_path = model_root/'script-reference-checks.json'
    references = json.loads(references_path.read_text())
    references['references'] = [row for row in references['references'] if row.get('adapter_id') != ADAPTER_ID]
    labels = defaultdict(set)
    for node in graph['label_nodes']:
        _, filename, label = node.split(':', 2)
        labels[filename].add(label)
    scenes = {Path(row['file']).stem.lower(): row['file'] for row in catalog['files'] if row['file'].endswith('.ss')}
    transfers = [call for call in adapted['calls'] if call['callee'] in ('farcall', 'farjump', 'jump')]
    transfers += adapted.get('local_jumps', [])
    graph['scene_transfer_edges'] = [row for row in graph['scene_transfer_edges']
        if (row.get('provenance') or {}).get('adapter_id') != ADAPTER_ID]
    for call in transfers:
        checked = check_target(call['callee'], call['argument_literals'], target, labels, scenes)
        checked.update(source_line=call['expanded_line'], origin='adapted_compiler', scope=call['scope'], adapter_id=ADAPTER_ID)
        references['references'].append(checked)
        if checked['status'] == 'resolved':
            graph['scene_transfer_edges'].append({'from': checked['scope'],
                'to': f"label:{checked['target_file']}:{checked['target_label']}",
                'callee': checked['callee'], 'source_file': target,
                'source_line': checked['source_line'], 'origin': 'adapted_compiler', 'provenance': provenance})
    references['counts'] = dict(Counter(row['status'] for row in references['references']))
    references['counts_by_origin'] = {origin: dict(Counter(row['status'] for row in references['references'] if row['origin'] == origin))
        for origin in sorted({row['origin'] for row in references['references']})}
    catalog['reference_status_counts'] = references['counts']
    write_json(graph_path, graph)
    write_json(references_path, references)
    write_json(catalog_path, catalog)
    print(json.dumps({'model_update': 'one_source_model_and_small_indexes',
        'primary': baseline_statuses, 'effective': catalog['effective_compiler_status'],
        'adapted_calls': len(adapted['calls']), 'preserved_primary_frontend_sha256': primary_hash}, ensure_ascii=False))


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--self-test', action='store_true')
    parser.add_argument('--apply-model', action='store_true')
    parser.add_argument('--reuse-report', action='store_true')
    args = parser.parse_args()
    if args.self_test:
        from siglus_ssu import const as C
        before = C.SYSTEM_ELEMENT_DEFS
        try:
            with keylist_alias_adapter() as descriptor:
                assert descriptor['added_element_count'] == 2
                assert len(C.SYSTEM_ELEMENT_DEFS) == len(before)+2
                raise ValueError('verify restoration on exceptional exit')
        except ValueError: pass
        assert C.SYSTEM_ELEMENT_DEFS is before
        print('Minimal adapter invariant/restoration tests passed.')
        return
    report = json.loads(REPORT.read_text()) if args.reuse_report else build_report()
    if args.apply_model:
        apply_catalog_adapter(REPORT)
    print(json.dumps({'status': report['status'], 'normalized': report['normalized_comparisons']['status_counts']}, ensure_ascii=False))


if __name__ == '__main__': main()
