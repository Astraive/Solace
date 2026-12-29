#!/usr/bin/env python3
"""Original synthetic summary-admission calibration only; never engine timing."""
import copy
import importlib.util
import pathlib
import unittest

spec = importlib.util.spec_from_file_location("engine_cost", pathlib.Path(__file__).with_name("run-engine-cost.py"))
assert spec is not None and spec.loader is not None
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

class ReceiptAdmission(unittest.TestCase):
    def sample_pair(self):
        rows=[]
        for arm in module.ARMS:
            row={"size":"1000","scenario":"local-text","arm":arm,"cache_state":"cold","pair":"synthetic-control","verdict":"Pass"}
            row.update({field:"1" for field in module.MEASUREMENT_FIELDS})
            rows.append(row)
        return rows

    def test_complete_pair_and_missing_memory(self):
        pair=self.sample_pair()
        complete=module.summarize(pair,True)[0]
        self.assertEqual((complete["validPairs"],complete["status"]),(1,"Smoke"))
        for field in ("rss_before_kib","rss_after_kib","hwm_kib","handoff_logical_bytes"):
            altered=copy.deepcopy(pair)
            altered[0][field]="NA"  # child still claims semantic Pass
            original=copy.deepcopy(altered)
            result=module.summarize(altered,True)[0]
            self.assertEqual((result["scheduledPairs"],result["validPairs"],result["status"]),(1,0,"Incomplete"),field)
            self.assertEqual(altered,original,"retain original raw observations")
            self.assertEqual(result["arms"]["compact"][field]["count"],0)
            self.assertEqual(result["arms"]["full-copy"][field]["count"],0)

if __name__=="__main__":
    unittest.main()
