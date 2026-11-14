#!/usr/bin/env python3
"""Audit CLANNAD BGM metadata against the identified native PE, NWA and WAV.

Reads the official installation without executing it. Writes only the requested
JSON report. Native claims are pinned to one SHA-256; a different engine fails
closed rather than inheriting these recovered offsets/semantics.
"""
from __future__ import annotations

import argparse
from collections import Counter
import hashlib
import importlib.metadata
import json
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys
import wave


BASE = Path(__file__).resolve().parents[1]
KNOWN_ENGINE_SHA256 = '116a1b6ab5902bb6dc49e25086b1ef6f07d941dbb090b497fb7a158e997dea2d'
NWA_HEADER = struct.Struct('<HHIiiIIIIIII')
NWA_FIELDS = ('channels', 'bits_per_sample', 'sample_rate_hz', 'pack_mode',
              'zero_mode', 'unit_count', 'decoded_pcm_bytes', 'packed_bytes',
              'scalar_sample_count', 'unit_scalar_samples', 'last_scalar_samples',
              'last_packed_bytes')
BGM_PATTERN = re.compile(
    r'^#BGM\.(\d+)\s*=\s*"([^"]*)"\s*,\s*"([^"]*)"\s*,\s*'
    r'(-?\d+)\s*,\s*(-?\d+)\s*,\s*(-?\d+)\s*$', re.I)
NATIVE_FRAGMENTS = (
    ('native.config_bgm', 0x693EC9, 0x693FB1,
     'BGM strings then three signed integers are parsed in order; raw numeric '
     'fields occupy +0xA48B8C/+0xA48B90/+0xA48B94 at entry stride 60. '
     'The second raw value equal to zero triggers the end-position diagnostic.'),
    ('native.bgm_resolve_range', 0x603F70, 0x6040C2,
     'Caller start_pos -1 selects config field 1; config fields 2/3 reach '
     'the range setter through 0x603800.'),
    ('native.range_setter_call', 0x603E73, 0x603EB5,
     'Passes start/end/loop to 0x6DF2C0 separately from loop-enable and fade.'),
    ('native.wave_format', 0x6DE54D, 0x6DE604,
     'Stream +4/+8/+12 become WAVEFORMATEX channels/bits/rate; '
     'block alignment is channels*bits/8. Stream +16 is decoded byte length.'),
    ('native.range_clamp_and_frame_unit', 0x6DF31E, 0x6DF3C8,
     'N = decoded bytes/(channels*(bits/8)); end=-1 selects N, otherwise '
     'end is clamped to [0,N]. Start and loop independently clamp to [0,end]. '
     'The three frame positions multiply by block alignment into +0x2C/+0x30/+0x34.'),
    ('native.initial_seek', 0x6DF0D0, 0x6DF108,
     'Seeks the stream to the initial byte position and primes the playback buffer.'),
    ('native.read_end_and_loop', 0x6DEAD0, 0x6DEB75,
     'Each read is capped by end-current. With loop enabled and loop<end, '
     'an underfilled output buffer seeks to the loop byte position and continues. '
     'Therefore end is exclusive; loop is a restart position, not loop length.'),
    ('native.nwa_stream_open', 0x6E0D30, 0x6E0D83,
     'C_nwa_stream open copies decoded channels/bits/rate/byte length into '
     'the common stream fields. RTTI-backed vtable starts at 0xB0506C.'),
    ('native.nwa_read_seek_tell', 0x6E0DF0, 0x6E0EA1,
     'NWA read converts requested bytes to frame count and back; '
     'seek/tell convert by block alignment, preserving the common byte API.'),
    ('native.pcm_counts', 0x693FB1, 0x694043,
     'Reads #PCMCH.CNT and #PCMEVENT.CNT into separate native configuration fields.'),
    ('native.pcm_count_defaults', 0x68BB2C, 0x68BB48,
     'Default initializer writes 16 independently to PCMCH and PCMEVENT counts.'),
    ('native.object_defaults', 0x68AF4A, 0x68AF77,
     'Default count is 256. For all 1024 capacity entries of stride 8, '
     'use/save are both 1, space_hide=0, object_disp_no=-1.'),
    ('native.object_save_config', 0x6922DA, 0x69230F,
     'Individual SAVE config writes boolean at object_config[index*8+0x1E77D].'),
    ('native.object_save_range_config', 0x692437, 0x692487,
     'Range SAVE config writes the same field for an inclusive index range.'),
    ('native.object_use_save_gate', 0x5F1120, 0x5F1187,
     'A guarded object traversal tests USE and SAVE before invoking an object '
     'routine. This confirms configuration eligibility, not serialized field completeness.'),
)


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def file_sha(path: Path) -> str:
    h = hashlib.sha256()
    with path.open('rb') as f:
        for block in iter(lambda: f.read(1024 * 1024), b''):
            h.update(block)
    return h.hexdigest()


def display_path(path: Path) -> str:
    try:
        return str(path.resolve().relative_to(BASE))
    except ValueError:
        return str(path.resolve())


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def parse_configuration(path: Path) -> tuple[list[dict], dict]:
    entries = []
    settings = {}
    for lineno, line in enumerate(path.read_text(encoding='utf-8-sig').splitlines(), 1):
        text = line.strip()
        if not text or text.startswith('//'):
            continue
        m = BGM_PATTERN.fullmatch(text)
        if m:
            index, logical, resource, first, second, third = m.groups()
            entries.append({
                'index': int(index, 10), 'logical_name': logical, 'resource_name': resource,
                'raw': {'start': int(first, 10), 'end': int(second, 10),
                        'loop_restart': int(third, 10)},
                'raw_lexemes': [first, second, third],
                'source': {'path': display_path(path), 'line': lineno, 'text': line},
            })
        elif text.upper().startswith('#BGM.') and not text.upper().startswith('#BGM.CNT'):
            raise ValueError(f'Unparsed BGM entry at {path}:{lineno}: {text}')
        elif '=' in text:
            key, value = (part.strip() for part in text.split('=', 1))
            if (key.upper().startswith(('#CONFIG.VOLUME.', '#CONFIG.BGMFADE', '#CHRKOE.',
                                        '#OBJECT.')) or key.upper() in
                    {'#BGM.CNT', '#PCMCH.CNT', '#PCMEVENT.CNT', '#SE.CNT', '#OBJECT.CNT'}):
                settings.setdefault(key.upper(), []).append({'line': lineno, 'value': value})
    entries.sort(key=lambda e: e['index'])
    expected = int(settings['#BGM.CNT'][-1]['value'], 10)
    require(len(entries) == expected, f'BGM count {len(entries)} != configured {expected}')
    require([e['index'] for e in entries] == list(range(expected)), 'BGM indexes not contiguous')
    for field in ('logical_name', 'resource_name'):
        require(len({e[field].casefold() for e in entries}) == len(entries), f'Duplicate {field}')
    return entries, settings


def effective_range(raw: dict, total_frames: int) -> dict:
    """Recovered integer behavior at VA 0x6DF31E..0x6DF3C0 (not a heuristic)."""
    end = total_frames if raw['end'] == -1 else max(0, min(raw['end'], total_frames))
    start = max(0, min(raw['start'], end))
    loop = max(0, min(raw['loop_restart'], end))
    return {'start_frame': start, 'end_frame_exclusive': end,
            'loop_restart_frame': loop, 'initial_frame_count': end - start,
            'loop_frame_count': end - loop, 'productive_loop': loop < end}


class PEImage:
    def __init__(self, data: bytes):
        require(data[:2] == b'MZ', 'Not a PE file')
        pos = struct.unpack_from('<I', data, 0x3C)[0]
        require(data[pos:pos + 4] == b'PE\0\0', 'Invalid PE signature')
        self.machine, count = struct.unpack_from('<HH', data, pos + 4)
        opt_size = struct.unpack_from('<H', data, pos + 20)[0]
        opt = pos + 24
        require(struct.unpack_from('<H', data, opt)[0] == 0x10B, 'Expected PE32')
        self.image_base = struct.unpack_from('<I', data, opt + 28)[0]
        self.sections = []
        for i in range(count):
            off = opt + opt_size + i * 40
            name = data[off:off + 8].split(b'\0')[0].decode('ascii')
            virtual_size, rva, size, file_off = struct.unpack_from('<IIII', data, off + 8)
            self.sections.append({'name': name, 'va': self.image_base + rva,
                                  'virtual_size': virtual_size, 'file_size': size,
                                  'file_offset': file_off})
        self.data = data

    def offset(self, va: int) -> int:
        for section in self.sections:
            if section['va'] <= va < section['va'] + section['file_size']:
                return section['file_offset'] + va - section['va']
        raise ValueError(f'VA not mapped in PE: {va:#x}')

    def bytes_at(self, start: int, end: int) -> bytes:
        return self.data[self.offset(start):self.offset(end - 1) + 1]


def native_evidence(path: Path) -> dict:
    data = path.read_bytes()
    require(sha(data) == KNOWN_ENGINE_SHA256,
            'Engine hash is not the audited build; native contract must be re-audited')
    pe = PEImage(data)
    require(pe.machine == 0x14C and pe.image_base == 0x400000, 'Unexpected native target')
    objdump = shutil.which('objdump')
    require(objdump is not None, 'objdump is required to retain reproducible native evidence')
    fragments = []
    for evidence_id, start, end, fact in NATIVE_FRAGMENTS:
        raw = pe.bytes_at(start, end)
        result = subprocess.run([objdump, '-d', '-Mintel', f'--start-address={start:#x}',
                                 f'--stop-address={end:#x}', str(path)],
                                capture_output=True, text=True, check=True)
        instructions = [line.strip() for line in result.stdout.splitlines()
                        if re.match(r'^\s*[0-9a-f]+:\s', line)]
        require(bool(instructions), f'No disassembly for {evidence_id}')
        fragments.append({'id': evidence_id, 'va_start': f'0x{start:08X}',
                          'va_end_exclusive': f'0x{end:08X}',
                          'file_offset': pe.offset(start), 'byte_count': len(raw),
                          'sha256': sha(raw), 'fact': fact, 'disassembly': instructions})
    vtable = struct.unpack('<7I', pe.bytes_at(0xB0506C, 0xB0506C + 28))
    require(vtable[1:6] == (0x6E0D30, 0x6E0D90, 0x6E0DF0, 0x6E0E30, 0x6E0E70),
            'NWA stream vtable differs')
    rtti_name = b'.?AVC_nwa_stream@NT3@@\0'
    require(pe.bytes_at(0xB943C4, 0xB943C4 + len(rtti_name)) == rtti_name,
            'NWA stream RTTI name differs')
    return {'path': display_path(path), 'sha256': sha(data), 'machine': 'i386',
            'image_base': '0x00400000', 'status': 'native_static_confirmed_for_this_build',
            'runtime_verified': False, 'fragments': fragments,
            'nwa_stream': {'rtti_name': '.?AVC_nwa_stream@NT3@@',
                           'rtti_type_descriptor_va': '0x00B943BC',
                           'vtable_va': '0x00B0506C',
                           'vtable_entries': [f'0x{x:08X}' for x in vtable]},
            'objdump_version': subprocess.run([objdump, '--version'], capture_output=True,
                                             text=True, check=True).stdout.splitlines()[0]}


def object_and_pcm_configuration(path: Path, settings: dict) -> dict:
    count = int(settings.get('#OBJECT.CNT', [{'value': '256'}])[-1]['value'], 10)
    require(0 <= count <= 1024, 'Object count outside audited native capacity')
    objects = [{'index': i, 'use': True, 'save': True, 'space_hide': False,
                'object_disp_no': -1} for i in range(count)]
    pattern = re.compile(r'^#OBJECT\.(\d+)(?:-(\d+))?\.(USE|SAVE|SPACE_HIDE|OBJECT_DISP_NO)\s*=\s*(-?\d+)\s*$', re.I)
    overrides = []
    for line, text in enumerate(path.read_text(encoding='utf-8-sig').splitlines(), 1):
        m = pattern.fullmatch(text.strip())
        if not m:
            continue
        first, last, key, value = m.groups()
        lo, hi = int(first, 10), int(last if last else first, 10)
        key, value = key.lower(), int(value, 10)
        require(0 <= lo <= hi < count, f'Invalid object config range at line {line}')
        normalized = value if key == 'object_disp_no' else value != 0
        for i in range(lo, hi + 1):
            objects[i][key] = normalized
        overrides.append({'line': line, 'first': lo, 'last_inclusive': hi,
                          'field': key, 'raw_value': value, 'value': normalized})
    eligible = [o['index'] for o in objects if o['use'] and o['save']]
    ranges = []
    for i in eligible:
        if ranges and ranges[-1][1] + 1 == i:
            ranges[-1][1] = i
        else:
            ranges.append([i, i])
    pcm = {}
    for key in ('#PCMCH.CNT', '#PCMEVENT.CNT'):
        assigned = settings.get(key, [])
        pcm[key] = {'native_default': 16,
                    'effective_count': int(assigned[-1]['value'], 10) if assigned else 16,
                    'config_assignments': assigned,
                    'status': 'native_static_confirmed_for_this_build'}
    return {'pcm': pcm,
            'objects': {'status': 'native_static_confirmed_for_this_build',
                        'native_capacity': 1024, 'native_default_count': 256,
                        'native_default': {'use': True, 'save': True, 'space_hide': False,
                                           'object_disp_no': -1},
                        'effective_count': count, 'effective_use_and_save_ranges_inclusive': ranges,
                        'overrides_in_file_order': overrides,
                        'object_100': objects[100] if count > 100 else None,
                        'boundary': 'Configuration eligibility only. Child fields, GAN, audio, '
                                    'timers and native snapshot contents are not established here.'}}


def inspect_audio(entry: dict, source_dir: Path, wav_dir: Path, decoder) -> dict:
    source_map = {p.name.casefold(): p for p in source_dir.glob('*') if p.is_file()}
    wav_map = {p.name.casefold(): p for p in wav_dir.glob('*') if p.is_file()}
    nwa_path = source_map.get((entry['resource_name'] + '.nwa').casefold())
    wav_path = wav_map.get((entry['resource_name'] + '.wav').casefold())
    require(nwa_path is not None, f'Missing NWA: {entry["resource_name"]}')
    require(wav_path is not None, f'Missing WAV: {entry["resource_name"]}')
    nwa_bytes = nwa_path.read_bytes()
    require(len(nwa_bytes) >= NWA_HEADER.size, f'Truncated NWA {nwa_path}')
    header = dict(zip(NWA_FIELDS, NWA_HEADER.unpack_from(nwa_bytes)))
    channels, bits, rate = (header[k] for k in ('channels', 'bits_per_sample', 'sample_rate_hz'))
    require(channels in (1, 2) and bits == 16 and rate > 0, f'Unexpected NWA format {nwa_path}')
    alignment = channels * (bits // 8)
    require(header['decoded_pcm_bytes'] % alignment == 0, f'Unaligned decoded size {nwa_path}')
    frames = header['decoded_pcm_bytes'] // alignment
    require(header['scalar_sample_count'] == frames * channels, f'NWA scalar count mismatch {nwa_path}')
    units = header['unit_count']
    unit_samples = (units - 1) * header['unit_scalar_samples'] + header['last_scalar_samples'] if units else 0
    require(unit_samples == header['scalar_sample_count'], f'NWA unit count mismatch {nwa_path}')
    require(header['packed_bytes'] == len(nwa_bytes), f'NWA packed size mismatch {nwa_path}')
    table_end = NWA_HEADER.size + 4 * units
    require(table_end <= len(nwa_bytes), f'NWA offset table truncated {nwa_path}')
    offsets = struct.unpack_from(f'<{units}I', nwa_bytes, NWA_HEADER.size)
    require(all(a < b for a, b in zip(offsets, offsets[1:])), f'NWA offsets not increasing {nwa_path}')
    require(bool(offsets) and offsets[0] == table_end, f'Unexpected NWA first unit offset {nwa_path}')
    require(offsets[-1] + header['last_packed_bytes'] <= len(nwa_bytes), f'NWA final unit overflow {nwa_path}')
    with wave.open(str(wav_path), 'rb') as wav:
        require(wav.getcomptype() == 'NONE', f'Expected PCM WAV: {wav_path}')
        require((wav.getnchannels(), wav.getsampwidth() * 8, wav.getframerate(), wav.getnframes()) ==
                (channels, bits, rate, frames), f'NWA/WAV format or frame mismatch {wav_path}')
        wav_pcm_hash = hashlib.sha256()
        wav_pcm_bytes = 0
        for block in iter(lambda: wav.readframes(262144), b''):
            wav_pcm_hash.update(block)
            wav_pcm_bytes += len(block)
    require(wav_pcm_bytes == header['decoded_pcm_bytes'], f'WAV payload size mismatch {wav_path}')
    pcm_equal = None
    decoded_hash = None
    if decoder is not None:
        pcm, _ = decoder(nwa_bytes)
        require(len(pcm) == wav_pcm_bytes, f'Decoder PCM size mismatch {nwa_path}')
        decoded_hash = sha(pcm)
        pcm_equal = decoded_hash == wav_pcm_hash.hexdigest()
        require(pcm_equal, f'NWA decoder PCM differs from reference WAV: {nwa_path}')
    effective = effective_range(entry['raw'], frames)
    effective.update({
        'start_byte': effective['start_frame'] * alignment,
        'end_byte_exclusive': effective['end_frame_exclusive'] * alignment,
        'loop_restart_byte': effective['loop_restart_frame'] * alignment,
        'start_seconds': effective['start_frame'] / rate,
        'end_seconds': effective['end_frame_exclusive'] / rate,
        'loop_restart_seconds': effective['loop_restart_frame'] / rate,
        'initial_seconds': effective['initial_frame_count'] / rate,
        'loop_seconds': effective['loop_frame_count'] / rate,
    })
    require(0 <= effective['start_frame'] <= effective['end_frame_exclusive'] <= frames,
            f'Invalid normalized range {entry["logical_name"]}')
    require(0 <= effective['loop_restart_frame'] < effective['end_frame_exclusive'],
            f'Non-productive loop in original configuration: {entry["logical_name"]}')
    return {**entry,
            'nwa': {'path': display_path(nwa_path), 'sha256': sha(nwa_bytes), 'header': header,
                    'frame_count': frames, 'block_align_bytes': alignment,
                    'duration_seconds': frames / rate,
                    'last_unit_trailing_bytes': len(nwa_bytes) - offsets[-1] - header['last_packed_bytes']},
            'wav': {'path': display_path(wav_path), 'sha256': file_sha(wav_path),
                    'pcm_sha256': wav_pcm_hash.hexdigest(), 'frame_count': frames,
                    'duration_seconds': frames / rate},
            'effective': effective,
            'verification': {'headers_and_lengths_match': True, 'block_offsets_valid': True,
                             'fresh_nwa_decode_pcm_matches_wav': pcm_equal,
                             'fresh_decode_pcm_sha256': decoded_hash,
                             'native_range_contract': 'native_static_confirmed_for_this_build',
                             'runtime_loop_observed': False}}


def self_test() -> None:
    cases = [((10, 99999999, 20), (10, 10000, 20)),
             ((-2, -1, -4), (0, 10000, 0)),
             ((500, 100, 300), (100, 100, 100)),
             ((0, -2, 50), (0, 0, 0)),
             ((500, 1000, 0), (500, 1000, 0))]
    for raw, expected in cases:
        got = effective_range(dict(zip(('start', 'end', 'loop_restart'), raw)), 10000)
        assert tuple(got[k] for k in ('start_frame', 'end_frame_exclusive', 'loop_restart_frame')) == expected
    sample = '#BGM.004 = "BGM03A", "BGM03A", 00000000, 99999999, 00213325'
    m = BGM_PATTERN.fullmatch(sample)
    assert m and tuple(int(x, 10) for x in m.groups()[-3:]) == (0, 99999999, 213325)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--game', type=Path, default=BASE.parent / '【官方中文】CLANNAD')
    parser.add_argument('--config', type=Path, default=BASE / 'reference/original/config/Gameexe.ini')
    parser.add_argument('--wav-dir', type=Path, default=BASE / 'reference/original/audio/bgm')
    parser.add_argument('--output', type=Path, default=BASE / 'reference/model/audio-semantics.json')
    parser.add_argument('--headers-only', action='store_true', help='Do not re-decode NWA PCM; report this as unverified')
    parser.add_argument('--self-test', action='store_true', help='Run range/decimal parsing regressions before audit')
    args = parser.parse_args()
    if args.self_test:
        self_test()
    entries, settings = parse_configuration(args.config)
    native = native_evidence(args.game / 'SiglusEngine_Steam.exe')
    decoder = None
    decoder_identity = None
    if not args.headers_only:
        import siglus_ssu.sound as sound
        decoder = sound.decode_nwa_to_pcm_bytes
        decoder_identity = {'package': 'siglus-ssu', 'version': importlib.metadata.version('siglus-ssu'),
                            'sound_py_sha256': file_sha(Path(sound.__file__)),
                            'native_acceleration': sound.native_accel is not None}
        if sound.native_accel is not None:
            decoder_identity['native_accel_sha256'] = file_sha(Path(sound.native_accel.__file__))
    tracks = [inspect_audio(e, args.game / 'bgm', args.wav_dir, decoder) for e in entries]
    result = {
        'schema_version': 1,
        'tool': {'path': display_path(Path(__file__)), 'sha256': file_sha(Path(__file__))},
        'config': {'path': display_path(args.config), 'sha256': file_sha(args.config)},
        'native_engine': native, 'decoder': decoder_identity,
        'semantic_contract': {
            'status': 'native_static_confirmed_for_this_build', 'runtime_verified': False,
            'config_order': ['logical_name', 'resource_name', 'initial_start_frame',
                             'end_frame_exclusive', 'loop_restart_frame'],
            'position_unit': 'PCM sample frame (one sample per channel)',
            'nwa_sample_cnt_unit': 'scalar interleaved samples, not frames',
            'conversion': 'byte_position = frame_position * channels * bits_per_sample / 8',
            'end_minus_one': 'decoded total frame count',
            'end_99999999': 'ordinary oversized integer clamped to total frames; not a separate sentinel',
            'start_clamp': '[0, effective_end]', 'loop_restart_clamp': '[0, effective_end]',
            'loop_is_independent_of_initial_start': True,
            'scope': 'Range and read-loop mechanism only; audible seamlessness, latency, ducking and runtime behavior remain separate.',
        },
        'settings': settings,
        'configuration_resolution': object_and_pcm_configuration(args.config, settings),
        'summary': {'bgm_count': len(tracks),
                    'source_formats': dict(Counter(f'{t["nwa"]["header"]["sample_rate_hz"]}Hz/'
                                                   f'{t["nwa"]["header"]["channels"]}ch/'
                                                   f'{t["nwa"]["header"]["bits_per_sample"]}bit' for t in tracks)),
                    'all_headers_and_lengths_match': True,
                    'all_fresh_decodes_match_reference_wav': True if decoder else None,
                    'all_ranges_valid': True, 'runtime_verified': False},
        'tracks': tracks,
    }
    args.output.parent.mkdir(parents=True, exist_ok=True)
    temporary = args.output.with_suffix(args.output.suffix + '.tmp')
    temporary.write_text(json.dumps(result, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
    temporary.replace(args.output)
    print(json.dumps({'output': display_path(args.output), **result['summary']}, ensure_ascii=False))


if __name__ == '__main__':
    main()
