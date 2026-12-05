"""Validate the mapped segment ranges of an arm64 Mach-O executable."""
import argparse
import subprocess

CACHE_START = 0x180000000
CACHE_END = 0x300000000
TEXT_MINIMUM = 0x400000000
PAGEZERO_SIZE = 0x100000000


def segments(load_commands):
    segment = None
    for line in load_commands.splitlines():
        fields = line.split()
        if not fields:
            continue
        if fields[0] == "Load":
            if segment is not None:
                yield segment
            segment = None
        elif fields[:2] == ["cmd", "LC_SEGMENT_64"]:
            segment = {}
        elif segment is not None and fields[0] in {"segname", "vmaddr", "vmsize"}:
            segment[fields[0]] = fields[1]
    if segment is not None:
        yield segment


def check_layout(load_commands, require_relocated):
    mapped = list(segments(load_commands))
    if not mapped:
        raise ValueError("no LC_SEGMENT_64 entries found")
    pagezero = [s for s in mapped if s["segname"] == "__PAGEZERO"]
    if (len(pagezero) != 1 or int(pagezero[0]["vmaddr"], 16) != 0
            or int(pagezero[0]["vmsize"], 16) != PAGEZERO_SIZE):
        raise ValueError("expected standard 4 GiB __PAGEZERO")
    text = [s for s in mapped if s["segname"] == "__TEXT"]
    if len(text) != 1:
        raise ValueError("expected one __TEXT segment")
    for segment in mapped:
        name = segment["segname"]
        start = int(segment["vmaddr"], 16)
        end = start + int(segment["vmsize"], 16)
        print(f"{name:16s} {start:#018x}..{end:#018x}")
        if require_relocated and name != "__PAGEZERO" and end > start:
            if start < TEXT_MINIMUM:
                raise ValueError(f"{name} not above the requested 16 GiB base")
            if start < CACHE_END and end > CACHE_START:
                raise ValueError(f"{name} overlaps the ARM64 shared cache region")
    if require_relocated and int(text[0]["vmaddr"], 16) != TEXT_MINIMUM:
        raise ValueError("linker did not honor the requested __TEXT base")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("binary")
    parser.add_argument("--relocated", action="store_true")
    args = parser.parse_args()
    header = subprocess.check_output(["otool", "-hv", args.binary], text=True)
    if "PIE" not in header.split():
        raise SystemExit("Mach-O executable does not retain PIE")
    commands = subprocess.check_output(["otool", "-l", args.binary], text=True)
    check_layout(commands, args.relocated)


if __name__ == "__main__":
    main()
