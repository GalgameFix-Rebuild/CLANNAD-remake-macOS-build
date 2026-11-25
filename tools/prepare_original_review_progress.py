"""Create an isolated SiglusEngine global save from a recorded remake QA profile."""
import argparse
import hashlib
import json
from pathlib import Path
import re

from siglus_ssu.sav import _parse_global_or_config, apply_global_txt

BASE = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('profile', type=Path)
    parser.add_argument('output', type=Path, help='New directory, never an existing save directory')
    parser.add_argument('--index', type=int)
    parser.add_argument('--template', type=Path,
                        default=BASE.parent / '【官方中文】CLANNAD/savedata_zh/global.sav')
    args = parser.parse_args()
    profile = json.loads(args.profile.read_text())
    if args.index is not None:
        profile = profile[args.index]
    flags = profile['flags']
    definitions = (BASE / 'reference/original/scripts/source/_CL_sys01.inc').read_text()
    banks = {name.replace('＠', '@'): int(index) for name, index in re.findall(
        r'(?im)^#define\s+(＠\S+)\s+G\[(\d+)\]', definitions) if int(index) < 64}
    unknown = flags.keys() - banks.keys()
    if unknown:
        parser.error(f'Unmapped story flags: {sorted(unknown)}')
    original = args.template.read_bytes()
    before = _parse_global_or_config(original)['payload']
    # Begin at the original extras title. The game evaluates the actual After Story
    # requirements and upgrades the title itself on startup.
    values = {index: flags.get(name, 0) for name, index in banks.items()}
    values[1007] = values[1008] = 1
    edits = '\n'.join(f'G[{index}]: {value}' for index, value in sorted(values.items()))
    prepared, _ = apply_global_txt(original, edits.encode())
    after = _parse_global_or_config(prepared)['payload']
    expected = list(before['G'])
    for index, value in values.items():
        expected[index] = value
    assert after == {**before, 'G': expected}
    assert args.template.read_bytes() == original
    args.output.mkdir(parents=True, exist_ok=False)
    (args.output / 'global.sav').write_bytes(prepared)
    print(json.dumps(dict(profile=str(args.profile), profile_index=args.index,
                          initial_title_mode=1, recorded_flags=flags,
                          original_sha256=hashlib.sha256(original).hexdigest(),
                          prepared_sha256=hashlib.sha256(prepared).hexdigest(),
                          provenance='Prepared test progress. Original school routes were not played to create this save.'),
                     ensure_ascii=False, indent=2))


if __name__ == '__main__':
    main()
