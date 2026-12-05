"""Build and archive a minimal locally signed macOS application bundle.

The caller supplies its already built executable and plist; this module never
locates or packages a resource root, signing credentials, or other assets.
"""
from dataclasses import dataclass
from pathlib import Path, PurePosixPath
import os
import plistlib
import platform
import re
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


@dataclass(frozen=True)
class MachO:
    arch: str
    minimum: str
    dependencies: tuple


def _tool(*args):
    return subprocess.check_output([str(arg) for arg in args], text=True)


def _version(value):
    if not re.fullmatch(r"\d+(?:\.\d+){0,2}", value):
        raise ValueError("Invalid macOS version: " + value)
    parts = tuple(map(int, value.split(".")))
    return parts + (0,) * (3 - len(parts))


def native_macos_arch():
    """Reject a translated Python process rather than mislabel a stale build."""
    arch = platform.machine().lower()
    if arch not in ("arm64", "x86_64"):
        raise ValueError("Unsupported native macOS architecture: " + arch)
    if arch == "x86_64":
        translated = _tool("sysctl", "-in", "sysctl.proc_translated").strip()
        if translated == "1":
            raise ValueError("Use native arm64 Python instead of running the packager under Rosetta")
        if translated not in ("", "0"):
            raise ValueError("Cannot verify native Intel Python architecture")
    return arch


def inspect_macho(binary, expected_arch, system_version):
    """Validate the real single-slice executable and minimal app dependency policy."""
    binary = Path(binary)
    arch = _tool("lipo", "-archs", binary).split()
    if expected_arch not in ("arm64", "x86_64") or arch != [expected_arch]:
        raise ValueError(f"Expected native {expected_arch} Mach-O, found: {' '.join(arch)}")
    header = _tool("otool", "-hv", binary).splitlines()[1:]
    if not any(re.search(r"\b(?:MH_)?EXECUTE\b", line) for line in header):
        raise ValueError("Mach-O is not an executable")
    # A minimal bundle intentionally contains no libraries. Refuse local,
    # Homebrew, @rpath, or other third-party linked paths rather than claim
    # that this package is portable or silently bundle their contents.
    dependencies = []
    for line in _tool("otool", "-L", binary).splitlines()[1:]:
        match = re.fullmatch(r"\s*(.+?)\s+\(compatibility version .+\)", line)
        if not match:
            raise ValueError("Unrecognized otool dependency output: " + line)
        dependency = match.group(1)
        parts = PurePosixPath(dependency).parts
        if (".." in parts or not dependency.startswith(("/usr/lib/", "/System/Library/"))):
            raise ValueError("Non-system linked dependency: " + dependency)
        dependencies.append(dependency)
    if not dependencies:
        raise ValueError("No linked system libraries reported")

    minimums = []
    for command in re.split(r"(?m)^Load command \d+\s*$", _tool("otool", "-l", binary)):
        kind = re.search(r"(?m)^\s*cmd\s+(\S+)\s*$", command)
        if not kind:
            continue
        if kind[1] == "LC_BUILD_VERSION":
            target = re.search(r"(?m)^\s*platform\s+(\S+)\s*$", command)
            minimum = re.search(r"(?m)^\s*minos\s+(\S+)\s*$", command)
            if not target or target[1].lower() not in ("1", "macos") or not minimum:
                raise ValueError("Mach-O is not built for macOS")
            minimums.append(minimum[1])
        elif kind[1].startswith("LC_VERSION_MIN_"):
            minimum = re.search(r"(?m)^\s*version\s+(\S+)\s*$", command)
            if kind[1] != "LC_VERSION_MIN_MACOSX" or not minimum:
                raise ValueError("Mach-O is not built for macOS")
            minimums.append(minimum[1])
    if len(minimums) != 1:
        raise ValueError("Expected one macOS minimum-version load command")
    minimum = minimums[0]
    if _version(minimum) > _version(system_version):
        raise ValueError(f"Executable requires macOS {minimum}, newer than host {system_version}")
    if _version(minimum) < (11, 0, 0) and expected_arch == "arm64":
        raise ValueError("Apple Silicon Mach-O minimum macOS version must be 11.0 or newer")
    return MachO(expected_arch, minimum, tuple(dependencies))


def verify_extracted_app(archive, app, binary, plist, expected, system_version, files, root):
    """Extract only our generated ZIP to private staging and verify without launching."""
    with tempfile.TemporaryDirectory(prefix=".extract-", dir=archive.parent) as temp:
        extracted = Path(temp)
        subprocess.run(["ditto", "-x", "-k", str(archive), str(extracted)], check=True)
        app = extracted / app.relative_to(root)
        binary = extracted / binary.relative_to(root)
        expected_paths = {extracted / path.relative_to(root) for path in files}
        actual_paths = {path for path in extracted.rglob("*") if not path.is_dir() or path.is_symlink()}
        if actual_paths != expected_paths or any(path.is_symlink() for path in actual_paths):
            raise ValueError("Extracted ZIP does not match the expected regular files")
        if plistlib.loads((app / "Contents/Info.plist").read_bytes()) != plist:
            raise ValueError("Extracted Info.plist differs from staging")
        if stat.S_IMODE(binary.stat().st_mode) != 0o755:
            raise ValueError("Extracted executable mode is not 0755")
        if inspect_macho(binary, expected.arch, system_version) != expected:
            raise ValueError("Extracted Mach-O metadata differs from source")
        subprocess.run(["codesign", "--verify", "--strict", "--verbose=2", str(app)], check=True)


def _final_paths(output):
    archive = output.with_name(output.name + ".zip")
    return output, archive, Path(str(archive) + ".sig"), Path(str(archive) + ".sha256")


def _require_new_output(output):
    if any(path.exists() or path.is_symlink() for path in _final_paths(output)):
        raise FileExistsError("Package output already exists; leave it intact and select a fresh version: " + str(output))


def _publish(staging, output, signed):
    """Publish via no-overwrite links, ZIP last; roll back only our own new outputs."""
    final_dir, final_zip, final_sig, final_sum = _final_paths(output)
    stage_dir = staging / final_dir.name
    _require_new_output(output)
    links = []
    if signed:
        links += [(staging / p.name, p) for p in (final_sig, final_sum)]
        stage_cert = staging / "Murongxin-signing-certificate.pem"
        final_cert = output.parent / stage_cert.name
        if final_cert.exists() or final_cert.is_symlink():
            if final_cert.is_symlink() or not final_cert.is_file() or final_cert.read_bytes() != stage_cert.read_bytes():
                raise FileExistsError("Existing publisher certificate differs; refusing to overwrite it")
        else:
            links.append((stage_cert, final_cert))
    links.append((staging / final_zip.name, final_zip))
    for source, _ in links:
        if source.is_symlink() or not source.is_file() or not source.stat().st_size:
            raise ValueError("Missing or empty staged publication file: " + source.name)

    created = []
    reserved = moved = False
    try:
        # Reserve atomically, then rename only our own new empty directory.
        # Other package invocations cooperate under the dist lock.
        final_dir.mkdir()
        reserved = True
        os.replace(stage_dir, final_dir)
        moved = True
        for source, destination in links:
            created.append((source, destination))
            os.link(source, destination)  # EEXIST is fail-closed; never overwrite.
    except BaseException:
        for source, destination in reversed(created):
            if destination.exists() and not destination.is_symlink() and destination.samefile(source):
                destination.unlink()
        if moved:
            os.replace(final_dir, stage_dir)
        elif reserved:
            final_dir.rmdir()
        raise
    return final_zip


def package_macos(output, source, app_name, plist, notices, expected, system_version,
                  package_checker, signer=None):
    """Stage a minimal app, verify extracted ZIP, sign if requested, then publish locally.

    All packaging work lives in a unique private directory on the destination
    filesystem; a failed build or validation leaves the final names untouched.
    """
    # fcntl is intentionally imported here: the Windows packager imports this
    # module but must never execute macOS-specific paths.
    import fcntl

    output, source = Path(output), Path(source)
    output.parent.mkdir(parents=True, exist_ok=True)
    # Keep one durable lock inode for cooperating local packagers.
    with (output.parent / ".macos-package.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        _require_new_output(output)
        with tempfile.TemporaryDirectory(prefix=".macos-package-", dir=output.parent) as temp:
            staging = Path(temp)
            stage_output = staging / output.name
            stage_output.mkdir()
            app = stage_output / app_name
            plist = dict(plist, LSMinimumSystemVersion=expected.minimum)
            binary, files = build_app(app, source, plist)
            if inspect_macho(binary, expected.arch, system_version) != expected:
                raise ValueError("Staged Mach-O metadata differs from source")
            for origin, relative in notices:
                destination = stage_output / relative
                if (not destination.is_relative_to(stage_output)
                        or ".." in destination.relative_to(stage_output).parts
                        or destination.is_relative_to(app)):
                    raise ValueError("Notice path is outside package output or inside the signed app")
                if destination in files:
                    raise ValueError("Duplicate package notice")
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(origin, destination)
                files.append(destination)
            package_checker(stage_output)
            archive = staging / (output.name + ".zip")
            write_zip(archive, stage_output, files, binary)
            verify_extracted_app(archive, app, binary, plist, expected, system_version, files, staging)
            if signer is not None:
                signer(archive)
            result = _publish(staging, output, signer is not None)
    return result
