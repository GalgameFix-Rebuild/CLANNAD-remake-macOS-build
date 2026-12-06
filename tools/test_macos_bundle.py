"""Synthetic local fixtures only; no game assets or actual application package."""
from io import BytesIO
import json
import os
from pathlib import Path
import platform
import plistlib
import shutil
import stat
import subprocess
import tarfile
import tempfile
import unittest
from unittest.mock import patch
import zipfile

from bundle_resources import ResourcePlan, file_digest, parse_inventory, read_resource_plan
from macos_bundle import (FFMPEG_ARCHIVE, MachO, build_app, inspect_macho, native_macos_arch,
                          package_macos, write_zip)

PLIST = {"CFBundleName": "Fixture", "CFBundleExecutable": "fixture",
         "CFBundleIdentifier": "org.example.fixture", "CFBundlePackageType": "APPL",
         "CFBundleShortVersionString": "1.0.0", "CFBundleVersion": "1"}


def fake_codesign(args, *, check):
    assert check
    app = Path(args[-1])
    if app.name == "ffmpeg":
        assert app.is_file() and app.stat().st_mode & stat.S_IXUSR
        return
    if "--sign" in args:
        seal = app / "Contents/_CodeSignature/CodeResources"
        seal.parent.mkdir()
        seal.write_text("synthetic signature metadata; not a macOS code signature")
    elif "--verify" in args:
        assert (app / "Contents/Info.plist").is_file()
        assert (app / "Contents/MacOS/fixture").stat().st_mode & stat.S_IXUSR
        assert (app / "Contents/_CodeSignature/CodeResources").is_file()



def inventory(*entries):
    return json.dumps({"schema": 1, "resources": [
        {"relative": relative, "length": length} for relative, length in entries
    ]})


class InventoryTests(unittest.TestCase):
    def test_query_actual_executable_in_headless_mode(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            binary = root / "fixture"
            # Synthetic executable is represented by a mocked subprocess.
            binary.touch()
            raw = inventory(("data/fixture.bin", 3)).encode()
            with patch("bundle_resources.subprocess.check_output", return_value=raw) as query:
                plan = read_resource_plan(binary, root / "authorized")
            query.assert_called_once_with([str(binary.resolve()), "--resource-descriptors"], timeout=30)
            self.assertEqual(plan.root, root / "authorized")
            self.assertEqual([(entry.relative, entry.length) for entry in plan.entries],
                             [("data/fixture.bin", 3)])

    def test_reject_malformed_inventory(self):
        for raw in [
            "{}", '{"schema":true,"resources":[]}', '{"schema":1,"schema":1,"resources":[]}',
            '{"schema":2,"resources":[]}', '{"schema":1,"resources":null}',
            inventory(), inventory(("data/a", True)), inventory(("data/a", -1)),
            inventory(("data/a", 64 * 1024 * 1024 + 1)),
            inventory(("data/a", 3), ("data/a", 3)),
            inventory(("data/a", 3), ("DATA/b", 3)),
            inventory(("data/a", 3), ("data/A", 3)),
            inventory(("data/é", 3), ("data/e\u0301", 3)),
            inventory(("data/a", 3), ("data/a/b", 3)),
            inventory(("data/a/b", 3), ("data/a", 3)),
            inventory(("assets/AUDIO/original.ogg", 3)),
            inventory(("assets/other/example.NWA", 3)),
            inventory(("data/example.ovk", 3)),
            inventory(("data/example.G00", 3)),
            inventory(("data/example.omv", 3)),
            inventory(("data/example.WMV", 3)),
        ]:
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                parse_inventory(raw)
        for path in ("", ".", "/outside", "a/../outside", "a//b", "a/./b", "a/",
                     "a\\b", "C:drive", "a/line\nfeed", "a/\u0000"):
            with self.subTest(path=path), self.assertRaises(ValueError):
                parse_inventory(inventory((path, 3)))


def prepare_synthetic_helper(root, binary, minimum="11.0"):
    """Synthetic source archive and notices; no actual FFmpeg or media."""
    archive = root / FFMPEG_ARCHIVE
    license_ = b"synthetic fixture license, not actual FFmpeg licensing"
    with tarfile.open(archive, "w:xz") as tar:
        member = tarfile.TarInfo(FFMPEG_ARCHIVE.removesuffix(".tar.xz") + "/COPYING.LGPLv2.1")
        member.size = len(license_)
        tar.addfile(member, BytesIO(license_))
    digest = file_digest(archive)
    (root / "COPYING.LGPLv2.1").write_bytes(license_)
    (root / "source.name").write_text(FFMPEG_ARCHIVE + "\n")
    (root / "BUILD-INFO.txt").write_text(
        f"source_archive={FFMPEG_ARCHIVE}\nsource_sha256={digest}\n"
        f"helper_sha256={file_digest(binary)}\ndeployment_target={minimum}\n"
        "runtime_probe=passed\n"
    )
    recipe = root.parent / "synthetic-build.sh"
    recipe.write_text("#!/bin/sh\n# synthetic fixture\n")
    return recipe, digest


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
        c.write_text(
            '#include <stdio.h>\n#include <string.h>\n'
            'int main(int argc, char **argv) { '
            'if (argc == 2 && strcmp(argv[1], "--resource-descriptors") == 0) '
            f'puts({json.dumps(inventory(("fixture.bin", 9)))}); '
            'return 0; }\n'
        )
        subprocess.run(["xcrun", "clang", "-arch", "arm64", str(c), "-o", str(self.source)], check=True)
        system_version = platform.mac_ver()[0]
        expected = inspect_macho(self.source, native_macos_arch(), system_version)
        notice = self.root / "notice"
        notice.write_text("Synthetic notice")
        resource_root = self.root / "authorized"
        resource_root.mkdir()
        (resource_root / "fixture.bin").write_bytes(b"synthetic")
        helper = self.root / "helper"
        helper.mkdir()
        subprocess.run(["xcrun", "clang", "-arch", "arm64", str(c), "-o", str(helper / "ffmpeg")],
                       check=True)
        recipe, digest = prepare_synthetic_helper(helper, helper / "ffmpeg", expected.minimum)
        with patch("macos_bundle.FFMPEG_SOURCE_SHA256", digest):
            result = package_macos(self.output, self.source, "Fixture.app", PLIST,
                                   [(notice, "licenses/TEST.txt")], expected, system_version,
                                   lambda output: None, resource_root=resource_root,
                                   helper_output=helper, helper_recipe=recipe)
        self.assertEqual(result, self.archive)
        dest = self.root / "extracted"
        subprocess.run(["ditto", "-x", "-k", str(self.archive), str(dest)], check=True)
        app = dest / self.app.relative_to(self.root)
        executable = app / "Contents/MacOS/fixture"
        self.assertTrue(os.access(executable, os.X_OK))
        subprocess.run(["plutil", "-lint", str(app / "Contents/Info.plist")], check=True)
        self.assertEqual(inspect_macho(executable, "arm64", system_version), expected)
        subprocess.run(["codesign", "--verify", "--strict", str(app)], check=True)
        subprocess.run([str(executable)], check=True)
        self.assertEqual((app / "Contents/Resources/fixture.bin").read_bytes(), b"synthetic")
        nested = app / "Contents/Helpers/ffmpeg"
        self.assertTrue(os.access(nested, os.X_OK))
        self.assertEqual(inspect_macho(nested, "arm64", system_version), expected)
        subprocess.run(["codesign", "--verify", "--strict", str(nested)], check=True)
        subprocess.run([str(nested)], check=True)
        self.assertEqual(file_digest(dest / self.output.name / "licenses/ffmpeg" / FFMPEG_ARCHIVE),
                         digest)


SYSTEM_DEP = "/usr/lib/libSystem.B.dylib"
EXPECTED = MachO("arm64", "11.0", (SYSTEM_DEP,))


def macho_tool(*args, arch="arm64", minimum="11.0", target="MACOS", dep=SYSTEM_DEP,
               filetype="EXECUTE", legacy=False, missing_minimum=False):
    if args[:2] == ("lipo", "-archs"):
        return arch + "\n"
    if args[:2] == ("otool", "-hv"):
        return f"fixture:\nMach header\nMH_MAGIC_64 ARM64 ALL {filetype} PIE\n"
    if args[:2] == ("otool", "-L"):
        return f"fixture:\n\t{dep} (compatibility version 1.0.0, current version 1.0.0)\n"
    if args[:2] == ("otool", "-l"):
        if missing_minimum:
            return "fixture:\nLoad command 0\n cmd LC_SEGMENT_64\n"
        if legacy:
            return f"fixture:\nLoad command 0\n cmd LC_VERSION_MIN_MACOSX\n version {minimum}\n"
        return f"fixture:\nLoad command 0\n cmd LC_BUILD_VERSION\n platform {target}\n minos {minimum}\n sdk 26.0\n"
    raise AssertionError(args)


class MachOTests(unittest.TestCase):
    def validate(self, **options):
        expected_arch = options.pop("expected_arch", "arm64")
        host = options.pop("host", "26.0")
        with patch("macos_bundle._tool", side_effect=lambda *args: macho_tool(*args, **options)):
            return inspect_macho(Path("fixture"), expected_arch, host)

    def test_arm64_and_legacy_intel(self):
        self.assertEqual(self.validate(), EXPECTED)
        self.assertEqual(self.validate(arch="x86_64", expected_arch="x86_64",
                                       minimum="10.15", legacy=True),
                         MachO("x86_64", "10.15", (SYSTEM_DEP,)))
        self.assertEqual(self.validate(target="1"), EXPECTED)

    def test_native_host_and_rosetta(self):
        with patch("macos_bundle.platform.machine", return_value="arm64"):
            self.assertEqual(native_macos_arch(), "arm64")
        with patch("macos_bundle.platform.machine", return_value="x86_64"):
            for value in ("", "0\n"):
                with patch("macos_bundle._tool", return_value=value):
                    self.assertEqual(native_macos_arch(), "x86_64")
            with patch("macos_bundle._tool", return_value="1\n"):
                with self.assertRaisesRegex(ValueError, "Rosetta"):
                    native_macos_arch()
            with patch("macos_bundle._tool", return_value="unexpected"):
                with self.assertRaisesRegex(ValueError, "Cannot verify"):
                    native_macos_arch()

    def test_wrong_slice_and_file_type(self):
        for arch in ("x86_64", "arm64 x86_64", ""):
            with self.subTest(arch=arch):
                with self.assertRaisesRegex(ValueError, "Expected native arm64"):
                    self.validate(arch=arch)
        with self.assertRaisesRegex(ValueError, "not an executable"):
            self.validate(filetype="DYLIB")

    def test_non_system_dependencies(self):
        for dep in ("/opt/homebrew/lib/libfoo.dylib", "/usr/local/lib/libfoo.dylib",
                    "@rpath/libfoo.dylib", "/usr/lib/../local/libfoo.dylib",
                    "/System/LibraryOther/foo"):
            with self.subTest(dep=dep):
                with self.assertRaisesRegex(ValueError, "Non-system linked dependency"):
                    self.validate(dep=dep)
        self.assertEqual(self.validate(dep="/System/Library/Frameworks/CoreFoundation.framework/Versions/A/CoreFoundation").arch,
                         "arm64")

    def test_deployment_metadata(self):
        for target in ("IOS", "MACCATALYST", "6"):
            with self.subTest(target=target):
                with self.assertRaisesRegex(ValueError, "not built for macOS"):
                    self.validate(target=target)
        with self.assertRaisesRegex(ValueError, "newer than host"):
            self.validate(minimum="27.0")
        with self.assertRaisesRegex(ValueError, "must be 11.0"):
            self.validate(minimum="10.15")
        with self.assertRaisesRegex(ValueError, "minimum-version"):
            self.validate(missing_minimum=True)
        with self.assertRaisesRegex(ValueError, "Invalid macOS version"):
            self.validate(minimum="invalid")


@unittest.skipUnless(shutil.which("unzip"), "unzip unavailable")
class TransactionTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.dist = self.root / "dist"
        self.dist.mkdir()
        self.output = self.dist / "package"
        self.archive = self.dist / "package.zip"
        self.source = self.root / "fixture"
        self.source.write_bytes(b"Synthetic not a Mach-O")
        self.notice = self.root / "notice"
        self.notice.write_text("Synthetic notice")
        self.notices = [(self.notice, "licenses/TEST.txt")]
        self.real_run = subprocess.run
        self.calls = []

    def fake_run(self, args, *, check):
        self.calls.append(args)
        if args[0] == "codesign":
            fake_codesign(args, check=check)
        elif args[0] == "ditto":
            self.real_run(["unzip", "-q", args[3], "-d", args[4]], check=True)
        else:
            raise AssertionError(args)

    def package(self, checker=lambda output: None, signer=None, tool=macho_tool, run=None,
                resource_plan=None, helper_fixture=None):
        with patch("macos_bundle.subprocess.run", side_effect=run or self.fake_run), \
             patch("macos_bundle._tool", side_effect=tool) as mocked, \
             patch("macos_bundle.read_resource_plan", return_value=resource_plan) as queried, \
             patch("macos_bundle.FFMPEG_SOURCE_SHA256",
                   helper_fixture[2] if helper_fixture else "unused"):
            archive = package_macos(self.output, self.source, "Fixture.app", PLIST,
                                    self.notices, EXPECTED, "26.0", checker, signer,
                                    resource_root=resource_plan.root if resource_plan else None,
                                    helper_output=helper_fixture[0] if helper_fixture else None,
                                    helper_recipe=helper_fixture[1] if helper_fixture else None)
            if resource_plan is not None:
                self.assertTrue(".macos-package-" in str(queried.call_args.args[0]))
                self.assertEqual(queried.call_args.args[0].name, "fixture")
                self.assertEqual(queried.call_args.args[1], resource_plan.root)
            else:
                queried.assert_not_called()
            self.assertEqual(sum(call.args[:2] == ("lipo", "-archs") for call in mocked.call_args_list),
                             5 if helper_fixture else 2)
            self.assertTrue(any(".extract-" in str(call.args[-1]) for call in mocked.call_args_list))
            return archive

    def no_outputs(self):
        self.assertFalse(self.output.exists())
        self.assertFalse(self.archive.exists())
        self.assertFalse(list(self.dist.glob("*.sig")))
        self.assertFalse(list(self.dist.glob("*.sha256")))
        self.assertFalse(list(self.dist.glob(".macos-package-*")))

    def signer(self, archive):
        Path(str(archive) + ".sig").write_bytes(b"synthetic signature")
        Path(str(archive) + ".sha256").write_text("synthetic checksum")
        (archive.parent / "Murongxin-signing-certificate.pem").write_text("synthetic cert")

    def test_transaction_and_no_overwrite(self):
        self.assertEqual(self.package(), self.archive)
        archive_before = self.archive.read_bytes()
        plist = plistlib.loads((self.output / "Fixture.app/Contents/Info.plist").read_bytes())
        self.assertEqual(plist["LSMinimumSystemVersion"], "11.0")
        self.assertTrue(any(".extract-" in args[-1] for args in self.calls if args[0] == "codesign"))
        with self.assertRaises(FileExistsError):
            self.package()
        self.assertEqual(self.archive.read_bytes(), archive_before)
        self.assertFalse(list(self.dist.glob(".macos-package-*")))

    def test_failed_package_check_and_retry(self):
        def fail(output):
            self.assertEqual(stat.S_IMODE(output.parent.stat().st_mode), 0o700)
            raise ValueError("synthetic policy failure")
        with self.assertRaisesRegex(ValueError, "synthetic policy"):
            self.package(checker=fail)
        self.no_outputs()
        self.assertEqual(self.package(), self.archive)

    def test_staged_and_extracted_metadata_failures(self):
        for extracted in (False, True):
            def mismatch(*args):
                if args[:2] == ("lipo", "-archs") and ((".extract-" in str(args[-1])) == extracted):
                    return "x86_64"
                return macho_tool(*args)
            with self.assertRaisesRegex(ValueError, "Expected native arm64"):
                self.package(tool=mismatch)
            self.no_outputs()
        self.assertEqual(self.package(), self.archive)

    def test_extracted_signature_failure_and_retry(self):
        def fail_verify(args, *, check):
            if args[0] == "codesign" and "--verify" in args and ".extract-" in args[-1]:
                raise subprocess.CalledProcessError(1, args)
            self.fake_run(args, check=check)
        with self.assertRaises(subprocess.CalledProcessError):
            self.package(run=fail_verify)
        self.no_outputs()
        self.assertEqual(self.package(), self.archive)

    def test_signature_failure_and_retry(self):
        def fail(archive):
            self.signer(archive)
            raise ValueError("synthetic publisher signature failure")
        with self.assertRaisesRegex(ValueError, "publisher signature failure"):
            self.package(signer=fail)
        self.no_outputs()
        self.assertEqual(self.package(signer=self.signer), self.archive)
        self.assertTrue(Path(str(self.archive) + ".sig").is_file())
        self.assertTrue(Path(str(self.archive) + ".sha256").is_file())

    def resource_fixture(self):
        root = self.root / "authorized"
        root.mkdir()
        (root / "data").mkdir()
        (root / "data/fixture.bin").write_bytes(b"abc")
        (root / "data/second.bin").write_bytes(b"defg")
        (root / "data/unlisted.bin").write_bytes(b"never copy")
        (root / "alias.bin").symlink_to(root / "data/fixture.bin")
        entries = parse_inventory(inventory(("data/fixture.bin", 3), ("data/second.bin", 4)))
        return ResourcePlan(root, entries)

    def test_resource_bundle_exact_paths_before_signing(self):
        plan = self.resource_fixture()
        def assert_resources_then_sign(args, *, check):
            if args[0] == "codesign" and "--sign" in args:
                root = Path(args[-1]) / "Contents/Resources"
                self.assertEqual((root / "data/fixture.bin").read_bytes(), b"abc")
                self.assertEqual((root / "data/second.bin").read_bytes(), b"defg")
                self.assertEqual({p.relative_to(root).as_posix() for p in root.rglob("*") if p.is_file()},
                                 {"data/fixture.bin", "data/second.bin"})
                self.assertFalse((root / "alias.bin").exists())
            self.fake_run(args, check=check)
        self.assertEqual(self.package(resource_plan=plan, run=assert_resources_then_sign), self.archive)
        with zipfile.ZipFile(self.archive) as archive:
            names = set(archive.namelist())
            prefix = "package/Fixture.app/Contents/Resources/"
            self.assertEqual({n for n in names if n.startswith(prefix)},
                             {prefix + "data/fixture.bin", prefix + "data/second.bin"})
            self.assertEqual(archive.read(prefix + "data/fixture.bin"), b"abc")
            self.assertEqual(stat.S_IMODE(archive.getinfo(prefix + "data/fixture.bin").external_attr >> 16),
                             0o644)
        self.assertEqual((plan.root / "data/unlisted.bin").read_bytes(), b"never copy")

    def test_resource_bundle_forbids_publisher_signature(self):
        plan = self.resource_fixture()
        with self.assertRaisesRegex(ValueError, "publisher-signed"):
            self.package(resource_plan=plan, signer=self.signer)
        self.no_outputs()
        self.assertFalse(self.calls)

    def test_resource_missing_wrong_size_and_symlink_fail_before_sign(self):
        plan = self.resource_fixture()
        file = plan.root / "data/fixture.bin"
        file.unlink()
        with self.assertRaises(FileNotFoundError):
            self.package(resource_plan=plan)
        self.no_outputs()
        file.write_bytes(b"wrong length")
        with self.assertRaisesRegex(ValueError, "length mismatch"):
            self.package(resource_plan=plan)
        self.no_outputs()
        file.unlink()
        file.symlink_to(plan.root / "data/second.bin")
        with self.assertRaisesRegex(ValueError, "symlink"):
            self.package(resource_plan=plan)
        self.no_outputs()
        file.unlink()
        file.write_bytes(b"abc")
        (plan.root / "data").rename(plan.root / "actual")
        (plan.root / "data").symlink_to(plan.root / "actual", target_is_directory=True)
        with self.assertRaisesRegex(ValueError, "symlink"):
            self.package(resource_plan=plan)
        self.no_outputs()
        self.assertFalse(self.calls)

    def test_reject_corruption_during_signing_or_extraction(self):
        plan = self.resource_fixture()
        def corrupt_signing(args, *, check):
            self.fake_run(args, check=check)
            if args[0] == "codesign" and "--sign" in args:
                path = Path(args[-1]) / "Contents/Resources/data/fixture.bin"
                path.write_bytes(b"bad")
        with self.assertRaisesRegex(ValueError, "resource differs"):
            self.package(resource_plan=plan, run=corrupt_signing)
        self.no_outputs()
        def corrupt_extraction(args, *, check):
            self.fake_run(args, check=check)
            if args[0] == "ditto":
                path = Path(args[-1]) / "package/Fixture.app/Contents/Resources/data/fixture.bin"
                path.write_bytes(b"bad")
        with self.assertRaisesRegex(ValueError, "ZIP bytes or mode differ"):
            self.package(resource_plan=plan, run=corrupt_extraction)
        self.no_outputs()
        self.assertEqual(self.package(resource_plan=plan), self.archive)

    def helper_fixture(self):
        root = self.root / "helper"
        root.mkdir()
        binary = root / "ffmpeg"
        binary.write_bytes(b"synthetic helper, not FFmpeg")
        binary.chmod(0o755)
        recipe, digest = prepare_synthetic_helper(root, binary)
        return root, recipe, digest

    def test_helper_signing_order_notice_archive_and_extraction(self):
        fixture = self.helper_fixture()
        plan = self.resource_fixture()
        self.assertEqual(self.package(helper_fixture=fixture, resource_plan=plan), self.archive)
        signing = [Path(args[-1]).name for args in self.calls
                   if args[0] == "codesign" and "--sign" in args]
        self.assertEqual(signing, ["ffmpeg", "Fixture.app"])
        verification = [Path(args[-1]).name for args in self.calls
                        if args[0] == "codesign" and "--verify" in args]
        self.assertEqual(verification, ["ffmpeg", "Fixture.app", "ffmpeg", "Fixture.app"])
        with zipfile.ZipFile(self.archive) as archive:
            helper = "package/Fixture.app/Contents/Helpers/ffmpeg"
            self.assertEqual(archive.read(helper), (fixture[0] / "ffmpeg").read_bytes())
            self.assertEqual(stat.S_IMODE(archive.getinfo(helper).external_attr >> 16), 0o755)
            names = {n.removeprefix("package/licenses/ffmpeg/") for n in archive.namelist()
                     if n.startswith("package/licenses/ffmpeg/")}
            self.assertEqual(names, {FFMPEG_ARCHIVE, "COPYING.LGPLv2.1",
                                     "BUILD-INFO.txt", "build-audio-helper.sh", "source.name"})
            self.assertEqual(archive.read("package/licenses/ffmpeg/" + FFMPEG_ARCHIVE),
                             (fixture[0] / FFMPEG_ARCHIVE).read_bytes())

    def test_helper_rejects_wrong_source_and_build_info(self):
        fixture = self.helper_fixture()
        root, _, _ = fixture
        archive = root / FFMPEG_ARCHIVE
        original = archive.read_bytes()
        archive.write_bytes(b"invalid")
        with self.assertRaisesRegex(ValueError, "digest differs"):
            self.package(helper_fixture=fixture)
        self.no_outputs()
        archive.write_bytes(original)
        license_ = root / "COPYING.LGPLv2.1"
        original = license_.read_bytes()
        license_.write_bytes(b"invalid")
        with self.assertRaisesRegex(ValueError, "license differs"):
            self.package(helper_fixture=fixture)
        self.no_outputs()
        license_.write_bytes(original)
        info = root / "BUILD-INFO.txt"
        original = info.read_bytes()
        info.write_text("runtime_probe=failed")
        with self.assertRaisesRegex(ValueError, "inconsistent helper build-info"):
            self.package(helper_fixture=fixture)
        self.no_outputs()
        info.write_bytes(original)
        helper = root / "ffmpeg"
        helper.write_bytes(b"modified")
        with self.assertRaisesRegex(ValueError, "inconsistent helper build-info"):
            self.package(helper_fixture=fixture)
        self.no_outputs()
        self.assertFalse(self.calls)

    def test_helper_wrong_arch_dependencies_or_deployment(self):
        fixture = self.helper_fixture()
        for options, message in [
            ({"arch": "x86_64"}, "Expected native arm64"),
            ({"dep": "/opt/homebrew/lib/libavcodec.dylib"}, "Non-system linked dependency"),
            ({"minimum": "12.0"}, "newer macOS version"),
        ]:
            def tool(*args):
                return macho_tool(*args, **(options if Path(args[-1]).name == "ffmpeg" else {}))
            with self.subTest(options=options), self.assertRaisesRegex(ValueError, message):
                self.package(helper_fixture=fixture, tool=tool)
            self.no_outputs()
        self.assertFalse(self.calls)

    def test_helper_forbids_publisher_and_rejects_nested_signature_failure(self):
        fixture = self.helper_fixture()
        with self.assertRaisesRegex(ValueError, "publisher-signed"):
            self.package(helper_fixture=fixture, signer=self.signer)
        self.no_outputs()
        self.assertFalse(self.calls)
        def fail_nested(args, *, check):
            if (args[0] == "codesign" and "--verify" in args and ".extract-" in args[-1]
                    and Path(args[-1]).name == "ffmpeg"):
                raise subprocess.CalledProcessError(1, args)
            self.fake_run(args, check=check)
        with self.assertRaises(subprocess.CalledProcessError):
            self.package(helper_fixture=fixture, run=fail_nested)
        self.no_outputs()
        self.assertEqual(self.package(helper_fixture=fixture), self.archive)

    def test_publication_rollback_and_certificate_conflict(self):
        real_link = os.link
        def fail_zip(source, destination):
            if Path(destination) == self.archive:
                raise OSError("synthetic publication failure")
            return real_link(source, destination)
        with patch("macos_bundle.os.link", side_effect=fail_zip):
            with self.assertRaisesRegex(OSError, "publication failure"):
                self.package(signer=self.signer)
        self.no_outputs()
        cert = self.dist / "Murongxin-signing-certificate.pem"
        self.assertFalse(cert.exists())
        cert.write_text("existing different certificate")
        with self.assertRaisesRegex(FileExistsError, "certificate differs"):
            self.package(signer=self.signer)
        self.no_outputs()
        self.assertEqual(cert.read_text(), "existing different certificate")
        cert.write_text("synthetic cert")
        self.assertEqual(self.package(signer=self.signer), self.archive)
        self.assertEqual(cert.read_text(), "synthetic cert")


if __name__ == "__main__":
    unittest.main()
