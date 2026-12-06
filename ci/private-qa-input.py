#!/usr/bin/env python3
"""Acquire player-provided private input inside this disposable build only."""
import collections
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import shutil
import stat
import sys
import urllib.parse
import urllib.request
import zipfile

FORMATS = {'.nwa', '.ovk', '.g00', '.omv', '.wmv'}
SKIP = {'save', 'saves', 'savedata', 'save_data', 'userdata', 'user_data', 'steamuserdata'}

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


def extract_media(archive, root):
    names, counts, entries = set(), collections.Counter(), []
    total = 0
    with zipfile.ZipFile(archive) as z:
        for item in z.infolist():
            name = item.filename
            path = PurePosixPath(name)
            if not path.parts or name.startswith('/') or '\\' in name or ':' in name or '..' in path.parts or '\x00' in name:
                raise ValueError('Unsafe archive path')
            folded = '/'.join(path.parts).casefold()
            if folded in names:
                raise ValueError('Duplicate archive path')
            names.add(folded)
            ext = path.suffix.casefold()
            if item.is_dir() or ext not in FORMATS or any(p.casefold() in SKIP for p in path.parts[:-1]):
                continue
            mode = item.external_attr >> 16 if item.create_system == 3 else 0
            if stat.S_IFMT(mode) not in (0, stat.S_IFREG):
                raise ValueError('Non-regular media member')
            counts[ext] += 1
            total += item.file_size
            entries.append((item, path))
        if not all(counts[e] for e in ('.nwa','.ovk','.g00')) or not (counts['.wmv'] or counts['.omv']):
            raise ValueError('Required media categories missing')
        if total > 12 * 1024**3 or shutil.disk_usage(root.parent).free < total + 1024**3:
            raise ValueError('Private input exceeds disk allowance')
        root.mkdir(mode=0o700)
        for item, path in entries:
            target = root.joinpath(*path.parts)
            target.parent.mkdir(parents=True, exist_ok=True, mode=0o700)
            with z.open(item) as src, target.open('xb') as dst:
                shutil.copyfileobj(src, dst, length=1024*1024)
            if target.stat().st_size != item.file_size:
                raise ValueError('Extracted length mismatch')
    print(f'PRIVATE_MEDIA_INPUT=PASS files={sum(counts.values())} bytes={total}')


def main(scratch):
    value = json.loads(os.environ.pop('CLANNAD_PRIVATE_QA_INPUT'))
    url = value['url']
    expected = value['sha256']
    length = value['bytes']
    parts = urllib.parse.urlsplit(url)
    if parts.scheme != 'https' or parts.hostname != 'cdn.storagetobox.com' or parts.username or parts.password or parts.fragment:
        raise ValueError('Unexpected input host')
    if type(length) is not int or not 0 < length <= 8*1024**3 or not re.fullmatch('[0-9a-f]{64}', expected):
        raise ValueError('Invalid expected input identity')
    archive = scratch / 'private-input.zip'
    digest = hashlib.sha256()
    size = 0
    opener = urllib.request.build_opener(NoRedirect())
    with opener.open(urllib.request.Request(url, headers={'User-Agent':'Private QA download'}), timeout=60) as res, archive.open('xb') as dst:
        if res.status != 200:
            raise ValueError('Unexpected download response')
        for block in iter(lambda: res.read(1024*1024), b''):
            size += len(block)
            if size > length:
                raise ValueError('Unexpected download length')
            digest.update(block)
            dst.write(block)
    if size != length or digest.hexdigest() != expected:
        raise ValueError('Input identity mismatch')
    print('PRIVATE_ARCHIVE_IDENTITY=PASS', flush=True)
    extract_media(archive, scratch / 'original')
    archive.unlink()  # disposable local copy; only needed media remains for tests

if __name__ == '__main__':
    try:
        main(Path(sys.argv[1]).resolve(strict=True))
    except Exception as e:
        # Do not print exception text, URL, paths, response bodies or credentials.
        print('PRIVATE_MEDIA_INPUT=FAIL category=' + type(e).__name__, file=sys.stderr)
        sys.exit(1)
