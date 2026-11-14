"""Check saved native H observations, retaining finite experimental boundaries."""
from __future__ import annotations

import hashlib
import json
from pathlib import Path

BASE = Path(__file__).resolve().parents[1]
RUNS = BASE/'reference/verification/harness-v1/runs'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def observation(name):
    folder = RUNS/name
    manifest = json.loads((folder/'manifest.json').read_text())
    result = json.loads((folder/'result.json').read_text())
    assert manifest['evidence_mode'] == 'H'
    assert manifest['original_inputs_unchanged']
    assert manifest['original_hashes_before'] == manifest['original_hashes_after']
    assert result['status'] == 'complete_marker_observed'
    assert result['Z'][1999] == manifest['complete_marker']['value']
    if 'input_snapshot' in manifest:
        for path, expected in manifest['input_snapshot'].items():
            assert sha(folder/path) == expected, (name, path)
    raw = folder/'global.sav'
    if not raw.exists():
        raw = folder/'game/savedata_zh/global.sav'
    assert raw.exists() and sha(raw) == result['global_sha256']
    return result['Z'], {'fixture': name, 'evidence_mode': 'H',
                         'manifest': str((folder/'manifest.json').relative_to(BASE)),
                         'manifest_sha256': sha(folder/'manifest.json'),
                         'result_sha256': sha(folder/'result.json'),
                         'native_global_archive': str(raw.relative_to(BASE)),
                         'engine_sha256': manifest['original_hashes_before']['SiglusEngine_Steam.exe']}


def main():
    entries = []
    z, identity = observation('vm-basic-v3')
    expected = {1700: -2, 1701: -1, 1702: -2, 1703: 1, 1704: -4, 1705: -2147483648,
                1712: 1, 1714: 2, 1720: 10, 1721: 0, 1722: 0, 1723: 0,
                1730: 1, 1731: 1, 1732: 2, 1741: -1, 1742: 12}
    assert all(z[k] == v for k, v in expected.items())
    entries.append({**identity, 'case_ids': ['VE-VM-001'], 'variant': 'scalar_and_boolean_evaluation',
        'status': 'specified_for_tested_variants', 'observed': {str(k): z[k] for k in expected},
        'conclusions': ['Negative division truncates toward zero in the tested cases; remainder follows dividend sign.',
                        'The tested signed right shift is arithmetic; i32 maximum plus one wraps to i32 minimum.',
                        'Both RHS functions execute for 0 && f() and 1 || f(), including if conditions.',
                        'The subtraction operands with side effects execute left then right.',
                        'Switch does not fall through; fresh tested A/C/F bank elements read zero.'],
        'remaining': ['All untested operators and extreme division/shift cases, function argument order, locals and stack limits.']})
    for fixture, kind in [('save-banks-v2', 'manual'), ('quick-banks-v2', 'quick')]:
        _, initial = observation(fixture+'/phase1')
        z, identity = observation(fixture+'/phase2')
        expected = {**dict(zip(range(1700, 1708), [11, 12, 13, 14, 15, 16, 117, 118])),
                    1710: 1, 1711: 0, 1712: 1, 1713: 0, 1720: 1,
                    1740: 17, 1741: 27, 1742: 177, 1743: 155, 1744: 37}
        assert all(z[k] == v for k, v in expected.items()), fixture
        entries.append({**identity, 'setup': initial, 'case_ids': ['VE-SAVE-001', 'VE-SAVE-002', 'VE-SAVE-004'],
            'variant': kind+'_load_after_process_restart', 'status': 'specified_for_tested_variants',
            'observed': {str(k): z[k] for k in expected},
            'conclusions': ['A-F, S and namae_local restore the saved values.',
                            'G, Z, M and namae_global retain the values written immediately before loading.',
                            'The tested load resumes after savepoint, rather than after the save command.',
                            'Tested front object0/object100 x/TR and back object0 x restore from the slot.'],
            'remaining': ['Other load flags, history/selection rollback, child trees, GAN/events/counters, audio and collection trigger points.']})
    z, identity = observation('system-routes-v1')
    assert z[1902] == 10 and z[1903] == 110
    entries.append({**identity, 'case_ids': ['VE-CFG-001'], 'variant': 'configured_save_load_targets',
        'status': 'specified_for_tested_variants', 'observed': {'after_save_target': z[1902], 'after_load_target': z[1903]},
        'conclusions': ['Native call_save_menu and call_load_menu enter their configured scene/label and return.'],
        'remaining': ['Natural UI routes and the original missing save scene error are bounded by the separate static route analysis.']})
    z, identity = observation('property-events-v3')
    assert z[1598] == 255 and z[1599] == 0
    assert all(v == 255 for v in z[1640:1651]) and all(v == 100 for v in z[1660:1671])
    assert z[1760] == 1 and z[1770] == 0
    assert all(active == int(t < 1000) for t, active in zip(z[1600:1611], z[1760:1771]))
    assert z[1750] < 50 and 1000 <= z[1751] < 1250
    entries.append({**identity, 'case_ids': ['VE-GFX-004', 'VE-TIME-001', 'VE-AUDIO-002'],
        'variant': 'property_target_and_event_lifetime', 'status': 'specified_for_tested_variants',
        'observed': {'plain_tr_after_999': z[1598], 'plain_tr_after_minus250': z[1599],
                     'elapsed_ms': z[1600:1611], 'event_active': z[1760:1771],
                     'plain_tr_getter': z[1640:1651], 'plain_x_getter': z[1660:1671],
                     'stop_return_ms': z[1750], 'stop_then_wait_total_ms': z[1751]},
        'conclusions': ['Plain TR assignment clamps to [0,255]; the getter immediately reports the event target.',
                        'The event remains active until its measured duration despite the getter already reporting its endpoint.',
                        'BGM stop(1000) returns asynchronously; the following wait overlaps the fade.'],
        'remaining': ['Current interpolated values/pixels, delay and easing runtime samples, skip and pause clocks, audible fade curve.']})
    negative = RUNS/'property-events-v2'
    assert (negative/'failure.png').exists() and not (negative/'result.json').exists()
    entries.append({'case_ids': ['VE-BUILD-001', 'VE-GFX-004'], 'variant': 'unimplemented_intevent_code13',
        'status': 'expected_rejection_recorded', 'evidence_mode': 'H+static',
        'screenshot_sha256': sha(negative/'failure.png'),
        'manifest_sha256': sha(negative/'manifest.json'),
        'conclusions': ['Generic SSU metadata allows get_event_value; this engine dispatch lacks code13.',
                        'The probe produced an intevent error dialog and no completion marker. Its partial values are not accepted.'],
        'remaining': ['The error screenshot has missing CJK glyphs; exact dispatch identity is established by the native code evidence.']})
    report = {'schema_version': 1, 'evidence_mode': 'H', 'tool_sha256': sha(Path(__file__).resolve()),
              'entries': entries, 'all_observation_checks_passed': True,
              'full_original_runtime_parity': False,
              'boundary': 'Finite minimal probes on the supplied EXE/Wine build; not every original route or all verification-plan variants.'}
    output = BASE/'reference/model/native-probes.json'
    output.write_text(json.dumps(report, ensure_ascii=False, indent=2)+'\n')
    print(json.dumps({'checked_entries': len(entries), 'all_observation_checks_passed': True,
                      'full_original_runtime_parity': False}, indent=2))


if __name__ == '__main__':
    main()
