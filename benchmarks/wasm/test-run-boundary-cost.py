"""Static verification controls on synthetic receipts, separate from product."""
import importlib.util
from pathlib import Path
import unittest
HERE=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location("run_boundary_cost",HERE/"run-boundary-cost.py")
driver=importlib.util.module_from_spec(spec)
spec.loader.exec_module(driver)

class TimingAdmission(unittest.TestCase):
    def test_expected_nonoverlap_and_host_only(self):
        expected=driver.expected_calls("edit",1000,"browser")
        self.assertEqual(expected,[("dispatch",(2,2,4)),("read-patch-bytes",()),("read-patch",())])
        rows=[
            {"stage":"dispatch","startMs":1.0,"endMs":5.0,"probe":[1,0,3,2,1.0,1.0,2,1.1,1.3,4,1.5,4.0]},
            {"stage":"read-patch-bytes","startMs":5.1,"endMs":5.2,"probe":[1,0,0]},
            {"stage":"read-patch","startMs":5.3,"endMs":5.5,"probe":[1,0,0]},
        ]
        result=driver.validate_calls(rows,expected)
        self.assertAlmostEqual(result["ownerMs"],2.7)
        self.assertGreater(result["outerMs"],result["ownerMs"])
        self.assertEqual(result["resolutionLimitedIntervals"],1)

    def test_missing_bad_order_and_overlap_do_not_admit(self):
        expected=[("dispatch",(2,2,4))]
        for probe in ([1,0,2,2,1,2,4,2,4], [1,1,3,2,1,1,2,1,2,4,2,4],
                      [1,0,3,2,1,2,2,1.5,2,4,2,4],
                      [1,0,3,2,1,2,4,2,3,2,3,4],
                      [1,0,3,2,1,2,2,2,3,4,3,6],
                      [1,0,3,2,1,2,2,2,3,4,3,float("nan")]):
            with self.assertRaises(ValueError):
                driver.validate_calls([{"stage":"dispatch","startMs":1,"endMs":5,"probe":probe}],expected)
        with self.assertRaises(ValueError): driver.validate_calls([],expected)

    def test_schedule_and_nearest_rank(self):
        schedule=driver.load_schedule()
        self.assertEqual(len(schedule["pairs"]),360)
        self.assertEqual(len({a for p in schedule["pairs"] for a in p["attemptIds"]}),720)
        self.assertEqual(driver.nearest_rank(list(range(1,31)),.95),29)
        self.assertEqual(driver.nearest_rank(list(range(1,31)),.5),15)

if __name__=="__main__":unittest.main()
