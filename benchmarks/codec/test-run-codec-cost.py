"""Independent CODEC-010 observation and fixture admission controls."""
import importlib.util
from pathlib import Path
import unittest

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("codec_cost", HERE / "run-codec-cost.py")
RUNNER = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(RUNNER)


class CodecCostTests(unittest.TestCase):
    def setUp(self):
        self.root = HERE.parents[1]
        self.pins = RUNNER.load_pins(self.root)
        self.expected = RUNNER.schedule(1)[0]
        fixture = RUNNER.fixture_for(self.pins, self.expected["profile"], self.expected["size"])
        self.row = {
            **self.expected, "exit_code": 0, "failure": None,
            "fixture_sha256": fixture["portableSha256"], "output_sha256": fixture["portableSha256"],
            "portable_bytes": fixture["portableBytes"], "text_bytes": fixture["textBytes"],
            "mark_runs": fixture["markRuns"], "elapsed_ns": 5000,
            "rss_before_kib": 1024, "rss_after_kib": 2048, "hwm_kib": 3072,
            "verdict": "Pass", "start_unix_ns": 1, "wall_ns": 10000,
        }

    def test_all_golden_pins_are_derived_from_exact_independent_semantic_plan(self):
        self.assertEqual(len(self.pins["fixtures"]), 6)
        for case in self.pins["fixtures"]:
            data = RUNNER.golden_bytes(self.root, case)
            self.assertEqual(len(data), case["portableBytes"])
            self.assertEqual(RUNNER.sha_bytes(data), case["portableSha256"])

    def test_schedule_all_cells_and_no_duplicate_attempt(self):
        schedule = RUNNER.schedule(30)
        self.assertEqual(len(schedule), 720)
        self.assertEqual(len({x["attempt"] for x in schedule}), 720)
        cells = {}
        for row in schedule:
            key = RUNNER.cell(row)
            cells[key] = cells.get(key, 0) + 1
        self.assertEqual(len(cells), 24)
        self.assertEqual(set(cells.values()), {30})
        self.assertEqual(schedule, RUNNER.schedule(30))

    def test_correct_observation_admitted(self):
        self.assertIsNone(RUNNER.invalid_reason(self.row, self.expected, self.pins))

    def test_wrong_fixture_or_roundtrip_is_invalid(self):
        for field, value in [
            ("size", 42), ("profile", "wrong"), ("fixture_sha256", "0" * 64),
            ("output_sha256", "1" * 64), ("portable_bytes", 1),
            ("text_bytes", 0), ("mark_runs", -1), ("verdict", "Fail"),
        ]:
            with self.subTest(field=field):
                self.assertIsNotNone(RUNNER.invalid_reason({**self.row, field: value}, self.expected, self.pins))

    def test_missing_and_invalid_metrics_never_admitted(self):
        for field, value in [
            ("elapsed_ns", 0), ("elapsed_ns", float("nan")), ("rss_before_kib", None),
            ("rss_after_kib", False), ("hwm_kib", -1), ("exit_code", 124),
            ("failure", "timeout"), ("wall_ns", 0), ("wall_ns", 4999),
            ("hwm_kib", 1000),
        ]:
            with self.subTest(field=field):
                self.assertIsNotNone(RUNNER.invalid_reason({**self.row, field: value}, self.expected, self.pins))

    def test_missing_duplicate_or_mismatched_schedule_not_qualified(self):
        repeated = RUNNER.schedule(1)
        summary = RUNNER.summarize([self.row], repeated, self.pins, 1)
        self.assertEqual(len(summary), 24)
        self.assertEqual(sum(x["valid"] for x in summary), 1)
        self.assertEqual(sum(x["status"] == "Smoke" for x in summary), 1)
        for rows in [[self.row, self.row], [{**self.row, "attempt": 999}]]:
            with self.assertRaises(ValueError):
                RUNNER.summarize(rows, repeated, self.pins, 1)

    def test_nearest_rank_and_throughput(self):
        values = list(range(1, 31))
        self.assertEqual(RUNNER.nearest_rank(values, 0.5), 15)
        self.assertEqual(RUNNER.nearest_rank(values, 0.95), 29)
        self.assertEqual(RUNNER.throughput_mib_s(1048576, 1_000_000_000), 1.0)


if __name__ == "__main__":
    unittest.main()

