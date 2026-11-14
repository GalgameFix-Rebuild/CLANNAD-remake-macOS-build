"""TCC data integrity and adversarial bounds checks; no original code execution."""
import copy
import importlib.util
import json
from pathlib import Path
import struct
import tempfile
import unittest

SPEC = importlib.util.spec_from_file_location('parse_tcc', Path(__file__).with_name('parse_tcc.py'))
tcc = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(tcc)


class ToneCurveTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.blob = tcc.DEFAULT_SOURCE.read_bytes()
        cls.model = tcc.parse_tcc(cls.blob)

    def test_complete_original_and_nonzero_reserved_words(self):
        self.assertEqual(tcc.digest(self.blob), 'a241c06a00e90bdceb2855737ade58b3e7647d6ad68796b3017212a008065772')
        self.assertEqual(len(self.blob), 12328)
        self.assertEqual([r['index'] for r in self.model['records']], [10,11,20,21,22,23,24,25,30,40])
        self.assertEqual(self.model['unclaimed_spans'], [])
        self.assertTrue(any(any(r['reserved_i32']) for r in self.model['records']))
        self.assertEqual(tcc.encode_tcc(json.loads(json.dumps(self.model))), self.blob)

    def test_every_truncated_prefix_is_rejected(self):
        for length in range(len(self.blob)):
            with self.assertRaises(ValueError, msg=f'accepted truncated length {length}'):
                tcc.parse_tcc(self.blob[:length])

    def test_header_count_capacity_and_offsets(self):
        for position, value in [(0,999),(0,-1),(4,-1),(4,1001),(4,9),
                                (8+10*4,-1),(8+10*4,4004),(8+10*4,4009),
                                (8+10*4,len(self.blob)),(8+10*4,2**31-1)]:
            mutated = bytearray(self.blob)
            struct.pack_into('<i',mutated,position,value)
            with self.assertRaises(ValueError):
                tcc.parse_tcc(mutated)

    def test_aliased_offsets_rejected(self):
        mutated = bytearray(self.blob)
        struct.pack_into('<i',mutated,8+11*4,self.model['records'][0]['offset'])
        with self.assertRaisesRegex(ValueError,'Overlapping|aliased'):
            tcc.parse_tcc(mutated)

    def test_payload_sizes_rejected(self):
        for value in [-1,0,767,769,2**31-1]:
            mutated = bytearray(self.blob)
            struct.pack_into('<i',mutated,self.model['records'][0]['offset']+4,value)
            with self.assertRaises(ValueError):
                tcc.parse_tcc(mutated)

    def test_unknown_record_and_trailing_bytes_preserved(self):
        mutated = bytearray(self.blob)
        struct.pack_into('<i',mutated,self.model['records'][0]['offset'],73)
        mutated += b'opaque\x00\xff'
        model = tcc.parse_tcc(mutated)
        self.assertEqual(model['records'][0]['kind'],'unknown_type_preserved')
        self.assertNotIn('channels',model['records'][0])
        self.assertEqual(tcc.encode_tcc(model), mutated)

    def test_offset_order_does_not_define_curve_number(self):
        mutated = bytearray(self.blob)
        first,second = [r['offset'] for r in self.model['records'][:2]]
        struct.pack_into('<i',mutated,8+10*4,second)
        struct.pack_into('<i',mutated,8+11*4,first)
        self.assertEqual(tcc.encode_tcc(tcc.parse_tcc(mutated)),mutated)

    def test_type_one_keeps_signed_saturation(self):
        offsets = [0]*1000
        offsets[7] = tcc.HEADER_SIZE
        blob = struct.pack('<1002i',1000,1,*offsets)
        blob += struct.pack('<16i',1,772,*range(14))+bytes(range(256))*3+struct.pack('<i',-45)
        model = tcc.parse_tcc(blob)
        self.assertEqual(model['records'][0]['saturation_raw'],-45)
        self.assertEqual(tcc.encode_tcc(model),blob)
        with self.assertRaises(ValueError):
            tcc.lookup_rgb8(model['records'][0],(1,2,3))

    def test_lookup_rgb_and_bounds(self):
        curve = self.model['records'][1]
        self.assertEqual(tcc.lookup_rgb8(curve,(255,255,255)),(244,250,250))
        self.assertEqual(tcc.lookup_rgb8(curve,(0,0,0)),(0,0,0))
        for rgb in [(-1,0,0),(0,256,0),(0,0,1.0),(False,0,0),(0,0),(0,0,0,0)]:
            with self.assertRaises(ValueError):
                tcc.lookup_rgb8(curve,rgb)

    def test_encoder_rejects_structural_corruption(self):
        for mutation in ['short_lut','bad_index','missing_record','overlap_gap','out_of_range_lut']:
            model = copy.deepcopy(self.model)
            if mutation == 'short_lut': model['records'][0]['channels']['r'].pop()
            elif mutation == 'bad_index': model['records'][0]['index'] = 1000
            elif mutation == 'missing_record': model['records'].pop()
            elif mutation == 'overlap_gap': model['unclaimed_spans']=[dict(offset=4008,bytes_hex='0000')]
            else: model['records'][0]['channels']['r'][0]=256
            with self.assertRaises(ValueError,msg=mutation):
                tcc.encode_tcc(model)

    def test_exact_engine_evidence_and_shader_bounds(self):
        evidence = tcc.inspect_engine(tcc.DEFAULT_ENGINE)
        fx = evidence['effect']
        self.assertTrue(fx['parsed_all_resource_bytes'])
        self.assertEqual((fx['parameter_count'],fx['technique_count']),(25,682))
        self.assertEqual([(s['operation'],s['value']) for s in fx['sampler_tonecurve_states']],
                         [(164,10),(165,3),(166,3),(167,3)])
        shaders = fx['selected_pixel_shaders']
        self.assertEqual(len(shaders),4)
        blob = tcc.DEFAULT_ENGINE.read_bytes()
        for shader in shaders:
            self.assertIn('my_sampler_tonecurve',[c['name'] for c in shader['constants']])
            self.assertEqual(sum(i['operation']=='texld' for i in shader['instructions']),
                             5 if shader['technique'].endswith('_mask') else 4)
            with self.assertRaises(ValueError):
                tcc.shader_evidence(blob,shader['offset'],shader['bytes']-4)
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary)/'changed.exe'
            changed = bytearray(blob);changed[0x100]^=1;path.write_bytes(changed)
            with self.assertRaisesRegex(ValueError,'Engine SHA differs'):
                tcc.inspect_engine(path)


if __name__=='__main__':
    unittest.main()
