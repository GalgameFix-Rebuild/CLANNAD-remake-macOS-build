"""The local review index must link artwork without creating image copies."""
import hashlib
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from PIL import Image
import prepare


class DirectImageReferences(unittest.TestCase):
    def test_original_current_and_history_keep_one_source_file(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            page = root / 'art-review'
            page.mkdir()
            sources = [root / 'reference/original/example.png',
                       root / 'assets/art/chapter/example.png',
                       root / 'assets/art/style-trials/history/example.png']
            for source in sources:
                source.parent.mkdir(parents=True, exist_ok=True)
                Image.new('RGBA', (3, 2), (40, 80, 120, 255)).save(source)
            before = {p: p.read_bytes() for p in sources}
            with patch.object(prepare, 'GAME', root), patch.object(prepare, 'HERE', page), \
                    patch.object(prepare, 'IMAGE_METADATA', {}), patch.object(prepare, 'SOURCE_DIGESTS', {}):
                for source in sources:
                    image = prepare.prepare_image(source, kind='scene')
                    self.assertEqual((page / image['src']).resolve(), source)
                    self.assertTrue(image['src'].startswith('../'))
            self.assertEqual(list(page.iterdir()), [])
            self.assertEqual({p: p.read_bytes() for p in sources}, before)

    def test_cached_layout_never_keeps_the_old_copy_url(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            page = root / 'art-review'
            source = root / 'assets/art/example.png'
            source.parent.mkdir(parents=True)
            source.write_bytes(b'unchanged source bytes')
            digest = hashlib.sha256(source.read_bytes()).hexdigest()
            cached = dict(src='images/latest/example.png', width=7, height=9,
                          bounds=[1, 2, 6, 8], sha256=digest)
            with patch.object(prepare, 'GAME', root), patch.object(prepare, 'HERE', page), \
                    patch.object(prepare, 'IMAGE_METADATA', {(digest, 'sprite'): cached}), \
                    patch.object(prepare, 'SOURCE_DIGESTS', {}), \
                    patch.object(prepare.Image, 'open', side_effect=AssertionError('unchanged image decoded again')):
                image = prepare.prepare_image(source, digest)
            self.assertEqual(image['src'], '../assets/art/example.png')
            self.assertEqual(image['bounds'], cached['bounds'])
            self.assertFalse(page.exists())


if __name__ == '__main__':
    unittest.main()
