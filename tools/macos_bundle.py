"""Build and archive a minimal locally signed macOS application bundle.

The caller supplies its already built executable and plist; this module never
locates or packages a resource root, signing credentials, or other assets.
"""
from pathlib import Path
import os
import plistlib
import shutil
import stat
import subprocess
import tempfile
import zipfile


def build_app(app, source, plist):
    """Create a fresh, minimal app and seal its contents with ad-hoc signing."""
    app, source = Path(app), Path(source)
    if plist.get("CFBundlePackageType") != "APPL" or plist.get("CFBundleExecutable") != source.name:
        raise ValueError("Info.plist does not identify the supplied app executable")
    if not source.is_file():
        raise ValueError("Missing app executable")
    app.mkdir(parents=True, exist_ok=False)
    contents = app / "Contents"
    binary = contents / "MacOS" / source.name
    binary.parent.mkdir(parents=True)
    shutil.copy2(source, binary)
    binary.chmod(0o755)
    info = contents / "Info.plist"
    with info.open("wb") as stream:
        plistlib.dump(plist, stream)
    # Seal the bundle only after its executable, plist and modes are final.
    # This is local ad-hoc signing, independent of the publisher archive signature.
    subprocess.run(["codesign", "--force", "--sign", "-", str(app)], check=True)
    subprocess.run(["codesign", "--verify", "--strict", "--verbose=2", str(app)], check=True)
    seal = contents / "_CodeSignature" / "CodeResources"
    files = [info, binary, seal]
    if any(p.is_symlink() or not p.is_file() for p in files):
        raise ValueError("Signed app is missing a regular bundle entry or resource seal")
    # Refuse unlisted or stale bundle payloads rather than archive a partially
    # signed package. Nested helpers will require a separate explicit design.
    if {p for p in app.rglob("*") if not p.is_dir() or p.is_symlink()} != set(files):
        raise ValueError("Unexpected file or link in minimal signed app")
    return binary, files


def write_zip(archive, output, files, binary):
    """Archive explicit files; verify Unix modes and names before publishing locally."""
    archive, output, binary = Path(archive), Path(output), Path(binary)
    files = list(map(Path, files))
    names = []
    for path in files:
        # No aliases, escaping paths, or implicit resource collection.
        if not path.is_relative_to(output) or ".." in path.relative_to(output).parts:
            raise ValueError("ZIP member is outside package output")
        relative = path.relative_to(output.parent)
        if not path.is_file() or any(p.is_symlink() for p in (path, *path.parents)
                                    if p.is_relative_to(output)):
            raise ValueError("ZIP members must be regular files without symlink ancestors")
        names.append(relative.as_posix())
    executable = binary.relative_to(output.parent).as_posix()
    if len(set(names)) != len(names) or executable not in names:
        raise ValueError("Duplicate ZIP path or missing executable")
    # Do not leave a partial archive or replace an existing archive on failure.
    fd, tmp = tempfile.mkstemp(prefix=archive.name + ".", suffix=".tmp", dir=archive.parent)
    os.close(fd)
    try:
        with zipfile.ZipFile(tmp, "w", zipfile.ZIP_DEFLATED) as zf:
            for path, name in zip(files, names):
                zf.write(path, name)
        with zipfile.ZipFile(tmp) as zf:
            if zf.namelist() != names:
                raise ValueError("Unexpected ZIP member list")
            entry = zf.getinfo(executable)
            mode = entry.external_attr >> 16
            if entry.create_system != 3 or not stat.S_ISREG(mode) or not mode & stat.S_IXUSR or not entry.file_size:
                raise ValueError("ZIP executable lacks a regular Unix executable entry")
        os.replace(tmp, archive)
    finally:
        Path(tmp).unlink(missing_ok=True)
