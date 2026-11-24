"""Preview a title-screen collection using an isolated Linux save directory."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile


def main():
    parser = argparse.ArgumentParser(description="在临时进度中预览标题页光玉")
    parser.add_argument("count", type=int, choices=range(14), metavar="0–13")
    count = parser.parse_args().count
    root = Path(__file__).resolve().parents[1]
    with (root / "assets/story/opening.json").open(encoding="utf-8") as story:
        story_id = json.load(story)["id"]
    with tempfile.TemporaryDirectory(prefix="clannad-title-", dir=os.getenv("XDG_RUNTIME_DIR")) as data:
        saves = Path(data) / "clannad-remake" / "saves" / story_id
        saves.mkdir(parents=True)
        (saves / "story-progress.json").write_text(
            json.dumps({"flags": {"@光": count}}, ensure_ascii=False), encoding="utf-8"
        )
        return subprocess.run(
            ["bash", "tools/build.sh", "run", "--locked"], cwd=root,
            env={**os.environ, "XDG_DATA_HOME": data},
        ).returncode


if __name__ == "__main__":
    raise SystemExit(main())
