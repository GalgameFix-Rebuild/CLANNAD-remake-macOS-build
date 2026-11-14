"""Cross-check the full static foundation, without executing original code.

Exit status describes data integrity, never original-engine equivalence.
The report distinguishes extraction, static binding and runtime verification.
Requires completed catalog_scripts.py and catalog_resources.py outputs.
"""
from __future__ import annotations

import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import re

from index_reference import translations

BASE = Path(__file__).resolve().parents[1]
MODEL = BASE/'reference/model'
SOURCE = BASE/'reference/original/scripts/source'


def read(path):
    return json.loads(path.read_text(encoding='utf-8'))


def sha(path):
    with path.open('rb') as handle:
        return hashlib.file_digest(handle, 'sha256').hexdigest()


def save(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_suffix(path.suffix+'.tmp')
    temporary.write_text(json.dumps(data, ensure_ascii=False, indent=2)+'\n', encoding='utf-8')
    temporary.replace(path)


def check_foundation():
    errors = []

    def require(condition, message):
        if not condition:
            errors.append(message)

    scripts = read(MODEL/'script-catalog.json')
    references = read(MODEL/'script-reference-checks.json')
    script_diagnostics = read(MODEL/'script-diagnostics.json')
    resource = read(MODEL/'resource-catalog.json')
    resource_diagnostics = read(MODEL/'resource-diagnostics.json')
    animations = read(BASE/'assets/direction/animations.json')
    opening = read(BASE/'assets/direction/opening.json')
    story = read(BASE/'assets/story/opening.json')
    plan_path = BASE/'docs/design/verification-plan.md'
    plan = plan_path.read_text(encoding='utf-8')
    cases = [{'id': match[1], 'specification': match[2], 'line': plan[:match.start()].count('\n')+1}
             for match in re.finditer(r'^### (VE-[A-Z]+-\d{3}) — (.+)$', plan, re.MULTILINE)]
    require(bool(cases) and len({case['id'] for case in cases}) == len(cases),
            'Verification plan has absent or duplicate case IDs.')
    texts, _, tables = translations()
    source_files = {p.name for p in SOURCE.iterdir() if p.suffix in ('.ss', '.inc')}
    source_rows = {row['file']: row for row in scripts['files']}
    require(sha(BASE/'tools/catalog_scripts.py') == scripts['tool_sha256'],
            'Script catalogue generator changed after analysis.')
    require(source_files == set(source_rows), 'Script catalogue does not contain the exact source filename set.')
    require(len(scripts['files']) == len(source_rows) == 239, 'Expected 239 unique script sources.')
    require(scripts['source_files'] == len(source_files), 'Script source count is stale.')
    require(scripts['source_extensions'] == {'.ss': 228, '.inc': 11}, 'Unexpected source extension counts.')
    statuses = Counter()
    effective_statuses = Counter()
    effective_call_count = 0
    compatibility_adapters = []
    message_count = 0
    voice_count = 0
    noncall_parameter_references = Counter()
    nonliteral_messages = []
    missing_texts = []
    seen_ids = set()
    failed_frontends = []
    instructions = {}
    model_rows = []
    for file_index, (filename, row) in enumerate(sorted(source_rows.items()), 1):
        path = SOURCE/filename
        model_path = MODEL/row['model']
        model = read(model_path)
        identity = model['source']
        require(identity['file'] == filename, f'Model filename mismatch: {filename}')
        require(sha(path) == row['sha256'] == identity['sha256'], f'Source hash mismatch: {filename}')
        require(path.stat().st_size == row['bytes'] == identity['bytes'], f'Source byte count mismatch: {filename}')
        frontend = model['expanded_compiler']
        require(frontend.get('const_profile') == scripts['const_profile'], f'Compiler profile mismatch: {filename}')
        status = frontend['status']
        statuses[status] += 1
        require(status == row['compiler_status'], f'Compiler status mismatch: {filename}')
        if status not in ('typed_ast', 'preprocessor_definitions'):
            failed_frontends.append({'file': filename, 'status': status,
                                     'diagnostics': frontend['diagnostics'],
                                     'unbound_elements': len(frontend.get('unbound_elements', [])),
                                     'compatibility_probe': frontend.get('profile_compatibility_probe')})
        effective = model.get('adapted_compiler', frontend)
        effective_statuses[effective['status']] += 1
        effective_call_count += len(effective['calls'])
        require(effective['status'] == row.get('effective_compiler_status', status),
                f'Effective compiler status mismatch: {filename}')
        if 'adapted_compiler' in model:
            adapter = effective['compatibility_adapter']
            require(sha(BASE/adapter['evidence_path']) == adapter['evidence_sha256'],
                    f'Compatibility evidence identity mismatch: {filename}')
            require(sha(BASE/adapter['tool_path']) == adapter['tool_sha256'],
                    f'Compatibility tool identity mismatch: {filename}')
            primary_sha = hashlib.sha256(json.dumps(frontend, sort_keys=True, ensure_ascii=False,
                                                    separators=(',', ':')).encode('utf-8')).hexdigest()
            require(primary_sha == adapter['unadapted_frontend_sha256'],
                    f'Unadapted compiler audit changed: {filename}')
            require(adapter['engine_profile'] == 'unknown' and adapter['added_element_count'] == 2,
                    f'Compatibility adapter exceeds the reviewed scope: {filename}')
            compatibility_adapters.append({'file': filename, **adapter})
        raw_message_sites = Counter((c['source']['line'], c['source']['column'])
                                    for c in model['raw_source_structure']['calls']
                                    if c['canonical_callee'].replace('＠', '@') == '@mes'
                                    and c.get('arguments_raw') is not None)
        compiler_message_sites = Counter((c['line'], c['start_char'])
                                         for c in frontend['replacement_uses']
                                         if c.get('source_id') == 0 and c['name'].replace('＠', '@').lower() == '@mes')
        if status != 'preprocessor_definitions':
            require(raw_message_sites == compiler_message_sites,
                    f'Raw message spans disagree with compiler macro-use spans: {filename}')
        for call in model['raw_source_structure']['calls']:
            name = call['canonical_callee'].replace('＠', '@')
            args = call.get('arguments_raw') or []
            if name in ('@mes', '@koe') and call.get('arguments_raw') is None:
                noncall_parameter_references[name] += 1
                continue
            if name == '@mes':
                message_count += 1
                site = {'file': filename, **call['source']}
                if not args or not re.fullmatch(r'\d+', args[0].strip()):
                    nonliteral_messages.append({'source': site, 'arguments': args})
                else:
                    identifier = int(args[0], 10)
                    seen_ids.add(identifier)
                    if identifier not in texts:
                        missing_texts.append({'source': site, 'text_id': identifier})
            elif name == '@koe':
                voice_count += 1
        for call in effective['calls']:
            # Includes property/index references as well as commands. Counting
            # them as executed instructions would overstate semantic coverage.
            binding = call.get('binding') or []
            key = json.dumps([call.get('parent_form'), call['callee'], binding], ensure_ascii=False)
            entry = instructions.setdefault(key, {
                'parent_form': call.get('parent_form'), 'name': call['callee'], 'binding': binding,
                'static_observations': 0, 'source_files': set(), 'examples': [],
                'native_runtime_verified': False,
                'meaning': 'Bound syntactic element; may be a property, index or command. Not an execution trace.'})
            entry['static_observations'] += 1
            entry['source_files'].add(filename)
            if len(entry['examples']) < 3:
                entry['examples'].append({'file': filename, 'expanded_line': call['expanded_line'],
                                          'definition_source': call.get('source'), 'ast_path': call['ast_path']})
        model_rows.append({'file': filename, 'source_sha256': identity['sha256'],
                           'model_sha256': sha(model_path)})
        if file_index % 60 == 0 or file_index == len(source_rows):
            print(f'Cross-checked script models: {file_index}/{len(source_rows)}', flush=True)
    require(dict(statuses) == scripts['compiler_status'], 'Compiler status totals are stale.')
    require(dict(effective_statuses) == scripts.get('effective_compiler_status', scripts['compiler_status']),
            'Effective compiler status totals are stale.')
    require(effective_call_count == scripts.get('effective_counts', scripts['counts'])['expanded_calls'],
            'Effective bound element totals are stale.')
    require(not missing_texts, f'{len(missing_texts)} literal @mes IDs are absent from localization.')
    reference_statuses = Counter(row['status'] for row in references['references'])
    require(dict(reference_statuses) == references['counts'] == scripts['reference_status_counts'],
            'Script transfer reference totals are inconsistent.')
    for row in references['references']:
        if row['status'] == 'resolved':
            require(row['target_file'] in source_rows, f'Resolved target file absent: {row}')

    verification = resource['verification']
    keys = verification['semantic_digest_keys']
    computed = hashlib.sha256(json.dumps({k: resource[k] for k in keys}, ensure_ascii=False,
                                         sort_keys=True, separators=(',', ':')).encode('utf-8')).hexdigest()
    require(computed == verification['semantic_sha256'], 'Resource catalogue semantic digest mismatch.')
    require(resource['counts'] == resource_diagnostics['counts'], 'Resource diagnostic counts are stale.')
    resource_resolutions = Counter(r['resolution'] for r in resource['references'])
    require(dict(resource_resolutions) == resource_diagnostics['reference_resolution_counts'],
            'Resource reference classifications are stale.')
    literal_voice_resources = sum(r['context'] == 'KOE' and r['resolution'] not in ('dynamic', 'missing')
                                  for r in resource['references'])
    require(voice_count == literal_voice_resources, 'Script call and resource voice reference counts differ.')
    require(len(resource['references']) == resource_diagnostics['static_reference_count'],
            'Resource reference total is stale.')
    for field, resolution in [('missing_literal_reference_ids', 'missing'),
                              ('unresolved_expression_reference_ids', 'dynamic')]:
        require([r['id'] for r in resource['references'] if r['resolution'] == resolution] == resource_diagnostics[field],
                f'Resource diagnostics contain stale {field}.')
    require(sha(BASE/resource['generator']['path']) == resource['generator']['sha256'],
            'Resource catalogue generator changed after verification.')
    require(verification['expected_counts_match'] and verification['source_hashes_match'],
            'Resource inventory or source hashes failed verification.')
    for name in ('count_mismatches', 'source_hash_mismatches', 'export_failures'):
        require(not resource_diagnostics[name], f'Resource diagnostics contain {name}.')
    strict_resources = verification['content_mode'] == 'full_rehash_and_png_validation'
    require(strict_resources, 'Resource report must come from --verify-content before freezing this foundation.')
    require(verification.get('voice_payloads_byte_identical_to_ovk') == resource['counts']['voice'],
            'Strict OVK-to-OGG payload comparison is incomplete.')
    for document, identity in resource['source_documents'].items():
        path = BASE/document
        if path.suffix in ('.ss', '.inc'):
            require(path.name in source_rows and identity['sha256'] == source_rows[path.name]['sha256'],
                    f'Resource/script source identity mismatch: {document}')
    for item in resource['resources'].values():
        semantics = item.get('structured_decode') if item['kind'] == 'tcc' else item.get('audio_semantics')
        if semantics:
            for kind in ('model', 'tool'):
                ref = semantics[kind]
                require(sha(BASE/ref['path']) == ref['sha256'], f'Structured resource {kind} is stale: {item["id"]}')
    compiler_evidence = read(BASE/'reference/verification/compiler-compat/report.json')
    require(compiler_evidence['normalized_comparisons']['scene_count'] == 228 and
            compiler_evidence['normalized_comparisons']['status_counts'] == {'same': 228},
            'Official/source compiler payload correspondence is incomplete.')
    native_evidence = read(MODEL/'native-probes.json')
    require(native_evidence['all_observation_checks_passed'] and not native_evidence['full_original_runtime_parity'],
            'Native fixture checks failed or overstate their scope.')
    require(sha(BASE/'tools/verify_native_probes.py') == native_evidence['tool_sha256'],
            'Native observation verification tool changed.')
    for entry in native_evidence['entries']:
        if entry.get('manifest'):
            manifest = BASE/entry['manifest']
            require(sha(manifest) == entry['manifest_sha256'], 'Native fixture manifest changed.')
            require(sha(manifest.parent/'result.json') == entry['result_sha256'], 'Native fixture result changed.')
    audio_evidence = read(MODEL/'audio-runtime-verification.json')
    require(audio_evidence['runtime_verified_for_tested_ranges'] and not audio_evidence['full_audio_runtime_parity'],
            'Audio fixture verification failed or overstates its scope.')
    require(sha(BASE/audio_evidence['tool']['path']) == audio_evidence['tool']['sha256'],
            'Audio observation verification tool changed.')

    gan_counts = {'animation_count': len(animations['animations']),
                  'set_count': sum(len(a['sets']) for a in animations['animations'].values()),
                  'frame_count': sum(len(s['frames']) for a in animations['animations'].values() for s in a['sets'])}
    for key, value in gan_counts.items():
        require(animations['verification'][key] == value, f'GAN total mismatch: {key}')
    require(animations['verification']['all_source_bytes_round_trip'], 'GAN round-trip verification failed.')
    require(animations['verification']['siglus_ssu_every_frame_cross_check'], 'GAN frame cross-check incomplete.')
    require(resource['counts']['gan_frames'] == gan_counts['frame_count'], 'Resource/GAN counts differ.')
    gan_resources = {r['name'].casefold(): r for r in resource['resources'].values() if r['kind'] == 'gan'}
    require(set(gan_resources) == set(animations['animations']), 'Resource/GAN filename sets differ.')
    animation_sha = sha(BASE/'assets/direction/animations.json')
    require(resource['counts']['gan'] == gan_counts['animation_count'] and
            resource['counts']['gan_sets'] == gan_counts['set_count'], 'Resource/GAN file or set counts differ.')
    for name, entry in gan_resources.items():
        require(entry['provenance']['sha256'] == animation_sha, f'GAN resource points to a stale frame library: {name}')
        if name in animations['animations']:
            sets = animations['animations'][name]['sets']
            require(entry['set_count'] == len(sets) and
                    entry['frame_count'] == sum(len(s['frames']) for s in sets), f'GAN per-file totals differ: {name}')
            require([s['duration_ms'] for s in entry['sets']] == [s['duration_ms'] for s in sets],
                    f'GAN per-set durations differ: {name}')

    for identity in opening['sources']:
        path = (BASE/'reference/original/config/Gameexe.ini' if identity['file'] == 'Gameexe.ini'
                else SOURCE/identity['file'])
        require(sha(path) == identity['sha256'], f'Opening source hash mismatch: {identity["file"]}')
    messages = [step for step in opening['steps'] if step['kind'] == 'message']
    require(len(messages) == opening['coverage']['message_count'] == 85, 'Opening message count differs.')
    require(len(opening['steps']) == opening['coverage']['event_count'], 'Opening event count differs.')
    require([m['node_id'] for m in messages] == [n['id'] for n in story['nodes']],
            'Opening timeline and story order differ.')
    require(not opening['coverage']['unresolved_visual'], 'Opening still contains unclassified visual source lines.')

    for entry in instructions.values():
        entry['source_files'] = sorted(entry['source_files'])
    save(MODEL/'bound-element-inventory.json', {
        'version': 1, 'scope': 'Static typed compiler element observations across all sources; no original engine execution.',
        'profile': scripts['const_profile'], 'binding_count': len(instructions),
        'all_sources_fully_bound': all(s in ('typed_ast', 'preprocessor_definitions') for s in effective_statuses),
        'unadapted_files_with_diagnostics': [f['file'] for f in failed_frontends],
        'compatibility_adapters': compatibility_adapters,
        'elements': sorted(instructions.values(), key=lambda e: (str(e['parent_form']), e['name'], str(e['binding'])))})
    save(MODEL/'verification-case-index.json', {'version': 1, 'source': str(plan_path.relative_to(BASE)),
        'source_sha256': sha(plan_path), 'cases': cases,
        'boundary': 'Index of planned specifications only; this tool does not collect original-engine observations or certify their completion.'})
    report = {
        'schema_version': 2,
        'integrity_ok': not errors,
        'full_faithfulness_ready': False,
        'status_meanings': {
            'integrity_ok': 'Stored model identities, cross-catalog totals and strict resource checks agree.',
            'full_faithfulness_ready': 'Requires full control-flow semantics, native verification and replay equivalence; not implied by static parsing.'},
        'scripts': {'source_files': len(source_files), 'source_extensions': scripts['source_extensions'],
                    'compiler_version': scripts['compiler_version'], 'const_profile': scripts['const_profile'],
                    'compiler_status': dict(statuses), 'counts': scripts['counts'],
                    'original_engine_profile': 'unknown',
                    'effective_compiler_status': dict(effective_statuses),
                    'effective_counts': scripts.get('effective_counts', scripts['counts']),
                    'compatibility_adapters': compatibility_adapters,
                    'failed_frontends': failed_frontends, 'transfer_observations': dict(reference_statuses),
                    'diagnostics': script_diagnostics['diagnostics'], 'bound_element_bindings': len(instructions)},
        'text': {'localization_tables': len(tables), 'global_id_entries': len(texts),
                 'literal_source_message_calls': message_count-len(nonliteral_messages),
                 'distinct_source_text_ids': len(seen_ids), 'nonliteral_message_calls': nonliteral_messages,
                 'missing_texts': missing_texts, 'raw_voice_calls': voice_count,
                 'noncall_macro_parameter_references': dict(noncall_parameter_references),
                 'boundary': 'Templates and source callsites only; branch conditions, name substitutions and voice pairing remain runtime concerns.'},
        'resources': {'counts': resource['counts'], 'verification': verification,
                      'reference_resolution_counts': resource_diagnostics['reference_resolution_counts'],
                      'missing_literals': len(resource_diagnostics['missing_literal_reference_ids']),
                      'dynamic_expressions': len(resource_diagnostics['unresolved_expression_reference_ids']),
                      'gan_default_image_diagnostics': resource_diagnostics['gan_default_image_diagnostics'],
                      'boundary': 'Missing static names are not proven reachable failures; dynamic bindings remain expressions.'},
        'gan': {**gan_counts, 'verification': animations['verification']},
        'opening_sample': {'messages': len(messages), 'events': len(opening['steps']),
                           'unclassified_visual_source_lines': len(opening['coverage']['unresolved_visual']),
                           'original_runtime_comparison_complete': False},
        'verification_plan': {'source': str(plan_path.relative_to(BASE)), 'sha256': sha(plan_path),
                              'planned_cases': len(cases), 'runtime_results_collected_by_this_tool': False},
        'resolved_evidence': {str(p.relative_to(BASE)): sha(p) for p in [
            BASE/'reference/verification/compiler-compat/report.json', MODEL/'tone-curves.json',
            MODEL/'audio-semantics.json', MODEL/'audio-runtime-verification.json', MODEL/'property-events-native.json',
            MODEL/'system-routes.json', MODEL/'native-probes.json']},
        'pending_gates': ['Dynamic control-flow and state-dependent resource evaluation in the full remake VM',
                          'Full engine command semantics, including async property events and non-crossfade wipes',
                          'GPU tone-curve sampling precision, weather attribution and exact compositing',
                          'Input priority, broader persistence and rollback merge rules, and audio edge cases',
                          'Original-engine observation cases in docs/design/verification-plan.md',
                          '16:9 per-resource adaptation specifications and full runtime VM implementation'],
        'source_model_fingerprint': hashlib.sha256(json.dumps(model_rows, sort_keys=True).encode('utf-8')).hexdigest(),
        'inputs': {str(path.relative_to(BASE)): sha(path) for path in [MODEL/'script-catalog.json',
                   MODEL/'resource-catalog.json', BASE/'assets/direction/animations.json', BASE/'assets/direction/opening.json']},
        'errors': errors,
    }
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--write-baseline', action='store_true', help='Also save a compact tracked design checkpoint.')
    args = parser.parse_args()
    report = check_foundation()
    save(MODEL/'foundation-status.json', report)
    if args.write_baseline and report['integrity_ok']:
        baseline = {k: report[k] for k in ('schema_version', 'integrity_ok', 'full_faithfulness_ready',
                    'scripts', 'text', 'gan', 'opening_sample', 'verification_plan', 'resolved_evidence', 'pending_gates', 'source_model_fingerprint')}
        baseline['resources'] = {k: report['resources'][k] for k in ('counts', 'reference_resolution_counts',
                                  'missing_literals', 'dynamic_expressions')}
        baseline['resources']['verification'] = report['resources']['verification']
        save(BASE/'docs/design/coverage.json', baseline)
    print(json.dumps({k: report[k] for k in ('integrity_ok', 'full_faithfulness_ready', 'errors')}, ensure_ascii=False, indent=2))
    raise SystemExit(0 if report['integrity_ok'] else 1)


if __name__ == '__main__':
    main()
