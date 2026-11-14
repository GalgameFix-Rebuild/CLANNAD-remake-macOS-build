"""Decode the supplied Siglus TCC tone curves without executing the game.

The 1000-slot container and all unknown header words are preserved. Engine
observations are bound to one exact PE SHA; they are static evidence, not a GPU
replay. No original files or profiles are written.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import struct

BASE = Path(__file__).resolve().parents[1]
DEFAULT_SOURCE = BASE/'reference/original/config/support/tcdata.tcc'
DEFAULT_ENGINE = BASE.parent/'【官方中文】CLANNAD/SiglusEngine_Steam.exe'
ENGINE_SHA = '116a1b6ab5902bb6dc49e25086b1ef6f07d941dbb090b497fb7a158e997dea2d'
SLOTS = 1000
HEADER_SIZE = 8+4*SLOTS
SUBHEADER_SIZE = 64
CHANNELS = ('r', 'g', 'b')
SCRIPT_CURVES = {
    10: '曇・明 / cloudy light (also character-colour default)',
    11: '曇・暗 / cloudy dark', 20: '夕・明 / evening light',
    21: '夕・暗 / evening dark', 22: '夕・暗２ / evening dark 2',
    23: '夕・パン屋内 / evening bakery interior',
    24: '夕・アパート内 / evening apartment interior',
    25: '夕・アパート外 / evening apartment exterior',
    30: '夜 / night', 40: '体育館カーテン / gym curtain',
}


def digest(blob):
    return hashlib.sha256(blob).hexdigest()


def identity(path):
    path = Path(path)
    try:
        name = str(path.relative_to(BASE))
    except ValueError:
        name = str(path)
    return dict(path=name, bytes=path.stat().st_size, sha256=digest(path.read_bytes()))


def parse_tcc(blob):
    if len(blob) < HEADER_SIZE:
        raise ValueError('Truncated 1000-slot TCC header')
    capacity, count = struct.unpack_from('<2i', blob)
    if capacity != SLOTS or not 0 <= count <= SLOTS:
        raise ValueError('Unsupported capacity or invalid occupied-slot count')
    offsets = list(struct.unpack_from(f'<{SLOTS}i', blob, 8))
    if sum(offset != 0 for offset in offsets) != count:
        raise ValueError('Occupied-slot count differs from offset table')
    records = []
    intervals = [(0, HEADER_SIZE)]
    for number, offset in enumerate(offsets):
        if not offset:
            continue
        if offset < HEADER_SIZE or offset % 4 or offset+SUBHEADER_SIZE > len(blob):
            raise ValueError(f'Invalid/truncated record offset in slot {number}: {offset}')
        typ, size, *reserved = struct.unpack_from('<16i', blob, offset)
        if size < 0 or offset+SUBHEADER_SIZE+size > len(blob):
            raise ValueError(f'Invalid/truncated payload size for slot {number}: {size}')
        if typ == 0 and size != 768 or typ == 1 and size != 772:
            raise ValueError(f'Type/length mismatch in slot {number}: {typ}/{size}')
        payload_start = offset+SUBHEADER_SIZE
        payload = blob[payload_start:payload_start+size]
        record = dict(index=number, offset=offset, type_raw=typ, data_size=size,
                      reserved_i32=reserved, engine_upload_supported=number < 256,
                      script_meaning=SCRIPT_CURVES.get(number))
        if typ in (0, 1):
            record['kind'] = 'rgb_lookup' if typ == 0 else 'rgb_lookup_with_signed_saturation'
            record['channels'] = {name: list(payload[i*256:(i+1)*256]) for i, name in enumerate(CHANNELS)}
            if typ == 1:
                record['saturation_raw'], = struct.unpack_from('<i', payload, 768)
            record['statistics'] = {name: dict(min=min(table), max=max(table),
                nonmonotone_steps=sum(a > b for a, b in zip(table, table[1:])),
                identity=table == list(range(256))) for name, table in record['channels'].items()}
        else:
            record.update(kind='unknown_type_preserved', payload_hex=payload.hex())
        records.append(record)
        intervals.append((offset, payload_start+size))
    intervals.sort()
    gaps = []
    for (start, end), (next_start, next_end) in zip(intervals, intervals[1:]):
        if end > next_start:
            raise ValueError(f'Overlapping or aliased records at {next_start}')
        if end < next_start:
            gaps.append(dict(offset=end, bytes_hex=blob[end:next_start].hex()))
    if intervals[-1][1] < len(blob):
        gaps.append(dict(offset=intervals[-1][1], bytes_hex=blob[intervals[-1][1]:].hex()))
    return dict(version=1, bytes=len(blob), header=dict(capacity=capacity, count=count,
                offsets=offsets, byte_size=HEADER_SIZE), records=records,
                unclaimed_spans=gaps)


def encode_tcc(model):
    """Reconstruct from structured fields, never from a saved whole-file blob."""
    offsets = model['header']['offsets']
    if len(offsets) != SLOTS:
        raise ValueError('Wrong offset-table length')
    output = bytearray(model['bytes'])
    struct.pack_into('<2i', output, 0, model['header']['capacity'], model['header']['count'])
    struct.pack_into(f'<{SLOTS}i', output, 8, *offsets)
    indices = set()
    for record in model['records']:
        number, offset = record['index'], record['offset']
        if not 0 <= number < SLOTS or number in indices or offsets[number] != offset:
            raise ValueError('Record indices do not match offset table')
        indices.add(number)
        if len(record['reserved_i32']) != 14:
            raise ValueError('Wrong reserved subheader length')
        typ = record['type_raw']
        if typ in (0, 1):
            tables = [record['channels'][name] for name in CHANNELS]
            if any(len(table) != 256 for table in tables):
                raise ValueError('A channel must have exactly 256 byte entries')
            payload = b''.join(bytes(table) for table in tables)
            if typ == 1:
                payload += struct.pack('<i', record['saturation_raw'])
        else:
            payload = bytes.fromhex(record['payload_hex'])
        if len(payload) != record['data_size']:
            raise ValueError('Payload length disagrees with record header')
        header = struct.pack('<16i', typ, record['data_size'], *record['reserved_i32'])
        end = offset+len(header)+len(payload)
        if offset < HEADER_SIZE or end > len(output):
            raise ValueError('Output record lies outside container')
        output[offset:end] = header+payload
    if indices != {i for i, value in enumerate(offsets) if value}:
        raise ValueError('Offset-table entries do not match record set')
    claimed = [(0, HEADER_SIZE)]+[(r['offset'], r['offset']+SUBHEADER_SIZE+r['data_size'])
                                 for r in model['records']]
    gaps_seen = []
    for gap in model['unclaimed_spans']:
        raw = bytes.fromhex(gap['bytes_hex'])
        offset = gap['offset']
        if offset < HEADER_SIZE or offset+len(raw) > len(output):
            raise ValueError('Invalid unclaimed span')
        if any(offset < end and offset+len(raw) > start for start,end in claimed+gaps_seen):
            raise ValueError('Unclaimed span overlaps structured bytes or another span')
        gaps_seen.append((offset, offset+len(raw)))
        output[offset:offset+len(raw)] = raw
    parse_tcc(output)
    return bytes(output)


def lookup_rgb8(record, rgb):
    """Exact integer table contents; not a claim of GPU filtering equivalence."""
    if record['type_raw'] != 0 or len(rgb) != 3 or any(type(v) is not int or not 0 <= v <= 255 for v in rgb):
        raise ValueError('Expected a type-0 record and three integer bytes')
    return tuple(record['channels'][name][value] for name, value in zip(CHANNELS, rgb))


class BytesReader:
    def __init__(self, blob):
        self.blob = blob

    def words(self, offset, count):
        if offset < 0 or offset+4*count > len(self.blob):
            raise ValueError('Structured binary read out of bounds')
        return struct.unpack_from('<'+'I'*count, self.blob, offset)

    def word(self, offset):
        return self.words(offset, 1)[0]


def shader_evidence(blob, offset, size):
    """Bounded SM2 token reader for the inspected engine's compiled shaders."""
    reader = BytesReader(blob)
    position, end = offset+4, offset+size
    if end > len(blob) or reader.word(offset) != 0xffff0200:
        raise ValueError('Expected in-bounds ps_2_0 shader')
    instructions, constants = [], []
    opcode = {1:'mov', 2:'add', 4:'mad', 5:'mul', 9:'dp4', 18:'lrp', 31:'dcl', 66:'texld', 81:'def'}
    while position+4 <= end:
        token = reader.word(position)
        operation = token & 0xffff
        if operation == 0xffff:
            if position+4 != end:
                raise ValueError('Unexpected shader trailing bytes')
            return dict(offset=offset, bytes=size, sha256=digest(blob[offset:end]),
                        version='ps_2_0', constants=constants, instructions=instructions)
        count = (token >> (16 if operation == 0xfffe else 24)) & (0x7fff if operation == 0xfffe else 15)
        if position+4*(1+count) > end:
            raise ValueError('Truncated shader instruction/comment')
        words = list(reader.words(position+4, count))
        if operation == 0xfffe:
            if words and words[0] == int.from_bytes(b'CTAB', 'little'):
                base = position+8
                _, _, _, number, info, _, _ = reader.words(base, 7)
                for i in range(number):
                    p = base+info+20*i
                    name, regset, index, length, _, _, _ = struct.unpack_from('<IHHHHII', blob, p)
                    terminator = blob.index(b'\0', base+name, position+4*(1+count))
                    constants.append(dict(name=blob[base+name:terminator].decode('ascii'),
                                          register_set=regset, register_index=index, register_count=length))
        else:
            instructions.append(dict(offset=position, opcode=operation, operation=opcode.get(operation, 'unknown'),
                                     token_hex=f'{token:08x}', arguments_hex=[f'{w:08x}' for w in words]))
        position += 4*(1+count)
    raise ValueError('Shader has no END token')


def effect_evidence(blob):
    """Read the exact SHA-bound PE EFFECT/153/1041 FX9 resource."""
    # Offsets independently confirmed by objdump -x PE resource-directory walk.
    start, size = 0x79d238, 0x11f44c
    fx = BytesReader(blob[start:start+size])
    if fx.word(0) != 0xfeff0901:
        raise ValueError('Unexpected FX9 resource signature')
    base = 8
    root = base+fx.word(4)
    nparams, ntechniques, nshaders, nobjects = fx.words(root, 4)
    position = root+16
    def name(offset):
        length = fx.word(base+offset)
        return fx.blob[base+offset+4:base+offset+4+length].rstrip(b'\0').decode('ascii')
    samplers = []
    for _ in range(nparams):
        typ, value, _, annotations = fx.words(position, 4)
        position += 16+annotations*8
        kind, _, label, _, _ = fx.words(base+typ, 5)
        if name(label) != 'my_sampler_tonecurve':
            continue
        count = fx.word(base+value)
        for i in range(count):
            op, index, _, init = fx.words(base+value+4+i*16, 4)
            samplers.append(dict(operation=op, index=index, value=fx.word(base+init),
                                 value_file_offset=start+base+init))
    techniques = []
    for _ in range(ntechniques):
        label, annotations, passes = fx.words(position, 3)
        position += 12+annotations*8
        technique = dict(name=name(label), passes=[])
        for _ in range(passes):
            _, annotations, count = fx.words(position, 3)
            position += 12+annotations*8
            states = []
            for _ in range(count):
                op, index, typ, value = fx.words(position, 4)
                position += 16
                states.append(dict(operation=op, index=index, type=fx.word(base+typ), value=fx.word(base+value)))
            technique['passes'].append(states)
        techniques.append(technique)
    strings, resources = fx.words(position, 2)
    position += 8
    objects = {}
    for _ in range(strings):
        identifier, length = fx.words(position, 2)
        position += 8
        objects[identifier] = (start+position, length)
        position += (length+3) & ~3
    for _ in range(resources):
        technique, pas, element, state, usage = fx.words(position, 5)
        position += 20
        length = fx.word(position)
        position += 4
        if technique != 0xffffffff:
            identifier = techniques[technique]['passes'][pas][state]['value']
            objects[identifier] = (start+position, length)
        position += (length+3) & ~3
    if position != size:
        raise ValueError('FX9 parser did not consume the complete resource')
    selected = {'tec_v_p_v0_tex_tonecurve', 'tec_v_p_v0_tex_rgb_tonecurve',
                'tec_v_p_v0_tex_mrbd_rgb_tonecurve', 'tec_v_p_v0_tex_tonecurve_mask'}
    shaders = []
    for technique in techniques:
        if technique['name'] not in selected:
            continue
        for states in technique['passes']:
            for state in states:
                if state['type'] == 15:
                    offset, length = objects[state['value']]
                    shaders.append(dict(technique=technique['name'], **shader_evidence(blob, offset, length)))
    if len(shaders) != len(selected):
        raise ValueError('Missing selected tonecurve shader')
    return dict(resource_path=['EFFECT',153,1041], offset=start, bytes=size,
                sha256=digest(fx.blob), parameter_count=nparams, technique_count=ntechniques,
                shader_slot_count=nshaders, object_count=nobjects, parsed_all_resource_bytes=True,
                sampler_tonecurve_states=samplers, selected_pixel_shaders=shaders)


def inspect_engine(path):
    blob = Path(path).read_bytes()
    if digest(blob) != ENGINE_SHA:
        raise ValueError('Engine SHA differs from inspected build; fixed-address evidence must not be reused')
    evidence = dict(source=identity(path), kind='static_disassembly_and_compiled_effect', executed=False,
                    effect=effect_evidence(blob))
    # Each window is copied from .text via the independently verified PE map:
    # .text VMA0x401000/file0x400. Unknown native operations remain raw bytes.
    windows = {'loader_and_rgb_upload':(0x6a6090,0x6a634f),
               'sampler_filter_initialization':(0x6f5930,0x6f59ca),
               'row_and_saturation_constants':(0x6f9bab,0x6f9c1a),
               'curve_selection_and_saturation':(0x5ed455,0x5ed4e8)}
    evidence['native_windows'] = {label:dict(va_start=f'0x{start:08x}', va_end=f'0x{end:08x}',
        file_offset=start-0x401000+0x400, bytes_hex=blob[start-0x401000+0x400:end-0x401000+0x400].hex())
        for label, (start,end) in windows.items()}
    evidence['float_constants'] = {}
    for va in (0xb0d754, 0xb0d9d0):
        offset = va-0xaa3000+0x6a2200
        evidence['float_constants'][f'0x{va:x}'] = dict(file_offset=offset,
            raw_hex=blob[offset:offset+4].hex(), value=struct.unpack_from('<f',blob,offset)[0])
    return evidence


def build_model(source=DEFAULT_SOURCE, engine=DEFAULT_ENGINE, verify_ssu=False):
    blob = Path(source).read_bytes()
    model = parse_tcc(blob)
    encoded = encode_tcc(model)
    if encoded != blob:
        raise ValueError('Structured byte round trip failed')
    verification = dict(all_source_bytes_round_trip=True, encoded_sha256=digest(encoded),
                        source_offset_bounds_and_overlap_checked=True,
                        all_1000_slots_checked=True, siglus_ssu_all_fields_cross_check=False)
    if verify_ssu:
        from siglus_ssu import tcr
        other = tcr._parse(blob)
        if not other['ok'] or other['errors'] or other['warnings']:
            raise ValueError('Independent siglus_ssu parser reported a problem')
        if (other['max'], other['cnt'], list(other['offsets'])) != (model['header']['capacity'],model['header']['count'],model['header']['offsets']):
            raise ValueError('Independent decoder header mismatch')
        for record, check in zip(model['records'], other['curves'], strict=True):
            if (record['index'],record['offset'],record['type_raw'],record['data_size'],record['reserved_i32']) != (check['no'],check['offset'],check['type'],check['data_size'],list(check['keep'])):
                raise ValueError('Independent decoder record header mismatch')
            if not all(bytes(record['channels'][name]) == check[name] for name in CHANNELS):
                raise ValueError('Independent decoder LUT mismatch')
            if record['type_raw'] == 1 and record['saturation_raw'] != check['sat']:
                raise ValueError('Independent decoder saturation mismatch')
        verification['siglus_ssu_all_fields_cross_check'] = True
        verification['independent_decoder'] = identity(Path(tcr.__file__))
    original = BASE.parent/'【官方中文】CLANNAD/dat/tcdata.tcc'
    verification['official_copy_byte_identical'] = original.read_bytes() == blob
    if not verification['official_copy_byte_identical']:
        raise ValueError('Preserved TCC differs from official source')
    model.update(source=identity(source), original_source=identity(original), generator=identity(Path(__file__)),
        verification=verification, engine_evidence=inspect_engine(engine),
        semantic_boundary=dict(channel_order='RGB; native upload writes first/second/third plane to BGRA bytes 2/1/0',
            lut_alpha='Always 255 in native LUT texture; texture lookup does not transform source alpha.',
            geometry='Requested 256x256 A8R8G8B8 texture; row index is the TCC slot.',
            filter='Engine initializes samplers 0..3 MIN/MAG to LINEAR; FX sampler explicitly clamps U/V/W but does not define filter. No live GPU sampler state was observed.',
            row_constant='Inspected native path computes (curve_index+0.5)/255.0, not /256.0. Do not silently normalize this away.',
            integer_lookup_api='lookup_rgb8 returns the exact stored byte table, not a GPU-equivalent sampler.',
            application_order='Inspected textured shaders: texture sample and vertex colour multiply -> pre-lookup colour operations -> RGB LUT -> optional MRBD/RGB operations -> optional mask multiply -> framebuffer blend.',
            still_unverified=['Effective sampler state at every draw; hardware interpolation/rounding and row-boundary behavior',
                'Complete parameter meaning of pre-LUT saturation and all MRBD/RGB operators',
                'Meaning of 14 preserved subheader words; no claim that they are safe to discard',
                'Full original-engine pixel equivalence, texture colour space and every technique variant']))
    return model


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--verify-ssu', action='store_true')
    parser.add_argument('--output', type=Path, default=BASE/'reference/model/tone-curves.json')
    args = parser.parse_args()
    model = build_model(verify_ssu=args.verify_ssu)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    temporary = args.output.with_suffix('.json.tmp')
    temporary.write_text(json.dumps(model, ensure_ascii=False, indent=2)+'\n', encoding='utf-8')
    temporary.replace(args.output)
    print(json.dumps(dict(curves=len(model['records']), bytes=model['bytes'],
        curve_indices=[r['index'] for r in model['records']], source_sha256=model['source']['sha256'],
        verification=model['verification']), ensure_ascii=False, indent=2))


if __name__ == '__main__':
    main()
