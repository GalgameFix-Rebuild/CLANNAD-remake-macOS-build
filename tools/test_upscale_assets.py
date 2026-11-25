"""CPU tests for inventory deduplication, resume validation and distributable packs."""
import hashlib
import json
from pathlib import Path
import shutil
import tempfile
import unittest
from unittest.mock import patch
import zipfile

from PIL import Image
import upscale_assets as app
from upscale_common import DEFAULT_SETTINGS, MODEL_SHA256, bind_record, digest, pack_report, ready, write_json


class PipelineTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.base = Path(self.temporary.name)
        self.override = patch.object(app, 'BASE', self.base)
        self.override.start()
        (self.base / 'assets/art/chapter-one').mkdir(parents=True)
        (self.base / 'assets/art/title-v1').mkdir(parents=True)
        (self.base / 'assets/art/style-trials').mkdir(parents=True)
        (self.base / 'src').mkdir()
        Image.new('RGB', (3, 2), '#123456').save(self.base / 'assets/art/chapter-one/BG010.png')
        (self.base / 'assets/art/chapter-one/BG110.png').symlink_to('BG010.png')
        Image.new('RGB', (3, 2), 'red').save(self.base / 'assets/art/title-v1/grove.png')
        Image.new('RGB', (3, 2), 'white').save(self.base / 'assets/art/title-v1/lights.png')
        Image.new('RGB', (3, 2), 'black').save(self.base / 'assets/art/style-trials/unused.png')
        (self.base / 'build.rs').write_text('let mut arts=Vec::new(); for folder in ["assets/art/chapter-one"] { }')
        (self.base / 'src/render.rs').write_text('include_bytes!("../assets/art/title-v1/grove.png"); include_bytes!("../assets/art/title-v1/lights.png");')
        self.tasks = self.base / 'tasks.json'
        self.rows = app.inventory(self.tasks)
        self.pack = self.base / 'pack'

    def tearDown(self):
        self.override.stop()
        self.temporary.cleanup()

    def make_record(self, row, root):
        path = root / row['path']
        path.parent.mkdir(parents=True, exist_ok=True)
        with Image.open(self.base / row['source']) as image:
            image.resize(tuple(n * 4 for n in row['size'])).save(path, lossless=True, exact=True)
        record = dict(path=row['path'], input_sha256=row['sha256'], sha256=digest(path), bytes=path.stat().st_size,
            size=[n * 4 for n in row['size']], input_size=row['size'], source=row['source'], lossless_verified=True, alpha=False)
        return bind_record(record, row, DEFAULT_SETTINGS)

    def test_inventory_deduplicates_alias_and_excludes_history_and_original_atlas(self):
        self.assertEqual(len(self.rows), 2)
        row = next(row for row in self.rows if 'BG010' in row['resources'])
        self.assertEqual(row['resources'], ['BG010', 'BG110'])
        self.assertEqual(len(row['source_paths']), 2)
        self.assertTrue(any(row['resource'].startswith('file:') for row in self.rows))

    def test_conflicting_resource_ids_are_rejected(self):
        folder = self.base / 'assets/art/second'
        folder.mkdir()
        Image.new('RGB', (3, 2), 'yellow').save(folder / 'BG010.png')
        (self.base / 'build.rs').write_text('let mut arts=Vec::new(); for folder in ["assets/art/chapter-one","assets/art/second"] { }')
        with self.assertRaisesRegex(ValueError, 'same resource'):
            app.inventory(self.tasks)

    def test_seed_moves_once_preserves_original_reference_and_detects_corruption(self):
        old = self.base / 'experiment'
        records = {row['resource']: self.make_record(row, old) for row in self.rows}
        write_json(old / 'manifest.json', pack_report(self.rows, records))
        app.seed(self.pack / 'manifest.json', self.rows, old / 'manifest.json', self.pack)
        self.assertEqual(app.verify(self.rows, self.pack), [])
        self.assertTrue(all((old / row['path']).is_symlink() for row in self.rows))
        row = self.rows[0]
        (self.pack / row['path']).write_bytes(b'corrupt')
        self.assertFalse(ready(records[row['resource']], row, self.pack))
        self.assertEqual(len(app.verify(self.rows, self.pack)), 1)

    def test_changed_source_and_wrong_model_are_not_seeded(self):
        old = self.base / 'experiment'
        records = {row['resource']: self.make_record(row, old) for row in self.rows}
        report = pack_report(self.rows, records)
        report['model_sha256'] = 'wrong'
        write_json(old / 'manifest.json', report)
        with self.assertRaisesRegex(ValueError, 'does not match'):
            app.seed(self.pack / 'manifest.json', self.rows, old / 'manifest.json', self.pack)
        report['model_sha256'] = MODEL_SHA256
        write_json(old / 'manifest.json', report)
        Image.new('RGB', (3, 2), 'green').save(self.base / self.rows[0]['source'])
        app.seed(self.pack / 'manifest.json', self.rows, old / 'manifest.json', self.pack)
        self.assertEqual(len(json.loads((self.pack / 'manifest.json').read_text())['results']), 1)

    def test_reseeding_an_existing_reference_preserves_both_destinations_without_byte_copies(self):
        old = self.base / 'experiment'
        records = {row['resource']: self.make_record(row, old) for row in self.rows}
        write_json(old / 'manifest.json', pack_report(self.rows, records))
        app.seed(self.pack / 'manifest.json', self.rows, old / 'manifest.json', self.pack)
        other = self.base / 'other-pack'
        app.seed(other / 'manifest.json', self.rows, old / 'manifest.json', other)
        self.assertEqual(app.verify(self.rows, self.pack), [])
        self.assertEqual(app.verify(self.rows, other), [])
        for row in self.rows:
            self.assertEqual((self.pack / row['path']).stat().st_ino, (other / row['path']).stat().st_ino)

    def test_package_contains_only_the_player_installation_tree(self):
        records = {row['resource']: self.make_record(row, self.pack) for row in self.rows}
        write_json(self.pack / 'manifest.json', pack_report(self.rows, records))
        (self.pack / 'private-key.txt').write_text('must not be packaged')
        archive = self.base / 'release.zip'
        app.package(self.rows, self.pack, archive)
        player_assets = self.base / 'installed-game' / 'assets'
        with zipfile.ZipFile(archive) as package:
            self.assertCountEqual(package.namelist(), [
                'art-upscaled/4x/manifest.json',
                *(f"art-upscaled/4x/{row['path']}" for row in self.rows),
            ])
            package.extractall(player_assets)
        self.assertEqual(app.verify(self.rows, player_assets / 'art-upscaled/4x'), [])

    def test_interrupted_fetch_preserves_success_and_retries_only_missing(self):
        cloud = self.base / 'cloud'
        records = {row['resource']: self.make_record(row, cloud) for row in self.rows}
        report = pack_report(self.rows, records)
        calls = []
        class FakeRemote:
            failed = True
            def report(self, _):
                return report
            def get(self, source, destination):
                calls.append(source)
                if self.failed and source.endswith(self_row['path']):
                    raise OSError('simulated interrupted download')
                shutil.copyfile(source, destination)
        self_row = self.rows[0]
        remote = FakeRemote()
        with self.assertRaises(SystemExit):
            app.fetch(remote, self.rows, str(cloud), self.pack, 2)
        self.assertEqual(len(json.loads((self.pack / 'manifest.json').read_text())['results']), 1)
        remote.failed = False
        calls.clear()
        app.fetch(remote, self.rows, str(cloud), self.pack, 2)
        self.assertEqual(len(calls), 1)
        self.assertEqual(app.verify(self.rows, self.pack), [])


if __name__ == '__main__':
    unittest.main()
