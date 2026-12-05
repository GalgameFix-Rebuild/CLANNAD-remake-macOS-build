"""Check that public sources and native packages use external original-game audio."""
from pathlib import Path
import argparse
import json
import mmap
import os
import subprocess
import tempfile

MARKER = b"CLANNAD_AUDIO_POLICY_EXTERNAL_ORIGINAL_V1"
ALLOWED_AUDIO = {"assets/audio/menu-hover.wav"}
MEDIA = {".ogg", ".wav", ".mp3", ".flac", ".nwa", ".ovk", ".mp4", ".wmv"}


def check_source(source):
    source = Path(source).resolve()
    policy = json.loads((source / "packaging/audio-policy.json").read_text())
    if policy.get("schema") != 1 or policy.get("original_audio_embedded") is not False or policy.get("original_audio_distributed") is not False:
        raise ValueError("Source branch has not adopted the external-original-audio policy; synchronize it before releasing")
    result = subprocess.run(["git", "-C", str(source), "ls-files", "-z", "assets/audio"], check=True, capture_output=True)
    tracked = result.stdout.decode().split("\0")
    forbidden = [p for p in tracked if Path(p).suffix.lower() in MEDIA and p not in ALLOWED_AUDIO]
    if forbidden:
        raise ValueError(f"Public source still tracks {len(forbidden)} original audio files: {forbidden[0]}")
    # Catch literal Rust includes even in tests: clean checkouts must compile without these files.
    import re
    for file in (source / "src").rglob("*.rs"):
        for value in re.findall(r'include_bytes!\s*\(\s*"([^"]*assets/audio/[^\"]+)"', file.read_text()):
            if not value.endswith("/menu-hover.wav"):
                raise ValueError(f"Original audio include remains in {file.relative_to(source)}: {value}")


def check_binary(binary, missing_source=False):
    binary = Path(binary).resolve()
    with binary.open("rb") as stream, mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as data:
        if data.find(MARKER) < 0:
            raise ValueError("Executable predates the external-audio policy; rebuild it before packaging")
    result = subprocess.run([str(binary), "--audio-policy"], check=True, capture_output=True, text=True, timeout=10)
    policy = json.loads(result.stdout)
    if policy.get("original_audio_embedded") is not False or policy.get("policy", "").encode() != MARKER:
        raise ValueError("Executable is not an external-original-audio build")
    if missing_source:
        with tempfile.TemporaryDirectory(prefix="clannad-no-audio-", dir=binary.parent) as directory:
            isolated = Path(directory) / binary.name
            os.link(binary, isolated)
            result = subprocess.run([str(isolated), "--check-audio-setup"], cwd=directory,
                                    capture_output=True, text=True, timeout=30)
        if result.returncode == 0 or "请选择原版游戏安装目录" not in result.stdout + result.stderr:
            raise ValueError("Executable bypassed original-audio setup without local audio")


def check_package(folder):
    folder = Path(folder)
    forbidden = [p for p in (folder / "assets/audio").rglob("*")
                 if p.is_file() and p.suffix.lower() in MEDIA
                 and p.relative_to(folder).as_posix() not in ALLOWED_AUDIO]
    if forbidden:
        raise ValueError(f"Public package contains original audio: {forbidden[0].relative_to(folder)}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--source", type=Path)
    parser.add_argument("--binary", type=Path)
    parser.add_argument("--package", type=Path)
    parser.add_argument("--expect-missing-source", action="store_true")
    args = parser.parse_args()
    if not any([args.source, args.binary, args.package]): parser.error("Choose --source, --binary or --package")
    try:
        if args.source: check_source(args.source)
        if args.binary: check_binary(args.binary, args.expect_missing_source)
        if args.package: check_package(args.package)
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        raise SystemExit(f"Audio distribution policy failed: {error}")
    print("External-original-audio policy: passed")
