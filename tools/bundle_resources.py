"""Stage a trusted, explicitly authorized local data root by exact descriptors.

The inventory comes from the built executable, not a directory scan.  It
contains paths and lengths, not build-time content digests; hashes calculated
here check faithful copying/archiving, not the authenticity or rights of source
bytes. Like the runtime store, this assumes no hostile concurrent root writers.
"""
from dataclasses import dataclass
from hashlib import sha256
import json
import os
from pathlib import Path
import stat
import subprocess
import unicodedata

MAX_RESOURCE_BYTES = 64 * 1024 * 1024
CHUNK_BYTES = 1024 * 1024
ORIGINAL_FORMATS = {".nwa", ".ovk", ".g00", ".omv", ".wmv"}


@dataclass(frozen=True)
class Resource:
    relative: str
    length: int


@dataclass(frozen=True)
class ResourcePlan:
    root: Path
    entries: tuple[Resource, ...]


def _unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("Duplicate descriptor inventory key: " + key)
        result[key] = value
    return result


def parse_inventory(raw):
    """Reject malformed, ambiguous and non-portable resource paths."""
    inventory = json.loads(raw, object_pairs_hook=_unique_object)
    if (not isinstance(inventory, dict) or set(inventory) != {"schema", "resources"}
            or type(inventory["schema"]) != int or inventory["schema"] != 1
            or not isinstance(inventory["resources"], list)):
        raise ValueError("Invalid external resource inventory schema")
    entries = []
    spellings = {}
    files = set()
    directories = set()
    for entry in inventory["resources"]:
        if not isinstance(entry, dict) or set(entry) != {"relative", "length"}:
            raise ValueError("Invalid resource descriptor")
        relative, length = entry["relative"], entry["length"]
        if not isinstance(relative, str):
            raise ValueError("Invalid relative resource path")
        parts = relative.split("/")
        if (any(part in ("", ".", "..") for part in parts)
                or any(c in "\\:" or unicodedata.category(c) in ("Cc", "Cs") for c in relative)):
            raise ValueError("Invalid relative resource path: " + repr(relative))
        # Do not allow a resource inventory to bypass the separate original
        # audio policy by nesting its files in Contents/Resources.
        if [part.casefold() for part in parts[:2]] == ["assets", "audio"]:
            raise ValueError("Original audio must remain outside the bundle")
        if Path(relative).suffix.casefold() in ORIGINAL_FORMATS:
            raise ValueError("Original game resource formats must remain outside the bundle")
        if type(length) != int or not 0 <= length <= MAX_RESOURCE_BYTES:
            raise ValueError("Invalid external resource length: " + relative)
        for end in range(1, len(parts) + 1):
            prefix = "/".join(parts[:end])
            key = unicodedata.normalize("NFD", prefix.casefold())
            if spellings.setdefault(key, prefix) != prefix:
                raise ValueError("Ambiguous macOS resource path: " + relative)
            if end == len(parts):
                if key in files or key in directories:
                    raise ValueError("Duplicate or conflicting resource path: " + relative)
                files.add(key)
            else:
                if key in files:
                    raise ValueError("Conflicting resource directory: " + relative)
                directories.add(key)
        entries.append(Resource(relative, length))
    if not entries:
        raise ValueError("Executable reported no external resources")
    return tuple(entries)


def read_resource_plan(binary, root):
    """Query the actual, already built native binary without opening the GUI."""
    raw = subprocess.check_output([str(Path(binary).resolve(strict=True)), "--resource-descriptors"],
                                  timeout=30)
    return ResourcePlan(Path(root), parse_inventory(raw))


def file_digest(path):
    digest = sha256()
    with Path(path).open("rb") as stream:
        for block in iter(lambda: stream.read(CHUNK_BYTES), b""):
            digest.update(block)
    return digest.hexdigest()


def _identity(metadata):
    return metadata.st_dev, metadata.st_ino


def _snapshot(metadata):
    return _identity(metadata), metadata.st_size, metadata.st_mtime_ns, metadata.st_ctime_ns


def _resolve_resource(root, entry):
    path = root
    for part in entry.relative.split("/")[:-1]:
        path = path / part
        if not stat.S_ISDIR(path.lstat().st_mode):
            raise ValueError("Resource ancestor is a symlink or not a directory: " + str(path))
    path = path / entry.relative.split("/")[-1]
    metadata = path.lstat()
    if not stat.S_ISREG(metadata.st_mode):
        raise ValueError("Resource is a symlink or not a regular file: " + str(path))
    if metadata.st_size != entry.length:
        raise ValueError(f"Resource length mismatch: {entry.relative}; expected {entry.length}, "
                         f"found {metadata.st_size}")
    return path, metadata


def stage_resources(plan, destination):
    """Copy only enumerated regular local files, returning their verified hashes."""
    # Revalidate the in-process plan as well as the CLI response. Resolve the
    # root once like the runtime store; never follow aliases below it.
    entries = parse_inventory(json.dumps({"schema": 1, "resources": [
        {"relative": entry.relative, "length": entry.length} for entry in plan.entries
    ]}))
    root = Path(plan.root).resolve(strict=True)
    root_meta = root.lstat()
    if not stat.S_ISDIR(root_meta.st_mode):
        raise ValueError("Resource root is not a directory")
    destination = Path(destination)
    destination.mkdir(parents=True, exist_ok=False)
    digests = {}
    for entry in entries:
        if not stat.S_ISDIR(root.lstat().st_mode) or _identity(root.lstat()) != _identity(root_meta):
            raise ValueError("Resource root changed during staging")
        source, before = _resolve_resource(root, entry)
        target = destination / entry.relative
        target.parent.mkdir(parents=True, exist_ok=True)
        digest = sha256()
        # O_NOFOLLOW prevents replacing a checked leaf with a symlink; nonblock
        # avoids a substituted FIFO hanging the packager. These are POSIX paths.
        fd = os.open(source, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
        with os.fdopen(fd, "rb") as stream:
            opened = os.fstat(stream.fileno())
            if not stat.S_ISREG(opened.st_mode) or _snapshot(opened) != _snapshot(before):
                raise ValueError("Resource changed before staging: " + entry.relative)
            remaining = entry.length
            with target.open("xb") as out:
                while remaining:
                    block = stream.read(min(CHUNK_BYTES, remaining))
                    if not block:
                        raise ValueError("Resource truncated during staging: " + entry.relative)
                    remaining -= len(block)
                    out.write(block)
                    digest.update(block)
                if stream.read(1):
                    raise ValueError("Resource grew during staging: " + entry.relative)
            _, after = _resolve_resource(root, entry)
            if (_snapshot(os.fstat(stream.fileno())) != _snapshot(before)
                    or _snapshot(after) != _snapshot(before)):
                raise ValueError("Resource changed during staging: " + entry.relative)
        if _identity(root.lstat()) != _identity(root_meta):
            raise ValueError("Resource root changed during staging")
        target.chmod(0o644)
        if target.stat().st_size != entry.length or file_digest(target) != digest.hexdigest():
            raise ValueError("Staged resource bytes differ from source: " + entry.relative)
        digests[target] = digest.hexdigest()
    return digests
