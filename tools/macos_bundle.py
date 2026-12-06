"""Build and archive a minimal locally signed macOS application bundle.

The caller supplies its already built executable and plist. The default app
contains no external resources. A separately authorized local resource plan
can be staged before signing; no tree scanning or credential discovery.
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
import tarfile
import tempfile
import zipfile

from bundle_resources import file_digest, read_resource_plan, stage_resources


def _sign(path):
    subprocess.run(["codesign", "--force", "--sign", "-", str(path)], check=True)


def _verify_signature(path):
    subprocess.run(["codesign", "--verify", "--strict", "--verbose=2", str(path)], check=True)


def build_app(app, source, plist, resource_root=None, helper=None):
    """Create a fresh app and seal its explicit contents with ad-hoc signing."""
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
    # Query the staged executable itself, not a mutable source path or a
    # potentially stale sidecar from another Cargo build.
    resources = (stage_resources(read_resource_plan(binary, resource_root), contents / "Resources")
                 if resource_root is not None else {})
    helper_files = []
    if helper is not None:
        nested = contents / "Helpers" / "ffmpeg"
        nested.parent.mkdir()
        shutil.copyfile(helper.binary, nested)
        nested.chmod(0o755)
        if file_digest(nested) != helper.binary_digest:
            raise ValueError("Staged helper differs from the prebuilt helper")
        # Sign nested executable code before signing the outer application.
        _sign(nested)
        _verify_signature(nested)
        helper_files.append(nested)
    # Seal the bundle only after its executable, plist, resources and modes are final.
    # This is local ad-hoc signing, independent of the publisher archive signature.
    _sign(app)
    _verify_signature(app)
    seal = contents / "_CodeSignature" / "CodeResources"
    files = [info, binary, seal, *resources, *helper_files]
    if any(p.is_symlink() or not p.is_file() for p in files):
        raise ValueError("Signed app is missing a regular bundle entry or resource seal")
    # Refuse unlisted or stale bundle payloads rather than archive a partially
    # signed package. The nested helper, if requested, is explicitly enumerated.
    if {p for p in app.rglob("*") if not p.is_dir() or p.is_symlink()} != set(files):
        raise ValueError("Unexpected file or link in signed app")
    for path, digest in resources.items():
        if stat.S_IMODE(path.stat().st_mode) != 0o644 or file_digest(path) != digest:
            raise ValueError("Signed app resource differs from staged source")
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


# Keep these pins synchronized with the standalone macOS recipe. Its official
# source archive is also included alongside the helper's LGPL license.
FFMPEG_ARCHIVE = "ffmpeg-8.1.4.tar.xz"
FFMPEG_SOURCE_SHA256 = "8155bdaf6640bfcec206d543a152832d1737a225eb64edf7d9e4f912f0f04bac"


@dataclass(frozen=True)
class AudioHelper:
    binary: Path
    binary_digest: str  # before local ad-hoc signing
    expected: MachO
    notices: tuple


def _regular_input(path, max_size=None):
    metadata = path.lstat()
    if not stat.S_ISREG(metadata.st_mode) or not metadata.st_size:
        raise ValueError("Helper input must be a nonempty regular file: " + path.name)
    if max_size is not None and metadata.st_size > max_size:
        raise ValueError("Oversized helper metadata: " + path.name)
    return path


def read_audio_helper(output, recipe, expected, system_version):
    """Inspect a prebuilt native helper and its precise local provenance inputs."""
    if expected.arch != "arm64":
        raise ValueError("The optional audio helper currently supports native arm64 only")
    directory = Path(output).resolve(strict=True)
    if not directory.is_dir():
        raise ValueError("Audio helper output is not a directory")
    binary = _regular_input(directory / "ffmpeg")
    if not binary.stat().st_mode & stat.S_IXUSR:
        raise ValueError("Prebuilt helper is not executable")
    archive_name = _regular_input(directory / "source.name", 256)
    if archive_name.read_text(encoding="utf-8").strip() != FFMPEG_ARCHIVE:
        raise ValueError("Unexpected FFmpeg source archive name")
    archive = _regular_input(directory / FFMPEG_ARCHIVE)
    if file_digest(archive) != FFMPEG_SOURCE_SHA256:
        raise ValueError("FFmpeg source archive digest differs from the pinned source")
    license_ = _regular_input(directory / "COPYING.LGPLv2.1", 256 * 1024)
    # Read one known file from the pinned source; do not extract the archive.
    with tarfile.open(archive, "r:xz") as source_tar:
        member = source_tar.getmember(FFMPEG_ARCHIVE.removesuffix(".tar.xz") + "/COPYING.LGPLv2.1")
        if not member.isfile() or member.size > 256 * 1024:
            raise ValueError("Invalid FFmpeg source license entry")
        with source_tar.extractfile(member) as stream:
            if stream.read() != license_.read_bytes():
                raise ValueError("FFmpeg license differs from the source archive")
    recipe = _regular_input(Path(recipe), 256 * 1024)
    build_info = _regular_input(directory / "BUILD-INFO.txt", 256 * 1024)
    # These are necessarily local evidence, not an independent attestation
    # that the helper was compiled from the source or is authorized to ship.
    metadata = {}
    for line in build_info.read_text(encoding="utf-8").splitlines():
        key, delimiter, value = line.partition("=")
        if delimiter and key in {"source_archive", "source_sha256", "helper_sha256",
                                 "deployment_target", "runtime_probe"}:
            if key in metadata:
                raise ValueError("Duplicate helper build-info key: " + key)
            metadata[key] = value
    digest = file_digest(binary)
    if (metadata.get("source_archive") != FFMPEG_ARCHIVE
            or metadata.get("source_sha256") != FFMPEG_SOURCE_SHA256
            or metadata.get("helper_sha256") != digest
            or metadata.get("runtime_probe") != "passed"
            or "deployment_target" not in metadata):
        raise ValueError("Incomplete or inconsistent helper build-info")
    helper_expected = inspect_macho(binary, "arm64", system_version)
    if (_version(helper_expected.minimum) > _version(expected.minimum)
            or _version(helper_expected.minimum) != _version(metadata["deployment_target"])):
        raise ValueError("Helper requires a newer macOS version than the app or differs from build-info")
    if any(not dep.startswith(("/usr/lib/", "/System/Library/Frameworks/"))
           for dep in helper_expected.dependencies):
        raise ValueError("Audio helper links outside approved system frameworks")
    return AudioHelper(binary, digest, helper_expected, (
        (archive, FFMPEG_ARCHIVE, FFMPEG_SOURCE_SHA256),
        (license_, "COPYING.LGPLv2.1", file_digest(license_)),
        (recipe, "build-audio-helper.sh", file_digest(recipe)),
        (build_info, "BUILD-INFO.txt", file_digest(build_info)),
        (archive_name, "source.name", file_digest(archive_name)),
    ))


def verify_extracted_app(archive, app, binary, plist, expected, system_version, files, root,
                         helper=None):
    """Extract only our generated ZIP to private staging and verify without launching."""
    with tempfile.TemporaryDirectory(prefix=".extract-", dir=archive.parent) as temp:
        extracted = Path(temp)
        subprocess.run(["ditto", "-x", "-k", str(archive), str(extracted)], check=True)
        app = extracted / app.relative_to(root)
        binary = extracted / binary.relative_to(root)
        expected_paths = {extracted / path.relative_to(root) for path in files}
        actual_paths = {path for path in extracted.rglob("*") if not path.is_dir() or path.is_symlink()}
        if actual_paths != expected_paths or any(not stat.S_ISREG(path.lstat().st_mode)
                                                  for path in actual_paths):
            raise ValueError("Extracted ZIP does not match the expected regular files")
        # Confirm all bytes and modes survived ZIP/extraction, including the
        # contents of Resources and notices outside the signed app.
        for source in files:
            target = extracted / source.relative_to(root)
            if (stat.S_IMODE(target.stat().st_mode) != stat.S_IMODE(source.stat().st_mode)
                    or target.stat().st_size != source.stat().st_size
                    or file_digest(target) != file_digest(source)):
                raise ValueError("Extracted ZIP bytes or mode differ from staging: " +
                                 str(source.relative_to(root)))
        if plistlib.loads((app / "Contents/Info.plist").read_bytes()) != plist:
            raise ValueError("Extracted Info.plist differs from staging")
        if stat.S_IMODE(binary.stat().st_mode) != 0o755:
            raise ValueError("Extracted executable mode is not 0755")
        if inspect_macho(binary, expected.arch, system_version) != expected:
            raise ValueError("Extracted Mach-O metadata differs from source")
        if helper is not None:
            nested = app / "Contents/Helpers/ffmpeg"
            if stat.S_IMODE(nested.stat().st_mode) != 0o755:
                raise ValueError("Extracted audio helper mode is not 0755")
            if inspect_macho(nested, "arm64", system_version) != helper.expected:
                raise ValueError("Extracted audio helper Mach-O metadata differs from source")
            _verify_signature(nested)
        _verify_signature(app)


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
                  package_checker, signer=None, *, resource_root=None,
                  helper_output=None, helper_recipe=None):
    """Stage an app, verify extracted ZIP, sign if requested, then publish locally.

    All packaging work lives in a unique private directory on the destination
    filesystem; a failed build or validation leaves the final names untouched.
    """
    # fcntl is intentionally imported here: the Windows packager imports this
    # module but must never execute macOS-specific paths.
    import fcntl

    if (resource_root is not None or helper_output is not None) and signer is not None:
        raise ValueError("Local resource/helper bundles cannot be publisher-signed")
    if (helper_output is None) != (helper_recipe is None):
        raise ValueError("Specify both a prebuilt audio helper output and its recipe")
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
            helper = (read_audio_helper(helper_output, helper_recipe, expected, system_version)
                      if helper_output is not None else None)
            binary, files = build_app(app, source, plist, resource_root, helper)
            if helper is not None:
                nested = app / "Contents/Helpers/ffmpeg"
                if inspect_macho(nested, "arm64", system_version) != helper.expected:
                    raise ValueError("Staged audio helper Mach-O metadata differs from source")
                for origin, name, digest in helper.notices:
                    destination = stage_output / "licenses/ffmpeg" / name
                    destination.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copyfile(origin, destination)
                    destination.chmod(0o644)
                    if file_digest(destination) != digest:
                        raise ValueError("Copied helper notice differs from source: " + name)
                    files.append(destination)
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
            verify_extracted_app(archive, app, binary, plist, expected, system_version,
                                 files, staging, helper)
            if signer is not None:
                signer(archive)
            result = _publish(staging, output, signer is not None)
    return result
