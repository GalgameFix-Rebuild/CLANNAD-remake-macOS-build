"""Focused release safety checks; no full game build or GitHub writes."""
import base64
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("release", Path(__file__).with_name("release.py"))
release = importlib.util.module_from_spec(spec)
spec.loader.exec_module(release)


class ReleaseTests(unittest.TestCase):
    def test_versions_must_match_before_building(self):
        def api(path):
            if path.startswith("commits/"):
                return {"sha": "a" * 40 if path.endswith("v2.0.1") else "b" * 40}
            version = "2.0.1" if path.endswith("a" * 40) else "2.0.0"
            text = f'[package]\nversion="{version}"\nauthors=["Murongxin"]\n'
            return {"content": base64.b64encode(text.encode()).decode()}
        with patch.object(release, "api", side_effect=api):
            with self.assertRaisesRegex(ValueError, "windows_platform"):
                release.make_sources("v2.0.1")

    def test_each_source_is_pinned_and_macos_is_opt_in(self):
        def api(path):
            if path.startswith("commits/"):
                return {"sha": "a" * 40}
            return {"content": base64.b64encode(
                b'[package]\nversion="2.0.0"\nauthors=["Murongxin"]\n').decode()}
        with patch.object(release, "api", side_effect=api):
            self.assertEqual(len(release.make_sources("v2.0.0")), 3)
            self.assertEqual(len(release.make_sources("v2.0.0", macos=True)), 4)
        with self.assertRaises(ValueError):
            release.tag_version("v2.0.0; echo unsafe")

    def test_published_release_is_never_modified(self):
        with patch.object(release, "api", return_value={"draft": False}):
            with self.assertRaisesRegex(ValueError, "already published"):
                release.require_draft("v2.0.0", [])

    def test_test_tags_keep_the_game_version_and_cannot_accept_arbitrary_suffixes(self):
        self.assertEqual(release.tag_version("build-test-v2.0.0-123"), "2.0.0")
        self.assertEqual(release.expected_original("build-test-v2.0.0-123", "android-arm64"),
                         "clannad-remake-v2.0.0-android-arm64.apk")
        for value in ["v2.0.0-123", "build-test-v2.0.0", "build-test-v2.0.0-abc"]:
            with self.subTest(value=value), self.assertRaises(ValueError):
                release.tag_version(value)

    def test_test_build_pins_current_main_without_resolving_the_formal_tag(self):
        paths = []
        def api(path):
            paths.append(path)
            if path.startswith("commits/"):
                return {"sha": "a" * 40}
            return {"content": base64.b64encode(
                b'[package]\nversion="2.0.0"\nauthors=["Murongxin"]\n').decode()}
        with patch.object(release, "api", side_effect=api):
            release.make_sources("v2.0.0", test_build=True)
        self.assertIn("commits/main", paths)
        self.assertNotIn("commits/v2.0.0", paths)

    def test_mismatched_draft_is_not_reused(self):
        with patch.object(release, "api", return_value={"draft": True, "body": "old sources"}):
            with self.assertRaisesRegex(ValueError, "different sources"):
                release.require_draft("v2.0.0", [])

    def test_draft_lookup_falls_back_to_release_listing(self):
        draft = {"id": 12, "tag_name": "build-test-v2.0.0-123", "draft": True,
                 "body": release.SOURCES_MARKER + "[] -->"}
        with patch.object(release, "api", side_effect=[None, [draft]]) as api:
            self.assertEqual(release.require_draft(draft["tag_name"], []), draft)
        self.assertIn("releases?per_page=100", api.call_args_list[1].args[0])

    def test_uncreated_release_returns_none(self):
        with patch.object(release, "api", side_effect=[None, []]):
            self.assertIsNone(release.require_draft("v2.0.1", []))

    def test_release_id_avoids_draft_discovery_and_rejects_the_wrong_tag(self):
        record = {"id": 12, "tag_name": "build-test-v2.0.0-123", "draft": True,
                  "body": release.SOURCES_MARKER + "[] -->"}
        with patch.dict(os.environ, {"RELEASE_ID": "12"}), patch.object(release, "api", return_value=record) as api:
            self.assertEqual(release.require_draft(record["tag_name"], []), record)
            api.assert_called_once_with("releases/12")
            with self.assertRaisesRegex(ValueError, "different version"):
                release.require_draft("v2.0.1", [])

    def test_missing_identity_cannot_generate_a_replacement(self):
        with patch.dict(os.environ, {"CLANNAD_RELEASE_P12_BASE64": "",
                                     "CLANNAD_RELEASE_PASSWORD": ""}):
            with self.assertRaisesRegex(ValueError, "existing Murongxin key"):
                release.prepare_signing()

    def test_wrong_certificate_is_rejected(self):
        with tempfile.TemporaryDirectory() as temp, patch.dict(os.environ, {
            "RUNNER_TEMP": temp, "CLANNAD_RELEASE_P12_BASE64": "dGVzdA==",
            "CLANNAD_RELEASE_PASSWORD": "test-password",
        }), patch.object(release, "run", return_value=subprocess.CompletedProcess([], 0, b"wrong")):
            with self.assertRaisesRegex(ValueError, "differs"):
                release.prepare_signing()
            self.assertEqual((release.signing_folder() / "publisher.p12").stat().st_mode & 0o777, 0o600)

    def test_only_volumes_and_checksums_are_uploadable(self):
        with tempfile.TemporaryDirectory() as temp, patch.dict(os.environ, {
            "RELEASE_TAG": "v2.0.0", "RELEASE_PLATFORM": "linux-x86_64",
            "RELEASE_SOURCES": '[{"platform":"linux-x86_64","sha":"' + "a" * 40 + '"}]',
        }), patch.object(release, "require_draft", return_value={"draft": True}), patch.object(release, "gh") as gh:
            root = Path(temp)
            (root / "publisher.p12").write_bytes(b"private")
            with self.assertRaisesRegex(ValueError, "Unexpected release output"):
                release.upload(root)
            gh.assert_not_called()

    def test_checksum_parser_rejects_duplicates_and_paths(self):
        value = "a" * 64
        self.assertEqual(release.parse_checksums(f"{value}  game.zip\n"), {"game.zip": value})
        for text in [f"{value}  ../game.zip", f"{value}  game.zip\n{value}  game.zip", ""]:
            with self.subTest(text=text), self.assertRaises(ValueError):
                release.parse_checksums(text)

    def test_missing_uploaded_volume_prevents_publication(self):
        tag, platform = "v2.0.0", "linux-x86_64"
        name = f"clannad-remake-{tag}-{platform}.7z.001"
        value = "a" * 64
        def gh(*args):
            if args[0] == "download":
                root = Path(args[-1])
                (root / f"SHA256SUMS-{platform}.txt").write_text(f"{value}  {name}\n")
                (root / f"ORIGINAL-SHA256SUMS-{platform}.txt").write_text(
                    f"{value}  {release.expected_original(tag, platform)}\n")
        env = {"RELEASE_TAG": tag, "PUBLISH_RELEASE": "true", "RELEASE_SOURCES": json.dumps([
            {"platform": platform, "sha": "a" * 40}])}
        with patch.dict(os.environ, env), patch.object(release, "require_draft", return_value={"id": 1}), \
                patch.object(release, "api", return_value=[]), patch.object(release, "gh", side_effect=gh) as calls:
            with self.assertRaisesRegex(ValueError, "Missing or oversized"):
                release.finish()
            self.assertFalse(any(c.args[0] == "edit" for c in calls.call_args_list))

    def test_finalization_retries_with_combined_hashes_and_keeps_draft(self):
        for tag, publish in [("v2.0.0", "false"), ("build-test-v2.0.0-123", "true")]:
            with self.subTest(tag=tag, publish=publish):
                platform = "linux-x86_64"
                name = f"clannad-remake-{tag}-{platform}.7z.001"
                value = "a" * 64
                def gh(*args):
                    if args[0] == "download":
                        root = Path(args[-1])
                        (root / "SHA256SUMS.txt").write_text(f"{value}  {name}\n")
                        (root / "ORIGINAL-SHA256SUMS.txt").write_text(
                            f"{value}  {release.expected_original(tag, platform)}\n")
                env = {"RELEASE_TAG": tag, "PUBLISH_RELEASE": publish, "RELEASE_SOURCES": json.dumps([
                    {"platform": platform, "sha": "a" * 40}])}
                assets = [{"name": name, "size": 1, "digest": "sha256:" + value}]
                with patch.dict(os.environ, env), patch.object(release, "require_draft", return_value={"id": 1}), \
                        patch.object(release, "api", return_value=assets), patch.object(release, "gh", side_effect=gh) as calls:
                    release.finish()
                    self.assertFalse(any(c.args[0] in ("edit", "delete-asset") for c in calls.call_args_list))

    @unittest.skipUnless(shutil.which("7z") or shutil.which("7zz"), "7-Zip is unavailable")
    def test_volumes_reconstruct_the_original_and_both_hash_lists(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            original = root / "game.zip"
            original.write_bytes(os.urandom(2 * 1024**2 + 100))
            output = root / "parts"
            release.split_archive(original, output, "v2.0.0", "linux-x86_64", volume_mib=1)
            part_hashes = release.parse_checksums((output / "SHA256SUMS-linux-x86_64.txt").read_text())
            original_hashes = release.parse_checksums((output / "ORIGINAL-SHA256SUMS-linux-x86_64.txt").read_text())
            self.assertEqual(len(part_hashes), 3)
            self.assertEqual(original_hashes[original.name], release.digest(original))
            for name, value in part_hashes.items():
                self.assertEqual(release.digest(output / name), value)
            sevenzip = shutil.which("7z") or shutil.which("7zz")
            extracted = root / "extracted"
            subprocess.run([sevenzip, "x", str(output / sorted(part_hashes)[0]), "-o" + str(extracted)],
                           check=True, stdout=subprocess.DEVNULL)
            self.assertEqual(release.digest(extracted / original.name), release.digest(original))


if __name__ == "__main__":
    unittest.main()
