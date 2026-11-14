"""Build the complete static resource inventory for the supplied CLANNAD copy.

Only known resource directories, extracted script sources and selected package
files are read. Script/config expressions never become filesystem read paths.
Static matches identify possible dependencies, not executed or reachable uses.
"""
from __future__ import annotations

import argparse
from bisect import bisect_right
from collections import Counter, defaultdict
import csv
import hashlib
import json
from pathlib import Path
import re
import struct

BASE = Path(__file__).resolve().parents[1]
ROOT = BASE/'reference/original'
SOURCE = BASE.parent/'【官方中文】CLANNAD'
MODEL = BASE/'reference/model'
EXPECTED = dict(g00=2367, image_files=4101, gan=38, gan_sets=299, gan_frames=19954,
                bgm=51, voice_archives=191, voice=42729, sfx=56, movie=3,
                dbs=27, cgm=1, tcc=1, script_sources=239, compiled_scenes=228)
TOKEN = re.compile(r'(?<![A-Za-z0-9_])([A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z0-9]+)?)(?![A-Za-z0-9_])')
SIMPLE = re.compile(r'^[@＠]?[A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z0-9]+)?$')
CALL = re.compile(
    r'(?P<haikei>[@＠]HAIKEI\s*=\s*)\('
    r'|[@＠](?P<macro>MPLAYONESHOT|MPLAY|KOE|WPLAY|PCMPLAY|PCMLOOP|BC00|FG00|MOVPLAYWAITKEY|MOVPLAYWAIT|MOVPLAY)\s*\('
    r'|(?P<receiver>\b(?:bgm|pcm|wav|mov|movie))\.(?P<play>play(?:_oneshot|_wait_key|_wait)?)\s*\('
    r'|\.(?P<method>create|load_gan)\s*\(', re.IGNORECASE)


def relative(path):
    try:
        return str(path.relative_to(BASE))
    except ValueError:
        return str(path)


def load(path):
    return json.loads(path.read_text(encoding='utf-8-sig'))


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_suffix(path.suffix+'.tmp')
    temporary.write_text(json.dumps(data, ensure_ascii=False, indent=2)+'\n', encoding='utf-8')
    temporary.replace(path)


def strip_comments(text):
    """Keep offsets/newlines while masking comments; preserve quoted literals."""
    result = list(text)
    block, line_comment, quoted, escaped, start = False, False, False, False, True
    i = 0
    while i < len(text):
        char = text[i]
        pair = text[i:i+2]
        if char == '\n':
            line_comment, start, escaped = False, True, False
            i += 1
            continue
        if block:
            result[i] = ' '
            if pair == '*/':
                result[i+1] = ' '
                block = False
                i += 2
            else:
                i += 1
            continue
        if line_comment:
            result[i] = ' '
            i += 1
            continue
        if quoted:
            if char == '"' and not escaped:
                quoted = False
            escaped = char == '\\' and not escaped
            i += 1
            continue
        if pair in ('//', '/*'):
            line_comment, block = pair == '//', pair == '/*'
            result[i] = result[i+1] = ' '
            i += 2
            continue
        if start and char == ';':
            result[i] = ' '
            line_comment = True
        elif char == '"':
            quoted = True
        if not char.isspace():
            start = False
        i += 1
    return ''.join(result)


def arguments(text, start):
    """Return balanced call arguments and its end; do not evaluate expressions."""
    depth, quote, escaped, items, boundary = 1, False, False, [], start
    for pos in range(start, len(text)):
        char = text[pos]
        if quote:
            if char == '"' and not escaped:
                quote = False
            escaped = char == '\\' and not escaped
            continue
        if char == '"':
            quote = True
        elif char in '([{':
            depth += 1
        elif char in ')]}':
            depth -= 1
            if depth == 0:
                items.append(text[boundary:pos].strip())
                return items, pos+1
        elif char == ',' and depth == 1:
            items.append(text[boundary:pos].strip())
            boundary = pos+1
    return [], None


def object_receiver(text, dot):
    """Recover a textual receiver, without evaluating array subscripts."""
    depth = 0
    start = dot
    while start:
        char = text[start-1]
        if char in '])':
            depth += 1
        elif char in '[(':
            if depth == 0:
                break
            depth -= 1
        elif depth == 0 and (char.isspace() or char not in '.@$＠_' and not char.isalnum()):
            break
        start -= 1
    value = text[start:dot].strip()
    return value if value and depth == 0 else None


class Catalogue:
    def __init__(self, verify):
        self.verify = verify
        self.cache_path = MODEL/'resource-hash-cache.json'
        self.cache = load(self.cache_path) if self.cache_path.exists() else {}
        self.resources = {}
        self.lookup = defaultdict(set)
        self.references = []
        self.documents = {}
        self.dependencies = []
        self.aliases = defaultdict(list)
        self.source_mismatches = []
        self.export_failures = []
        self.hashes_computed = 0
        self.run_hashes = {}
        self.voice_payloads_verified = 0

    def file(self, path, expected_sha=None):
        if not path.is_file():
            raise FileNotFoundError(path)
        stat = path.stat()
        key = relative(path)
        prior = self.run_hashes.get(key) or (self.cache.get(key) if not self.verify else None)
        if prior and prior['bytes'] == stat.st_size and prior['mtime_ns'] == stat.st_mtime_ns:
            sha = prior['sha256']
        else:
            with path.open('rb') as handle:
                sha = hashlib.file_digest(handle, 'sha256').hexdigest()
            after = path.stat()
            if (after.st_size, after.st_mtime_ns) != (stat.st_size, stat.st_mtime_ns):
                raise RuntimeError(f'File changed during hashing: {path}')
            self.hashes_computed += 1
        self.cache[key] = dict(bytes=stat.st_size, mtime_ns=stat.st_mtime_ns, sha256=sha)
        self.run_hashes[key] = self.cache[key]
        if expected_sha is not None and sha != expected_sha:
            self.source_mismatches.append(dict(path=key, expected=expected_sha, actual=sha))
        return dict(path=key, bytes=stat.st_size, sha256=sha)

    def add(self, kind, name, **details):
        identifier = f'{kind}:{name.casefold()}'
        if identifier in self.resources:
            raise ValueError(f'Duplicate resource ID: {identifier}')
        record = dict(id=identifier, kind=kind, name=name, use_sites=[], dependency_sites=[], **details)
        self.resources[identifier] = record
        names = {name, Path(name).stem}
        for path in [details.get('source', {}).get('path', '')]:
            if path:
                names.update([Path(path).name, Path(path).stem])
        for alias in names:
            self.lookup[alias.casefold()].add(identifier)
        return identifier

    def resolve(self, expression, kind=None, stack=()):
        expression = expression.strip()
        quoted = re.fullmatch(r'"(?:[^"\\]|\\.)*"', expression) is not None
        literal = expression[1:-1] if quoted else expression
        canonical = literal.replace('＠', '@')
        if canonical in self.aliases and canonical not in stack:
            matches, bindings = set(), []
            for definition in self.aliases[canonical]:
                ids, _, _ = self.resolve(definition['target'], kind, (*stack, canonical))
                matches.update(ids)
                if ids:
                    bindings.append(definition)
            if matches:
                return sorted(matches), 'macro_alias' if len(matches) == 1 else 'ambiguous_macro_alias', bindings
        matches = self.lookup.get(literal.casefold(), set())
        if kind is not None:
            matches = {i for i in matches if self.resources[i]['kind'] == kind}
        if matches:
            exact = any(literal in {self.resources[i]['name'], Path(self.resources[i].get('source', {}).get('path', '')).name,
                                   Path(self.resources[i].get('source', {}).get('path', '')).stem} for i in matches)
            return sorted(matches), ('exact' if exact else 'casefold'), []
        if kind == 'voice' and literal.isdigit():
            key = f'voice:{int(literal):09d}'
            if key in self.resources:
                return [key], 'numeric_voice_id', []
            return [], 'missing', []
        if not literal:
            return [], 'empty', []
        if quoted:
            return [], 'missing', []
        if canonical.startswith(('@', '$')) or not SIMPLE.fullmatch(literal):
            return [], 'dynamic', []
        return [], 'missing', []

    def reference(self, document, line, column, expression, context, kind=None, **extra):
        ids, status, definitions = self.resolve(expression, kind)
        reference = dict(id=len(self.references), document=document, line=line, column=column,
                         expression=expression, context=context, expected_kind=kind,
                         resolution=status, resources=ids, **extra)
        if definitions:
            reference['alias_definitions'] = definitions
        if status == 'dynamic':
            candidates = set()
            for token in TOKEN.findall(expression):
                candidates.update(self.resolve(token, kind)[0])
            reference['candidate_resources'] = sorted(candidates)
            reference['note'] = 'Expression not executed; nested literal matches do not establish its returned resource.'
        self.references.append(reference)
        for identifier in ids:
            self.resources[identifier]['use_sites'].append(reference['id'])
        return reference

    def dependency(self, **details):
        record = dict(id=len(self.dependencies), **details)
        self.dependencies.append(record)
        for identifier in record.get('targets', []):
            self.resources[identifier]['dependency_sites'].append(record['id'])
        return record

    def inventory(self):
        print('Indexing G00 files and exported views...', flush=True)
        for marker in sorted((ROOT/'images').glob('*/_extraction.json')):
            data = load(marker)
            source_relative = Path(data['source'])
            if len(source_relative.parts) != 2 or source_relative.parts[0] != 'g00':
                raise ValueError(f'Unexpected image source path: {source_relative}')
            source = self.file(SOURCE/source_relative, data['source_sha256'])
            with (SOURCE/source_relative).open('rb') as handle:
                kind, width, height = struct.unpack('<BHH', handle.read(5))
            outputs, patterns = [], None
            for entry in data['outputs']:
                path = marker.parent/entry['path']
                record = self.file(path)
                if path.suffix.casefold() in ('.png', '.jpg', '.jpeg'):
                    record.update(role='image', width=entry['width'], height=entry['height'], mode=entry['mode'])
                    if self.verify:
                        from PIL import Image
                        with Image.open(path) as image:
                            if image.size != (entry['width'], entry['height']):
                                raise ValueError(f'Image size differs from extraction marker: {path}')
                            image.verify()
                else:
                    record['role'] = 'layout_metadata'
                    if path.name.endswith('.type2.json'):
                        layout = load(path)
                        patterns = [r['index'] for r in layout['cuts'] if r is not None]
                outputs.append(record)
            self.add('g00', marker.parent.name, source=source, g00_type=kind,
                     canvas=[width, height], pattern_ids=patterns if patterns is not None else [0],
                     exports=outputs, provenance=self.file(marker), status='decoded')

        print('Indexing decoded GAN records...', flush=True)
        bank_path = BASE/'assets/direction/animations.json'
        bank = load(bank_path)
        for name, animation in sorted(bank['animations'].items()):
            path = BASE/animation['source']
            original = SOURCE/'gan'/path.name
            identifier = self.add('gan', name, source=self.file(original, animation['source_sha256']),
                                  extracted_binary=self.file(path, animation['source_sha256']),
                                  image_resource=animation['image_resource'],
                                  sets=[dict(index=i, frame_count=len(s['frames']), duration_ms=s['duration_ms'])
                                        for i, s in enumerate(animation['sets'])],
                                  set_count=animation['set_count'], frame_count=animation['frame_count'],
                                  provenance=dict(path=relative(bank_path), sha256=self.file(bank_path)['sha256']),
                                  status='all_frame_fields_decoded')
            targets, status, _ = self.resolve(animation['image_resource'], 'g00')
            dependency = dict(resource=identifier, relation='authored_default_image',
                              expression=animation['image_resource'], resolution=status, targets=targets,
                              note='Source object.create may bind a different image while reusing this GAN.')
            if targets:
                valid = set(self.resources[targets[0]]['pattern_ids'])
                used = {f['pattern'] for s in animation['sets'] for f in s['frames'] if f['pattern'] >= 0}
                dependency['patterns_missing_from_authored_image'] = sorted(used-valid)
            self.dependency(**dependency)

        print('Indexing original audio and every extracted voice...', flush=True)
        for label, source_folder, kind in [('bgm', 'bgm', 'bgm'), ('sfx', 'wav', 'sfx'), ('voice', 'koe', 'ovk')]:
            folder = ROOT/'audio'/label
            marker = folder/'_extraction.json'
            data = load(marker)
            containers = {}
            entries = {}
            for entry in data['inputs']:
                name = entry['name']
                if Path(name).name != name:
                    raise ValueError(f'Unexpected audio input: {name}')
                path = SOURCE/source_folder/name
                source = self.file(path)
                if source['bytes'] != entry['bytes']:
                    raise ValueError(f'Audio source size differs from extraction marker: {path}')
                identifier = self.add(kind, path.stem, source=source,
                    exports=[], provenance=self.file(marker), status='decoded' if label != 'voice' else 'voice_container_extracted')
                containers[path.stem.casefold()] = identifier
                if label == 'voice':
                    with path.open('rb') as handle:
                        count, = struct.unpack('<I', handle.read(4))
                        table = handle.read(count*16)
                    if len(table) != count*16:
                        raise ValueError(f'Truncated OVK entry table: {path}')
                    group = {}
                    for offset in range(0, len(table), 16):
                        size, position, clip, samples = struct.unpack_from('<IIii', table, offset)
                        if clip in group or clip < 0 or position < 4+count*16 or position+size > source['bytes']:
                            raise ValueError(f'Invalid OVK entry: {path}, {clip}')
                        group[clip] = dict(offset=position, bytes=size, sample_count_raw=samples)
                    entries[path.stem.casefold()] = group
                    self.resources[identifier]['entry_count'] = count
                    self.resources[identifier]['entry_table_sha256'] = hashlib.sha256(table).hexdigest()
            actual_files = sorted(p.name for p in folder.iterdir() if p.suffix.casefold() in ('.wav', '.ogg'))
            if actual_files != sorted(data['outputs']):
                raise ValueError(f'Audio outputs differ from extraction manifest: {label}')
            for filename in data['outputs']:
                path = folder/filename
                record = self.file(path)
                with path.open('rb') as handle:
                    signature = handle.read(4)
                if signature not in (b'OggS', b'RIFF'):
                    raise ValueError(f'Invalid audio signature: {path}')
                if label == 'voice':
                    match = re.fullmatch(r'(z\d+)_(\d+)\.ogg', filename, re.IGNORECASE)
                    if match is None:
                        raise ValueError(f'Unexpected voice filename: {filename}')
                    group = int(match[1][1:])
                    clip = int(match[2])
                    table_entry = entries[match[1].casefold()].get(clip)
                    if table_entry is None:
                        raise ValueError(f'Voice export has no matching OVK entry: {filename}')
                    identifier = self.add('voice', f'{group*100000+clip:09d}',
                                          container=containers[match[1].casefold()], export=record,
                                          archive_group=group, archive_entry=clip, source_entry=table_entry,
                                          status='extracted_ogg')
                    self.resources[containers[match[1].casefold()]]['exports'].append(identifier)
                else:
                    self.resources[containers[path.stem.casefold()]]['exports'].append(record)
            if label == 'voice':
                for name, identifier in containers.items():
                    children = self.resources[identifier]['exports']
                    if {self.resources[i]['archive_entry'] for i in children} != set(entries[name]):
                        raise ValueError(f'Voice export IDs differ from OVK table: {name}')
                    if self.verify:
                        with Path(self.resources[identifier]['source']['path']).open('rb') as handle:
                            for child in children:
                                voice = self.resources[child]
                                item = voice['source_entry']
                                handle.seek(item['offset'])
                                payload = handle.read(item['bytes'])
                                if payload[:4] != b'OggS':
                                    raise ValueError(f'Voice entry needs additional decoding: {child}')
                                if hashlib.sha256(payload).hexdigest() != voice['export']['sha256']:
                                    raise ValueError(f'Voice export differs from original OVK payload: {child}')
                                self.voice_payloads_verified += 1

        print('Indexing movies, databases, configuration and support metadata...', flush=True)
        for path in sorted((SOURCE/'mov').iterdir()):
            if not path.is_file():
                continue
            exported = ROOT/'video'/(path.stem+'.ogv' if path.suffix.casefold() == '.omv' else path.name)
            self.add('movie', path.stem, source=self.file(path), export=self.file(exported),
                     source_format=path.suffix.lstrip('.'),
                     status='decoded_theora_container' if path.suffix.casefold() == '.omv' else 'copied_original_movie')
            if path.suffix.casefold() != '.omv' and self.file(path)['sha256'] != self.file(exported)['sha256']:
                raise ValueError(f'Original movie copy differs from source: {path}')
        for path in sorted((SOURCE/'dat').glob('*.dbs')):
            exported = ROOT/'localization'/(path.name+'.csv')
            with exported.open(encoding='utf-8-sig', newline='') as handle:
                rows = csv.reader(handle)
                columns, types = next(rows), next(rows)
                count, ids = 0, []
                for row in rows:
                    count += 1
                    if '500' in columns and len(row) > columns.index('500') and row[columns.index('500')].isdigit():
                        ids.append(int(row[columns.index('500')]))
            self.add('dbs', path.stem, source=self.file(path), export=self.file(exported),
                     columns=columns, field_types=types, rows=count, global_text_ids=len(ids),
                     text_id_range=[min(ids), max(ids)] if ids else None, status='exported_csv')
        cgm_path = SOURCE/'dat/mode.cgm'
        cgm = self.add('cgm', 'mode', source=self.file(cgm_path),
                       analysis_report=self.file(ROOT/'config/support/mode.cgm.analysis.txt'),
                       status='analysis_report_only')
        try:
            from siglus_ssu import cgm as cgm_decoder
        except ImportError:
            self.resources[cgm]['limitation'] = 'Complete CGM records require the installed siglus-ssu decoder.'
        else:
            decoded = cgm_decoder.decode_cgm(cgm_path.read_bytes())
            if not decoded['ok']:
                raise ValueError(f'CGM decode failed: {decoded["errors"]}')
            self.resources[cgm].update(status='all_collection_records_decoded',
                decoded_header={k: decoded[k] for k in ['head', 'cnt', 'auto_flag', 'rev', 'record_size']},
                records=[dict(index=i, image=name, flag_no=flag, code_exist_count=cec, codes=list(codes))
                         for i, (name, flag, cec, codes) in enumerate(decoded['entries'])],
                decoder_provenance=self.file(Path(cgm_decoder.__file__)),
                warnings=decoded['warnings'])
        self.add('tcc', 'tcdata', source=self.file(SOURCE/'dat/tcdata.tcc'),
                 preserved_binary=self.file(ROOT/'config/support/tcdata.tcc'),
                 status='preserved_binary_awaiting_structured_model_link')
        self.add('config', 'GameexeZH', source=self.file(SOURCE/'GameexeZH.dat'),
                 export=self.file(ROOT/'config/Gameexe.ini'), status='decoded_ini')
        for path in sorted((SOURCE/'dat').iterdir()):
            if path.suffix.casefold() == '.otf':
                self.add('font', path.name, source=self.file(path), status='original_font_indexed_only')
            elif not path.suffix and path.is_file():
                self.add('opaque', path.name, source=self.file(path), status='opaque_packaged_data')
        for path in sorted((ROOT/'scripts/source').iterdir()):
            if path.suffix.casefold() in ('.ss', '.inc'):
                kind = 'ss' if path.suffix.casefold() == '.ss' else 'inc'
                self.add(kind, path.stem, source=self.file(path), status='extracted_original_source')
            elif path.name == '暗号.dat':
                self.add('key', path.name, source=self.file(path), status='archive_key_preserved')
        for path in sorted((ROOT/'scripts/compiled').glob('*.dat')):
            self.add('compiled', path.stem, source=self.file(path), status='compiled_scene_preserved')
        # Counts alone cannot reveal an omitted source plus an extra stale
        # marker. Verify equality of the complete original resource filename sets.
        for kind, folder, suffix in [('g00', 'g00', '.g00'), ('gan', 'gan', '.gan'),
                                     ('bgm', 'bgm', '.nwa'), ('ovk', 'koe', '.ovk'), ('sfx', 'wav', '.nwa')]:
            originals = {str(p.resolve()) for p in (SOURCE/folder).iterdir() if p.suffix.casefold() == suffix}
            indexed = {str(Path(r['source']['path']).resolve()) for r in self.resources.values() if r['kind'] == kind}
            if originals != indexed:
                raise ValueError(f'Original source inventory differs for {kind}: missing={sorted(originals-indexed)}, extra={sorted(indexed-originals)}')

    def sources(self):
        files = sorted(p for p in (ROOT/'scripts/source').iterdir() if p.suffix.casefold() in ('.ss', '.inc'))
        files.append(ROOT/'config/Gameexe.ini')
        prepared = []
        for path in files:
            raw = path.read_text(encoding='utf-8-sig')
            clean = strip_comments(raw)
            document = relative(path)
            self.documents[document] = dict(**self.file(path), lines=len(raw.splitlines()),
                                             kind='config' if path.suffix == '.ini' else 'macro' if path.suffix == '.inc' else 'scene')
            prepared.append((document, raw, clean))
            for line, text in enumerate(clean.splitlines(), 1):
                match = re.match(r'\s*#DEFINE\s+([@＠][^\s(]+)\s+([^\s]+)\s*$', text)
                if match:
                    alias = match[1].replace('＠', '@')
                    self.aliases[alias].append(dict(target=match[2], document=document, line=line))
                # Specialised MPLAY macros also bind Japanese music names.
                match = re.match(r'\s*#DEFINE\s+[@＠]MPLAY(?:ONESHOT)?\(([^)]+)\)\s+[@＠]MPLAY(?:ONESHOT)?\(([^)]+)\)', text, re.IGNORECASE)
                if match:
                    alias = match[1].strip().replace('＠', '@')
                    self.aliases[alias].append(dict(target=match[2].strip(), document=document, line=line))
        return prepared

    def scan(self):
        print('Scanning all scene/macro/config static dependencies...', flush=True)
        prepared = self.sources()
        for document, raw, clean in prepared:
            starts = [0]+[m.end() for m in re.finditer('\n', clean)]
            def location(offset):
                line = bisect_right(starts, offset)
                return line, offset-starts[line-1]+1
            covered = []
            object_calls = defaultdict(list)
            for match in CALL.finditer(clean):
                args, end = arguments(clean, match.end())
                if end is None or not args:
                    line, column = location(match.start())
                    self.reference(document, line, column, clean[match.end():match.end()+120],
                                   'unbalanced_resource_call', syntax_complete=False)
                    continue
                macro = (match['macro'] or '').upper()
                method = (match['method'] or '').lower()
                receiver = (match['receiver'] or '').lower()
                if match['haikei']:
                    context = 'HAIKEI'
                elif macro:
                    context = macro
                elif receiver:
                    context = f'{receiver}.{match["play"]}'
                else:
                    context = method
                kind = ('g00' if match['haikei'] or method == 'create' or macro in ('BC00', 'FG00') else
                        'gan' if method == 'load_gan' else 'voice' if macro == 'KOE' else
                        'bgm' if macro.startswith('MPLAY') or receiver == 'bgm' else
                        'movie' if macro.startswith('MOV') or receiver in ('mov', 'movie') else 'sfx')
                index = 1 if macro in ('BC00', 'FG00') else 0
                if index >= len(args) or not args[index]:
                    continue
                expression = args[index]
                line, column = location(match.start())
                reference = self.reference(document, line, column, expression, context, kind,
                                           syntax_complete=True, call_arguments=args)
                if method in ('create', 'load_gan'):
                    receiver_text = object_receiver(clean, match.start())
                    if receiver_text:
                        reference['object_receiver'] = receiver_text
                        key = re.sub(r'\s+', '', receiver_text)
                        object_calls[key].append(reference)
                covered.append((match.start(), end))
            # This is textual evidence only: equal receiver expressions can
            # execute on different branches, iterations, or function calls.
            for receiver_text, calls in object_calls.items():
                creates = [r for r in calls if r['context'] == 'create']
                for call in calls:
                    if call['context'] != 'load_gan':
                        continue
                    targets = sorted({i for r in creates for i in r['resources']})
                    dynamic_creates = [r['id'] for r in creates if r['resolution'] == 'dynamic']
                    for gan in call['resources']:
                        self.dependency(resource=gan, relation='source_object_image_candidates',
                            certainty='candidate_only', document=document,
                            object_receiver=receiver_text, gan_reference_id=call['id'],
                            image_reference_ids=[r['id'] for r in creates],
                            dynamic_image_reference_ids=dynamic_creates, targets=targets,
                            note='Same textual receiver in one source document; control flow, variable values, language rewriting and call order are not evaluated.')
            # Known literal tokens outside media call bodies are lexical evidence
            # only. They include macro definitions and inactive branch bodies.
            raw_lines = raw.splitlines()
            for match in TOKEN.finditer(clean):
                token = match[1]
                if token.casefold() not in self.lookup:
                    continue
                if any(first <= match.start() < last for first, last in covered):
                    continue
                line, column = location(match.start())
                text = raw_lines[line-1] if line <= len(raw_lines) else ''
                if re.search(r'[@＠]mes(?:_str)?\s*\(', text, re.IGNORECASE):
                    continue
                self.reference(document, line, column, token, 'known_lexical_token',
                               note='Lexical occurrence; no runtime execution/reachability claim.')
            if document.endswith('/Gameexe.ini'):
                for line, text in enumerate(clean.splitlines(), 1):
                    assignment = re.match(r'\s*(#[^=]+)\s*=\s*(.*)', text)
                    if not assignment:
                        continue
                    key, value = assignment[1].strip(), assignment[2].strip()
                    expected = ('font' if key.startswith('#FONT_FILE.') and key.endswith('.NAME') else
                                'tcc' if key == '#TONECURVE_FILE' else 'cgm' if key == '#CGTABLE_FILE' else
                                'bgm' if re.fullmatch(r'#BGM\.\d+', key) else
                                'sfx' if re.fullmatch(r'#SE\.\d+', key) else
                                'g00' if key.endswith(('.FILE', '_FILE')) and not key.startswith('#FONT') else None)
                    if expected is None:
                        continue
                    values = next(csv.reader([value], skipinitialspace=True))
                    if values and values[0].strip():
                        ref = self.reference(document, line, text.find('=')+2, json.dumps(values[0].strip(), ensure_ascii=False),
                                             'config_resource_binding', expected, config_key=key, raw_values=values)
                        if expected == 'bgm' and ref['resources']:
                            for identifier in ref['resources']:
                                self.resources[identifier]['original_bgm_config'] = dict(key=key, raw_values=values,
                                    note='Numeric fields preserved without assuming their units or loop semantics.')

        # Exported non-text database cells can also contain literal image names.
        for resource in list(self.resources.values()):
            if resource['kind'] != 'dbs' or resource['name'].startswith('text'):
                continue
            path = BASE/resource['export']['path']
            self.documents[relative(path)] = dict(**self.file(path), kind='database_csv',
                                                  data_rows=resource['rows'], header_rows=2)
            with path.open(encoding='utf-8-sig', newline='') as handle:
                reader = csv.reader(handle)
                next(reader); next(reader)
                for row_number, row in enumerate(reader, 3):
                    for column, value in enumerate(row, 1):
                        if value.casefold() in self.lookup:
                            self.reference(relative(path), row_number, column, value, 'database_literal_cell',
                                           location_unit='csv_row_and_field',
                                           note='Database cell reference; row/column are CSV positions.')
        cgm = self.resources.get('cgm:mode', {})
        self.documents[cgm['source']['path']] = dict(**cgm['source'], kind='binary_collection_table',
                                                     records=len(cgm.get('records', [])))
        for entry in cgm.get('records', []):
            self.reference(cgm['source']['path'], entry['index']+1, 1, entry['image'],
                           'cgm_collection_record', 'g00', location_unit='record_index_plus_one')
        self.link_semantic_models()

    def link_semantic_models(self):
        """One-way provenance: this catalogue references child semantic models.

        The child models never receive a catalogue hash. Their independent
        source, generator and data identities must agree before attachment.
        Runtime observations belong to the separate verification ledger.
        """
        tone_path = MODEL/'tone-curves.json'
        tone = load(tone_path)
        tcc = self.resources['tcc:tcdata']
        tone_source = tcc['source']['sha256']
        verification = tone['verification']
        if (tone['source']['sha256'] != tone_source or
                tone['original_source']['sha256'] != tone_source or
                verification['encoded_sha256'] != tone_source or
                not all(verification[key] for key in ('all_source_bytes_round_trip',
                    'source_offset_bounds_and_overlap_checked', 'all_1000_slots_checked',
                    'siglus_ssu_all_fields_cross_check', 'official_copy_byte_identical')) or
                len(tone['records']) != tone['header']['count']):
            raise ValueError('TCC structured model source or verification differs from inventory')
        tone_tool = self.file(BASE/tone['generator']['path'], tone['generator']['sha256'])
        if tone_tool['sha256'] != tone['generator']['sha256']:
            raise ValueError('TCC structured model generator has changed')
        tcc.update(status='structured_decode',
            structured_decode=dict(model=self.file(tone_path), tool=tone_tool,
                source_sha256=tone_source, round_trip_sha256=verification['encoded_sha256'],
                curve_count=len(tone['records']), curve_ids=[r['index'] for r in tone['records']],
                decoded_fields=['1000-slot offset table', 'record type and payload size',
                    '14 preserved signed subheader words', 'all 256-entry RGB lookup tables'],
                native_static_evidence=tone['engine_evidence']['source'],
                semantic_boundary=tone['semantic_boundary'],
                runtime_pixel_verified=False),
            limitation='Curve bytes and RGB upload order are recovered. Effective GPU sampling, interpolation precision and full pixel equivalence remain unverified.')

        audio_path = MODEL/'audio-semantics.json'
        audio = load(audio_path)
        contract = audio['semantic_contract']
        if (contract['status'] != 'native_static_confirmed_for_this_build' or
                audio['summary']['bgm_count'] != EXPECTED['bgm'] or
                not all(audio['summary'][key] for key in ('all_headers_and_lengths_match',
                    'all_fresh_decodes_match_reference_wav', 'all_ranges_valid'))):
            raise ValueError('Audio semantic model lacks the complete static BGM contract')
        audio_file = self.file(audio_path)
        audio_tool = self.file(BASE/audio['tool']['path'], audio['tool']['sha256'])
        config = self.file(ROOT/'config/Gameexe.ini', audio['config']['sha256'])
        if audio_tool['sha256'] != audio['tool']['sha256'] or config['sha256'] != audio['config']['sha256']:
            raise ValueError('Audio semantic model generator or configuration has changed')
        linked = set()
        for track in audio['tracks']:
            identifiers, _, _ = self.resolve(track['resource_name'], 'bgm')
            if len(identifiers) != 1 or identifiers[0] in linked:
                raise ValueError(f'Audio track has ambiguous or repeated inventory binding: {track["resource_name"]}')
            identifier = identifiers[0]
            resource = self.resources[identifier]
            original = resource['original_bgm_config']
            values = [value.strip() for value in original['raw_values']]
            expected_key = f'#BGM.{track["index"]:03d}'
            raw = track['raw']
            if (original['key'] != expected_key or len(values) != 5 or
                    values[:2] != [track['logical_name'], track['resource_name']] or
                    [int(value, 10) for value in values[2:]] != [raw['start'], raw['end'], raw['loop_restart']] or
                    resource['source']['sha256'] != track['nwa']['sha256'] or
                    not any(export['sha256'] == track['wav']['sha256'] for export in resource['exports']) or
                    track['verification']['native_range_contract'] != contract['status']):
                raise ValueError(f'Audio track differs from original configuration or inventory: {identifier}')
            config_sites = [self.references[i] for i in resource['use_sites']
                if self.references[i].get('config_key') == expected_key]
            if len(config_sites) != 1 or config_sites[0]['line'] != track['source']['line']:
                raise ValueError(f'Audio track configuration use site differs: {identifier}')
            resource['audio_semantics'] = dict(model=audio_file, tool=audio_tool,
                source_sha256=resource['source']['sha256'], config_sha256=config['sha256'],
                track_index=track['index'], config_key=expected_key,
                config_reference_id=config_sites[0]['id'], config_line=track['source']['line'],
                status=contract['status'], static_loop_contract_recovered=True,
                position_unit=contract['position_unit'], semantic_contract=contract,
                effective=track['effective'], source_format=track['nwa']['header'],
                static_verification=track['verification'], native_engine=dict(
                    path=audio['native_engine']['path'], sha256=audio['native_engine']['sha256']),
                runtime_verified=False)
            original['note'] = ('Numeric fields are retained verbatim; audio_semantics links the recovered static '
                                'sample-frame loop contract. Runtime loop behavior is not verified by this catalogue.')
            linked.add(identifier)
        if linked != {i for i, r in self.resources.items() if r['kind'] == 'bgm'}:
            raise ValueError('Audio semantic model does not bind every BGM resource exactly once')

    def finish(self):
        counts = Counter(r['kind'] for r in self.resources.values())
        counts = dict(g00=counts['g00'], image_files=sum(sum(f['role'] == 'image' for f in r['exports']) for r in self.resources.values() if r['kind'] == 'g00'),
                      gan=counts['gan'], gan_sets=sum(r['set_count'] for r in self.resources.values() if r['kind'] == 'gan'),
                      gan_frames=sum(r['frame_count'] for r in self.resources.values() if r['kind'] == 'gan'),
                      bgm=counts['bgm'], voice_archives=counts['ovk'], voice=counts['voice'], sfx=counts['sfx'], movie=counts['movie'],
                      dbs=counts['dbs'], cgm=counts['cgm'], tcc=counts['tcc'], script_sources=counts['ss']+counts['inc'], compiled_scenes=counts['compiled'])
        mismatches = {key: dict(expected=value, actual=counts.get(key)) for key, value in EXPECTED.items() if counts.get(key) != value}
        resolution = Counter(r['resolution'] for r in self.references)
        missing = [r['id'] for r in self.references if r['resolution'] == 'missing']
        dynamic = [r['id'] for r in self.references if r['resolution'] == 'dynamic']
        ambiguous = [r['id'] for r in self.references if r['resolution'].startswith('ambiguous') or len(r['resources']) > 1]
        no_refs = [i for i, r in self.resources.items() if not r['use_sites'] and r['kind'] not in ('ss','inc','compiled','ovk','key')]
        diagnostics = dict(version=1, counts=counts, expected_counts=EXPECTED, count_mismatches=mismatches,
            source_hash_mismatches=self.source_mismatches, export_failures=self.export_failures,
            static_reference_count=len(self.references), reference_resolution_counts=dict(sorted(resolution.items())),
            missing_literal_reference_ids=missing, unresolved_expression_reference_ids=dynamic,
            ambiguous_reference_ids=ambiguous, resources_without_static_uses=no_refs,
            gan_default_image_diagnostics=[d for d in self.dependencies if d.get('resolution') == 'missing' or d.get('patterns_missing_from_authored_image')],
            limitations=[
                'Static source order is not execution order; condition branches and arbitrary filename functions are not evaluated.',
                'Case-fold matches are retained separately; use canonical IDs when porting to case-sensitive filesystems.',
                'Missing literals identify absent packaged names, not proven reachable runtime failures; language/engine filename rewriting may intervene.',
                'A GAN default image is not necessarily the image bound to a reused runtime object.',
                'Resources without static uses may be selected dynamically; this is not an unused-resource deletion list.',
                'All supplied TCC curve bytes and RGB upload order are decoded; effective GPU sampling precision, colour space and full pixel equivalence remain unverified.',
                'All 51 BGM configuration rows link the recovered static sample-frame range/loop contract; original-engine audible loop behavior and runtime playback remain unverified here.'
            ])
        archive = load(ROOT/'scripts/extraction.json')
        catalogue = dict(version=1, scope='All supplied game resources and static source dependencies; no original code is executed.',
            excluded_inputs=['savedata_zh','Profile','GLCache','旧版存档备份','SteamConfig.ini'],
            source_package=self.file(SOURCE/'SceneZH.pck', archive['archive_sha256']),
            generator=self.file(Path(__file__).resolve()), counts=counts,
            verification=dict(expected_counts_match=not mismatches, source_hashes_match=not self.source_mismatches,
                              content_mode='full_rehash_and_png_validation' if self.verify else 'sha256_cache_by_size_and_mtime',
                              computed_hashes_this_run=self.hashes_computed,
                              voice_payloads_byte_identical_to_ovk=self.voice_payloads_verified if self.verify else None,
                              note='Voice table IDs and archive bounds are verified in both modes. Strict mode also compares every OGG payload to its original OVK entry.'),
            resources=self.resources, source_documents=self.documents,
            resource_alias_definitions=dict(sorted(self.aliases.items())), references=self.references,
            dependencies=self.dependencies)
        digest_keys = ['source_package', 'counts', 'resources', 'source_documents',
                       'resource_alias_definitions', 'references', 'dependencies']
        payload = {key: catalogue[key] for key in digest_keys}
        catalogue['verification']['semantic_sha256'] = hashlib.sha256(
            json.dumps(payload, ensure_ascii=False, sort_keys=True, separators=(',', ':')).encode('utf-8')).hexdigest()
        catalogue['verification']['semantic_digest_keys'] = digest_keys
        write(MODEL/'resource-catalog.json', catalogue)
        write(MODEL/'resource-diagnostics.json', diagnostics)
        write(self.cache_path, self.cache)
        print(json.dumps(dict(counts=counts, count_mismatches=mismatches,
                              static_references=len(self.references), resolution=dict(resolution),
                              missing_literals=len(missing), dynamic_expressions=len(dynamic)), ensure_ascii=False, indent=2))
        if mismatches or self.source_mismatches or self.export_failures:
            raise SystemExit(1)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--verify-content', action='store_true', help='Rehash every known source/export and validate every exported image payload.')
    args = parser.parse_args()
    catalogue = Catalogue(args.verify_content)
    catalogue.inventory()
    catalogue.scan()
    catalogue.finish()


if __name__ == '__main__':
    main()
