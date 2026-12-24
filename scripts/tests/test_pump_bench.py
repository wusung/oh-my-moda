"""scripts/py/pump_bench.py 的 unittest（PROC-pump-120s 2026-12-24）：擷取規則區段、沙盒 ROOT 改寫、決策比對。
不碰真 repo、不跑 pump.sh；git 用暫存目錄。執行：python3 -I -m unittest discover -s scripts/tests -p 'test_pump_bench.py'
"""
import importlib.util
import json
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
_spec = importlib.util.spec_from_file_location("pump_bench", SCRIPTS / "py" / "pump_bench.py")
PB = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(PB)

PUMP = """LEAD=${RESIDENT[lead]}; X=1
# 5 sa
a=1
# 6 驗收
b=2
c=3
# 6b 驗收回歸
d=4
"""


class Extract(unittest.TestCase):
    def test_block_is_between_markers_and_header_found(self):
        hdr, block = PB.extract(PUMP, "# 6 驗收", "# 6b ")
        self.assertTrue(hdr.startswith("LEAD=${RESIDENT[lead]}"))
        self.assertEqual(block, "# 6 驗收\nb=2\nc=3")

    def test_missing_marker_raises(self):
        with self.assertRaises(StopIteration):
            PB.extract(PUMP, "# 99 none", "# 6b ")


class Compare(unittest.TestCase):
    def write(self, d, runs):
        p = pathlib.Path(d) / f"r{len(list(pathlib.Path(d).iterdir()))}.json"
        p.write_text(json.dumps({"runs": runs}), encoding="utf-8")
        return str(p)

    def test_same_decisions_pass_and_timing_ignored(self):
        with tempfile.TemporaryDirectory() as d:
            a = self.write(d, [{"ok": True, "seconds": 10.0, "decisions": ["PUSH|k|p|m", "QA|X"]}])
            b = self.write(d, [{"ok": True, "seconds": 99.0, "decisions": ["PUSH|k|p|m", "QA|X"]}])
            self.assertTrue(PB.compare(a, b))

    def test_different_decision_fails(self):
        with tempfile.TemporaryDirectory() as d:
            a = self.write(d, [{"ok": True, "seconds": 1, "decisions": ["PUSH|k|p|m"]}])
            b = self.write(d, [{"ok": True, "seconds": 1, "decisions": ["PUSH|k|p|other"]}])
            self.assertFalse(PB.compare(a, b))


    def test_invalid_run_never_passes(self):
        """PR-794 review：驅動失敗（ok=False、無決策）不得判為 SAME。"""
        with tempfile.TemporaryDirectory() as d:
            a = self.write(d, [{"ok": False, "seconds": None, "decisions": []}])
            b = self.write(d, [{"ok": False, "seconds": None, "decisions": []}])
            self.assertFalse(PB.compare(a, b))
            self.assertFalse(PB.compare(self.write(d, []), self.write(d, [])))


class Sandbox(unittest.TestCase):
    def test_lib_roles_root_points_to_sandbox_and_scripts_copied(self):
        with tempfile.TemporaryDirectory() as tree, tempfile.TemporaryDirectory() as work:
            s = pathlib.Path(tree) / "scripts"
            s.mkdir()
            (s / "lib-roles.sh").write_text("WS=wD\n" + PB.ROOT_LINE + "\necho ok\n", encoding="utf-8")
            (s / "py").mkdir()
            (s / "py" / "marker.py").write_text("x = 1\n", encoding="utf-8")
            root = PB.sandbox(work, tree)
            text = (root / "scripts" / "lib-roles.sh").read_text(encoding="utf-8")
            self.assertIn(f"ROOT={root}", text)
            self.assertNotIn(PB.ROOT_LINE, text)
            self.assertTrue((root / "scripts" / "py" / "marker.py").is_file())
            self.assertTrue((root / "docs" / "coordination" / ".pump").is_dir())

    def test_missing_root_line_aborts(self):
        with tempfile.TemporaryDirectory() as tree, tempfile.TemporaryDirectory() as work:
            s = pathlib.Path(tree) / "scripts"
            s.mkdir()
            (s / "lib-roles.sh").write_text("echo no root\n", encoding="utf-8")
            with self.assertRaises(SystemExit):
                PB.sandbox(work, tree)


if __name__ == "__main__":
    unittest.main()
