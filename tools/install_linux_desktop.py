"""Register this checkout or portable Linux folder in the current user's app menu."""
from pathlib import Path
import os
import shutil
import subprocess
import sys

APP_ID = "org.springhill.clannad-remake"


def desktop_value(value):
    return str(value).replace("\\", "\\\\").replace("\n", r"\n").replace("\r", r"\r").replace("\t", r"\t")


def desktop_exec(path):
    value = str(path).replace("%", "%%")
    for char in ("\\", '"', "`", "$"):
        value = value.replace(char, "\\" + char)
    return desktop_value('"' + value + '"')


def install():
    if not sys.platform.startswith("linux"):
        raise SystemExit("Desktop registration is available on Linux only.")
    base = Path(__file__).resolve().parents[1]
    launcher = base / "launch.sh"
    if not launcher.is_file():
        launcher = base / "clannad-remake"
    if not launcher.is_file() or not os.access(launcher, os.X_OK):
        raise SystemExit(f"Executable launcher not found: {launcher}")
    source = base / "assets/branding/app-icon.png"
    template = base / f"packaging/linux/{APP_ID}.desktop.in"
    data = Path(os.environ.get("XDG_DATA_HOME") or Path.home() / ".local/share")
    if not data.is_absolute():
        data = Path.home() / ".local/share"
    icon = data / f"icons/{APP_ID}.png"
    entry = data / f"applications/{APP_ID}.desktop"
    contents = template.read_text(encoding="utf-8")
    for key, value in {
        # Keep the executable token independent of installation-path characters.
        "@EXEC@": "/usr/bin/env -- " + desktop_exec(launcher),
        "@WORKDIR@": desktop_value(base),
        "@ICON@": desktop_value(icon),
    }.items():
        contents = contents.replace(key, value)
    icon.parent.mkdir(parents=True, exist_ok=True)
    entry.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, icon)
    entry.write_text(contents, encoding="utf-8")
    if shutil.which("update-desktop-database"):
        subprocess.run(["update-desktop-database", str(entry.parent)], check=True)
    print(f"Installed desktop entry: {entry}")
    print(f"Installed application icon: {icon}")


if __name__ == "__main__":
    install()
