"""Pure synthetic byte fixtures; no media resources or FFmpeg required."""
from pathlib import Path
import struct
import tempfile
import unittest

from import_tv_ending import pack_staged_frames


class BankTests(unittest.TestCase):
    def test_duplicate_and_bank_order_unchanged_and_frames_removed(self):
        with tempfile.TemporaryDirectory() as root:
            stage = Path(root)
            payloads = (b"abc", b"abc", b"def", b"g", b"g")
            frames = []
            for i, data in enumerate(payloads):
                frame = stage / f"fixture-{i}.jpg"
                frame.write_bytes(data)
                frames.append(frame)
            banks = pack_staged_frames(frames, stage, bank_limit=4)
            self.assertEqual([p.read_bytes() for p in banks], [b"abc", b"defg"])
            self.assertEqual((stage / "sizes.le32").read_bytes(), struct.pack("<IIIII", 3, 0, 3, 1, 0))
            self.assertFalse(any(p.exists() for p in frames))

    def test_rejects_outside_stage_before_consuming(self):
        with tempfile.TemporaryDirectory() as root:
            root = Path(root)
            stage = root / "stage"
            stage.mkdir()
            inside = stage / "fixture.jpg"
            outside = root / "outside.jpg"
            inside.write_bytes(b"a")
            outside.write_bytes(b"b")
            with self.assertRaises(ValueError):
                pack_staged_frames([inside, outside], stage)
            self.assertEqual(inside.read_bytes(), b"a")
            self.assertEqual(outside.read_bytes(), b"b")


if __name__ == "__main__":
    unittest.main()
