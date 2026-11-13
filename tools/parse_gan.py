"""Decode GAN animation records without executing the original game.

The retained frame values are source data. Coordinates are not converted to the
remake viewport here. A frame occupies [cumulative_start, cumulative_end); this
export does not invent interpolation between records or interpret the Z field.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import re
import struct

BASE = Path(__file__).resolve().parents[1]
FIELDS = {30100: 'pattern', 30101: 'x', 30102: 'y', 30103: 'duration_ms',
          30104: 'tr', 30105: 'z'}
DEFAULTS = dict(pattern=0, x=0, y=0, duration_ms=0, tr=255, z=0)
FIELD_ORDER = list(FIELDS)


def digest(data):
    return hashlib.sha256(data).hexdigest()


class GanReader:
    def __init__(self, data):
        self.data = data
        self.offset = 0

    def integer(self):
        if self.offset + 4 > len(self.data):
            raise ValueError(f'truncated GAN integer at byte {self.offset}')
        value = struct.unpack_from('<i', self.data, self.offset)[0]
        self.offset += 4
        return value

    def expect(self, value):
        offset = self.offset
        actual = self.integer()
        if actual != value:
            raise ValueError(f'expected opcode {value}, found {actual} at byte {offset}')

    def bytes(self, size):
        if size < 0 or self.offset + size > len(self.data):
            raise ValueError(f'invalid GAN byte count {size} at byte {self.offset}')
        data = self.data[self.offset:self.offset+size]
        self.offset += size
        return data


def parse_gan(data):
    reader = GanReader(data)
    code_version, version = reader.integer(), reader.integer()
    if (code_version, version) != (10000, 10000):
        raise ValueError(f'unsupported GAN header {(code_version, version)}')
    reader.expect(10100)
    image_name = reader.bytes(reader.integer())
    reader.expect(20000)
    set_count = reader.integer()
    if not 0 <= set_count <= 100000:
        raise ValueError(f'invalid GAN set count {set_count}')
    sets = []
    for set_index in range(set_count):
        reader.expect(30000)
        frame_count = reader.integer()
        if not 0 <= frame_count <= 1000000:
            raise ValueError(f'invalid GAN frame count {frame_count}')
        frames, elapsed = [], 0
        for frame_index in range(frame_count):
            source_offset = reader.offset
            values = dict(DEFAULTS)
            encoded_fields = []
            unknown = []
            while True:
                opcode_offset = reader.offset
                opcode = reader.integer()
                if opcode == 999999:
                    break
                value = reader.integer()
                encoded_fields.append([opcode, value])
                field = FIELDS.get(opcode)
                if field is None:
                    unknown.append(dict(opcode=opcode, value=value, source_offset=opcode_offset))
                else:
                    values[field] = value
            if values['duration_ms'] < 0:
                raise ValueError(f'negative frame duration at byte {source_offset}')
            end = elapsed + values['duration_ms']
            frame = dict(index=frame_index, **values, tr_byte=values['tr'] & 255,
                         cumulative_start=elapsed, cumulative_end=end,
                         source_offset=source_offset, source_end=reader.offset)
            # The shipped files use the canonical order. Keep the complete
            # instruction record if another file omits/repeats/reorders fields.
            if [code for code, _ in encoded_fields] != FIELD_ORDER:
                frame['encoded_fields'] = encoded_fields
            if unknown:
                frame['unknown_fields'] = unknown
            frames.append(frame)
            elapsed = end
        sets.append(dict(index=set_index, duration_ms=elapsed,
                         frame_count=frame_count, frames=frames))
    if reader.offset != len(data):
        raise ValueError(f'unparsed GAN data at byte {reader.offset} of {len(data)}')
    return dict(code_version=code_version, version=version,
                image_resource=image_name.rstrip(b'\0').decode('cp932'),
                image_name_raw_hex=image_name.hex(), set_count=set_count,
                frame_count=sum(s['frame_count'] for s in sets), sets=sets)


def encode_gan(animation):
    """Reconstruct the supported record stream for byte-for-byte validation."""
    output = bytearray()
    def integer(value):
        output.extend(struct.pack('<i', value))
    integer(animation['code_version'])
    integer(animation['version'])
    integer(10100)
    name = bytes.fromhex(animation['image_name_raw_hex'])
    integer(len(name))
    output.extend(name)
    integer(20000)
    integer(animation['set_count'])
    for group in animation['sets']:
        integer(30000)
        integer(group['frame_count'])
        for frame in group['frames']:
            fields = frame.get('encoded_fields')
            if fields is None:
                fields = [[code, frame[key]] for code, key in FIELDS.items()]
            for code, value in fields:
                integer(code)
                integer(value)
            integer(999999)
    return bytes(output)


def validate_report(animation, data, report):
    expected = [(int(i), int(n), int(t)) for i, n, t in
                re.findall(r'set\[(\d+)\]: pat_count=(\d+) total_time=(\d+)', report)]
    actual = [(s['index'], s['frame_count'], s['duration_ms']) for s in animation['sets']]
    if actual != expected:
        raise ValueError(f'GAN set counts/durations differ from analysis report: {actual} != {expected}')
    report_digest = re.search(r'^sha256: ([0-9a-f]{64})$', report, re.MULTILINE)
    if report_digest is None or report_digest[1] != digest(data):
        raise ValueError('GAN analysis report does not match source SHA-256')
    # Check all fields, including raw TR, against the full saved disassembly.
    report_fields = [(int(code), int(value)) for code, value in
                     re.findall(r'^0x[0-9A-Fa-f]+: (3010[0-5]) \([^)]*\) (-?\d+)\s*$', report, re.MULTILINE)]
    actual_fields = []
    for group in animation['sets']:
        for frame in group['frames']:
            actual_fields.extend(tuple(row) for row in frame.get('encoded_fields',
                                 [[code, frame[key]] for code, key in FIELDS.items()]))
    if actual_fields != report_fields:
        raise ValueError('GAN fields differ from saved analysis disassembly')


def validate_ssu(animation, data):
    from siglus_ssu.gan import _gan_parse
    other = _gan_parse(data, want_disasm=False)
    if not other['ok'] or other['warnings']:
        raise ValueError(f'siglus-ssu rejected GAN: {other["errors"]} {other["warnings"]}')
    if len(other['sets']) != len(animation['sets']):
        raise ValueError('siglus-ssu set count mismatch')
    for exported, decoded in zip(animation['sets'], other['sets'], strict=True):
        if exported['duration_ms'] != decoded['total_time']:
            raise ValueError('siglus-ssu duration mismatch')
        for frame, pat in zip(exported['frames'], decoded['pats'], strict=True):
            actual = [frame[k] for k in ['pattern', 'x', 'y', 'duration_ms', 'tr_byte', 'z', 'cumulative_end']]
            expected = [pat[k] for k in ['pat_no', 'x', 'y', 'wait', 'tr', 'z', 'keika_time']]
            if actual != expected:
                raise ValueError('siglus-ssu decoded frame mismatch')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source', type=Path, default=BASE/'reference/original/animation')
    parser.add_argument('--output', type=Path, default=BASE/'assets/direction/animations.json')
    parser.add_argument('--verify-ssu', action='store_true',
                        help='also compare every decoded frame to installed siglus-ssu')
    args = parser.parse_args()
    image_index_path = BASE/'reference/original/catalog/images.json'
    image_index = {r['resource'].lower(): r for r in
                   json.loads(image_index_path.read_text(encoding='utf-8'))['resources']}
    animations = {}
    report_count = 0
    unresolved_images, missing_default_patterns = [], {}
    for path in sorted(args.source.glob('*.gan')):
        data = path.read_bytes()
        animation = parse_gan(data)
        if encode_gan(animation) != data:
            raise ValueError(f'{path.name}: lossless reconstruction failed')
        report_path = path.with_suffix('.gan.analysis.txt')
        validate_report(animation, data, report_path.read_text(encoding='utf-8-sig'))
        report_count += 1
        if args.verify_ssu:
            validate_ssu(animation, data)
        animation.update(source=str(path.relative_to(BASE)), source_sha256=digest(data),
                         source_bytes=len(data), analysis_report=str(report_path.relative_to(BASE)))
        image = image_index.get(animation['image_resource'].lower())
        if image is None:
            animation['default_image_geometry'] = None
            unresolved_images.append(path.stem.lower())
        else:
            metadata = next((p for p in image['metadata'] if p.endswith('.type2.json')), None)
            pattern_ids = [0]
            if metadata is not None:
                layout = json.loads((BASE/'reference/original'/metadata).read_text())
                pattern_ids = [cut['index'] for cut in layout['cuts'] if cut is not None]
            animation['default_image_geometry'] = dict(
                canvas_width=image['canvas_width'], canvas_height=image['canvas_height'],
                pattern_ids=pattern_ids,
                source_image_sha256=image['source_sha256'],
                type2_metadata=f'reference/original/{metadata}' if metadata else None)
            referenced = {f['pattern'] for s in animation['sets'] for f in s['frames'] if f['pattern'] >= 0}
            missing = sorted(referenced-set(pattern_ids))
            if missing:
                missing_default_patterns[path.stem.lower()] = missing
        animations[path.stem.lower()] = animation
    if not animations:
        raise ValueError('no GAN files found')
    config_path = BASE/'reference/original/config/Gameexe.ini'
    config = config_path.read_text(encoding='utf-8-sig')
    screen = re.search(r'^#SCREEN_SIZE\s*=\s*(\d+)\s*,\s*(\d+)', config, re.MULTILINE)
    if screen is None:
        raise ValueError('original screen coordinate space not found')
    result = dict(
        version=1,
        source_coordinate_space=[int(screen[1]), int(screen[2])],
        coordinate_space_source='reference/original/config/Gameexe.ini:7',
        semantics=dict(
            duration_unit='milliseconds',
            time_interval='[cumulative_start, cumulative_end)',
            coordinates='Original GAN offsets; combine with the source object base position before viewport mapping.',
            image_binding='The authored/default G00 name is retained. A source script can bind a different image to an object while reusing a GAN template; default-image diagnostics do not establish runtime missing assets.',
            tr='Raw signed 32-bit TR instruction value is retained; tr_byte is value & 255.',
            opacity_direction='0 transparent, 255 opaque / maximum blend contribution.',
            opacity_evidence=[
                'reference/original/scripts/source/seen9070.ss:238-263 shows TR 0->255 during display and :284-297 shows 255->0 during hide.',
                'reference/original/scripts/source/_system_title.ss:298-299 fades an initially TR=255 black overlay toward TR=0 to reveal the title.',
                'reference/original/scripts/source/_CL_forCLANNAD.inc:1004-1024 fades an additive white overlay 0->255 for scene fade-out, and 255->0 for fade-in.'
            ],
            negative_pattern='Pattern -1 is an empty image interval; do not draw a sprite for that frame.',
            z='Uninterpreted original Z field; no rotation/depth/interpolation semantics asserted.',
            interpolation='No interpolation is inferred. Records and wait durations are preserved exactly.'),
        verification=dict(
            animation_count=len(animations),
            set_count=sum(a['set_count'] for a in animations.values()),
            frame_count=sum(a['frame_count'] for a in animations.values()),
            saved_analysis_reports_verified=report_count,
            all_source_bytes_round_trip=True,
            siglus_ssu_every_frame_cross_check=args.verify_ssu,
            unresolved_default_image_resources=unresolved_images,
            patterns_not_in_default_image=missing_default_patterns),
        animations=animations)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    temporary = args.output.with_suffix('.json.tmp')
    temporary.write_text(json.dumps(result, ensure_ascii=False, indent=2)+'\n', encoding='utf-8')
    temporary.replace(args.output)
    print(json.dumps(result['verification'], ensure_ascii=False, indent=2))


if __name__ == '__main__':
    main()
