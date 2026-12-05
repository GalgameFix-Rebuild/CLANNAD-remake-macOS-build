"""Synthetic local fixtures only; no game assets or actual application package."""
import os
from pathlib import Path
import platform
import plistlib
import shutil
import stat
import subprocess
import tempfile
import unittest
from unittest.mock import patch
import zipfile

from macos_bundle import build_app, write_zip

PLIST = {"CFBundleName": "Fixture", "CFBundleExecutable": "fixture",
         "CFBundleIdentifier": "org.example.fixture", "CFBundlePackageType": "APPL",
         "CFBundleShortVersionString": "1.0.0", "CFBundleVersion": "1"}


def fake_codesign(args, *, check):
    assert check
    app = Path(args[-1])
    if "--sign" in args:
        seal = app / "Contents/_CodeSignature/CodeResources"
        seal.parent.mkdir()
        seal.write_text("synthetic signature metadata; not a macOS code signature")
    elif "--verify" in args:
        assert (app / "Contents/Info.plist").is_file()
        assert (app / "Contents/MacOS/fixture").stat().st_mode & stat.S_IXUSR
        assert (app / "Contents/_CodeSignature/CodeResources").is_file()


class BundleTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.source = self.root / "fixture"
        self.source.write_bytes(b"synthetic placeholder bytes, not a Mach-O binary")
        self.output = self.root / "package"
        self.app = self.output / "Fixture.app"
        self.archive = self.root / "package.zip"

    def fixture(self):
        with patch("macos_bundle.subprocess.run", side_effect=fake_codesign) as sign:
            binary, files = build_app(self.app, self.source, PLIST)
        self.assertEqual(sign.call_count, 2)
        self.assertEqual(sign.call_args_list[0].args[0][1:4], ["--force", "--sign", "-"])
        self.assertEqual(sign.call_args_list[1].args[0][1], "--verify")
        self.assertEqual(plistlib.loads(files[0].read_bytes()), PLIST)
        self.assertEqual(stat.S_IMODE(binary.stat().st_mode), 0o755)
        notice = self.output / "licenses" / "TEST.txt"
        notice.parent.mkdir()
        notice.write_text("Synthetic notice\n")
        return binary, files + [notice]

    def test_structure_mode_and_signature_entry(self):
        binary, files = self.fixture()
        write_zip(self.archive, self.output, files, binary)
        with zipfile.ZipFile(self.archive) as zf:
            self.assertIsNone(zf.testzip())
            self.assertEqual(set(zf.namelist()), {p.relative_to(self.root).as_posix() for p in files})
            info = zf.getinfo(binary.relative_to(self.root).as_posix())
            self.assertEqual(info.create_system, 3)
            self.assertEqual(stat.S_IMODE(info.external_attr >> 16), 0o755)
            self.assertIn("package/Fixture.app/Contents/_CodeSignature/CodeResources", zf.namelist())

    @unittest.skipUnless(shutil.which("unzip"), "unzip unavailable")
    def test_extracted_permissions(self):
        binary, files = self.fixture()
        write_zip(self.archive, self.output, files, binary)
        dest = self.root / "extracted"
        subprocess.run(["unzip", "-q", str(self.archive), "-d", str(dest)], check=True)
        executable = dest / binary.relative_to(self.root)
        self.assertTrue(os.access(executable, os.X_OK))
        self.assertEqual(executable.read_bytes(), self.source.read_bytes())

    def test_no_stale_app(self):
        self.fixture()
        with self.assertRaises(FileExistsError):
            build_app(self.app, self.source, PLIST)

    def test_signing_failure(self):
        with patch("macos_bundle.subprocess.run", side_effect=subprocess.CalledProcessError(1, "codesign")):
            with self.assertRaises(subprocess.CalledProcessError):
                build_app(self.app, self.source, PLIST)
        self.assertFalse(self.archive.exists())

    def test_verify_result_must_include_resource_seal(self):
        with patch("macos_bundle.subprocess.run"):
            with self.assertRaisesRegex(ValueError, "resource seal"):
                build_app(self.app, self.source, PLIST)

    def test_bad_plist(self):
        with self.assertRaisesRegex(ValueError, "Info.plist"):
            build_app(self.app, self.source, dict(PLIST, CFBundleExecutable="wrong"))

    def test_duplicate_archive_paths_and_symlinks(self):
        binary, files = self.fixture()
        with self.assertRaisesRegex(ValueError, "Duplicate"):
            write_zip(self.archive, self.output, files + [binary], binary)
        with self.assertRaisesRegex(ValueError, "outside"):
            write_zip(self.archive, self.output, files + [self.source], binary)
        link = self.output / "alias"
        link.symlink_to(self.source)
        with self.assertRaisesRegex(ValueError, "symlink"):
            write_zip(self.archive, self.output, files + [link], binary)
        self.assertFalse(self.archive.exists())

    def test_zip_mode_failure_preserves_previous_archive(self):
        binary, files = self.fixture()
        self.archive.write_bytes(b"previous archive")
        binary.chmod(0o644)
        with self.assertRaisesRegex(ValueError, "executable"):
            write_zip(self.archive, self.output, files, binary)
        self.assertEqual(self.archive.read_bytes(), b"previous archive")
        self.assertFalse(list(self.root.glob("package.zip.*.tmp")))

    @unittest.skipUnless(platform.system() == "Darwin" and platform.machine() == "arm64",
                         "requires native Apple Silicon macOS")
    def test_native_synthetic_signed_roundtrip(self):
        c = self.root / "fixture.c"
        c.write_text("int main(void) { return 0; }\n")
        subprocess.run(["xcrun", "clang", "-arch", "arm64", str(c), "-o", str(self.source)], check=True)
        binary, files = build_app(self.app, self.source, PLIST)
        write_zip(self.archive, self.output, files, binary)
        dest = self.root / "extracted"
        subprocess.run(["ditto", "-x", "-k", str(self.archive), str(dest)], check=True)
        app = dest / self.app.relative_to(self.root)
        executable = dest / binary.relative_to(self.root)
        self.assertTrue(os.access(executable, os.X_OK))
        subprocess.run(["plutil", "-lint", str(app / "Contents/Info.plist")], check=True)
        self.assertEqual(subprocess.check_output(["lipo", "-archs", str(executable)], text=True).strip(), "arm64")
        libraries = subprocess.check_output(["otool", "-L", str(executable)], text=True)
        for line in libraries.splitlines()[1:]:
            dependency = line.strip().split(" (", 1)[0]
            self.assertTrue(dependency.startswith(("/usr/lib/", "/System/Library/")), dependency)
        subprocess.run(["codesign", "--verify", "--strict", str(app)], check=True)
        subprocess.run([str(executable)], check=True)


if __name__ == "__main__":
    unittest.main()
