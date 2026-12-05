"""Build the game's seekable 720p movie textures and gapless soundtrack from two MP4s."""
import hashlib
import json
from pathlib import Path
import struct
import subprocess
import sys
import tempfile

SOURCE = Path(__file__).resolve().parents[1] / "assets/cinematics/tv-ending"
PARTS = [SOURCE / f"After-Story-11m33s-16m17s-part{i}.mp4" for i in (1, 2)]
DURATION = 284
FPS_NUM, FPS_DEN = 24000, 1001


def run(*args, **kwargs):
    return subprocess.run([str(arg) for arg in args], check=True, **kwargs)


def ffmpeg(*args, **kwargs):
    return run("ffmpeg", "-nostdin", "-v", "error", *args, **kwargs)


def soundtrack(stage):
    # A standalone MP4 needs AAC preroll at the cut. Keep overlapping encoded
    # packets just once and use one continuous decoder to preserve the audio seam.
    packet_lists = []
    for part in PARTS:
        probe = run("ffprobe", "-v", "error", "-select_streams", "a:0", "-show_packets",
                    "-show_data_hash", "sha256", "-show_entries", "packet=data_hash,side_data_list",
                    "-of", "json", part, capture_output=True)
        packet_lists.append(json.loads(probe.stdout)["packets"])
    first, second = packet_lists
    tail = [p["data_hash"] for p in first[-16:]]
    head = [p["data_hash"] for p in second[:16]]
    overlap = max((n for n in range(1, 17) if tail[-n:] == head[:n]), default=0)
    priming = next(item["skip_samples"] for item in first[0]["side_data_list"]
                   if item["side_data_type"] == "Skip Samples")
    aac = stage / "joined.aac"
    with aac.open("wb") as output:
        for part, count in [(PARTS[0], len(first) - overlap), (PARTS[1], len(second))]:
            ffmpeg("-ignore_editlist", 1, "-i", part, "-map", "0:a:0", "-c:a", "copy",
                   "-frames:a", count, "-f", "adts", "-", stdout=output)
    ffmpeg("-i", aac, "-af", f"atrim=start_sample={priming}:end_sample={priming + DURATION * 48000}",
           "-ac", 2, "-ar", 48000, "-c:a", "libvorbis", "-q:a", 6, stage / "soundtrack.ogg")


def pack_staged_frames(frames, stage, bank_limit=24 * 1024 * 1024):
    """Consume generated temporary frames; retain only the current bank.

    Only files created in the private staging directory are accepted. The
    input order, duplicate markers and bank format are unchanged.
    """
    if any(frame.parent != stage or frame.is_symlink() or not frame.is_file()
           for frame in frames):
        raise ValueError("frame is not a regular file in private staging")
    sizes = bytearray()
    banks = []
    previous = None
    bank = bytearray()
    for frame in frames:
        data = frame.read_bytes()
        frame.unlink()
        if data == previous:
            sizes.extend(struct.pack("<I", 0))
            continue
        if len(bank) + len(data) > bank_limit:
            banks.append(stage / f"frames-{len(banks):02}.mjpg")
            banks[-1].write_bytes(bank)
            bank.clear()
        bank.extend(data)
        sizes.extend(struct.pack("<I", len(data)))
        previous = data
    banks.append(stage / f"frames-{len(banks):02}.mjpg")
    banks[-1].write_bytes(bank)
    (stage / "sizes.le32").write_bytes(sizes)
    return banks


def main():
    dest = Path(sys.argv[1])
    dest.mkdir(parents=True, exist_ok=True)
    signature = hashlib.sha256(Path(__file__).read_bytes())
    for part in PARTS:
        with part.open("rb") as source:
            for block in iter(lambda: source.read(1024 * 1024), b""):
                signature.update(block)
    stamp = dest / "complete.json"
    if stamp.is_file():
        record = json.loads(stamp.read_text())
        if record["hash"] == signature.hexdigest() and all(
            (dest / name).is_file() and (dest / name).stat().st_size == size
            for name, size in record["files"].items()
        ):
            return
    with tempfile.TemporaryDirectory(dir=dest) as tmp:
        stage = Path(tmp)
        frames = []
        for i, part in enumerate(PARTS):
            ffmpeg("-i", part, "-map", "0:v:0", "-an", "-vf", "scale=1280:720:flags=lanczos,setsar=1",
                   "-fps_mode", "passthrough", "-q:v", 6, "-pix_fmt", "yuvj420p", "-threads", 4,
                   stage / f"{i}-%05d.jpg")
            frames.extend(sorted(stage.glob(f"{i}-*.jpg")))
        if abs(len(frames) - DURATION * FPS_NUM / FPS_DEN) > 1:
            raise ValueError(f"Unexpected frame count: {len(frames)}")
        soundtrack(stage)
        banks = pack_staged_frames(frames, stage)
        files = [*banks, stage / "soundtrack.ogg", stage / "sizes.le32"]
        record = {"hash": signature.hexdigest(), "files": {p.name: p.stat().st_size for p in files}}
        for path in files:
            path.replace(dest / path.name)
        for old in dest.glob("frames-*.mjpg"):
            if old.name not in record["files"]:
                old.unlink()
        (stage / "complete.json").write_text(json.dumps(record))
        (stage / "complete.json").replace(stamp)


if __name__ == "__main__":
    main()
