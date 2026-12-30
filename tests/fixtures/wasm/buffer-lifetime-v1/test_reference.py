"""Static independent pinned input/expected identity controls, not runtime."""
from pathlib import Path
import runpy
import unittest
import copy
HERE=Path(__file__).resolve().parent

class References(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.api=runpy.run_path(str(HERE/'fixture_recipe.py'))
    def test_exact_reference_manifest_and_independent_generation(self):
        data=self.api['load_reference']()
        inputs=self.api['generate'](data)
        self.assertEqual(set(inputs),{'small-before.json','small-after.json','small-second.json','small-first.bin','small-second.bin','small-first.scp1','small-second.scp1','other-first.bin','other-first.scp1','multi.json'})
        self.assertEqual(len(inputs['multi.json']),2620308)
    def test_tampered_expected_hash_refuses(self):
        data=copy.deepcopy(self.api['load_reference']())
        data['deskExpected'][1]['sps1Sha256']='0'*64
        with self.assertRaises(ValueError):self.api['generate'](data)
    def test_tampered_accepted_source_pin_refuses(self):
        data=copy.deepcopy(self.api['load_reference']())
        data['acceptedSourcePins'][0]['sha256']='0'*64
        with self.assertRaises(ValueError):self.api['generate'](data)
    def test_tampered_genuine_large_chunk_refuses(self):
        data=copy.deepcopy(self.api['load_reference']())
        data['largeC']['stamp3revision0']['chunks'][0]['sha256']='0'*64
        with self.assertRaises(ValueError):self.api['generate'](data)

if __name__=='__main__':unittest.main()
