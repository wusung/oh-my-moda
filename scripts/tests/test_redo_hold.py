"""scripts/py/redo_hold.py：backlog 列含 [no-redo-dispatch] → 維持 Redo 但推進器不派、不催（2026-12-20 REDO-hold-SA-058）。

redo_next／work_audit 的端到端：smoke-test.sh S5、test_work_audit.py test_redo_hold_token。
"""
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import redo_hold  # noqa: E402

PY = SCRIPTS / "py" / "redo_hold.py"
BACKLOG = ("# Backlog\n\n| ID | Source | Item | Status | Priority | Work Stream | Notes |\n|----|----|----|----|----|----|----|\n"
           "| SA-058 | sa | item | Redo | High | lead | 併入 REQ-024 [no-redo-dispatch] |\n"
           "| SA-059 | sa | item | Redo | High | lead | n |\n"
           "說明：[no-redo-dispatch] 不在表格列不算\n"
           "| ID | x [no-redo-dispatch] |\n")


class RedoHold(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.b = pathlib.Path(self.tmp.name) / "backlog.md"
        self.b.write_text(BACKLOG, encoding="utf-8")

    def tearDown(self):
        self.tmp.cleanup()

    def cli(self, *a):
        return subprocess.run([sys.executable, "-I", str(PY), "--backlog", str(self.b), *a], capture_output=True, text=True, timeout=30)

    def test_held_ids(self):
        self.assertEqual(redo_hold.held_ids(BACKLOG), {"SA-058"}, "只認第一欄為 Task ID 的表格列")

    def test_cli_held(self):
        self.assertEqual(self.cli("held", "SA-058").returncode, 0, "有標記 → 不派")
        self.assertEqual(self.cli("held", "SA-059").returncode, 1, "沒有標記 → 照常派")

    def test_cli_filter(self):
        r = self.cli("filter", "SA-058", "SA-059", "SA-1")
        self.assertEqual((r.returncode, r.stdout.strip()), (0, "SA-059 SA-1"))
        self.assertEqual(self.cli("filter").stdout.strip(), "")

    def test_missing_backlog(self):
        self.b.unlink()
        self.assertEqual(self.cli("held", "SA-058").returncode, 1, "讀不到 backlog → 不擋派工")
        self.assertEqual(self.cli("filter", "SA-058").stdout.strip(), "SA-058")

    def test_callers_wired(self):
        """推進器規則 3 的三個選取點都經 redo_hold.py（派 dev、推 PM 釐清、推 PM 判定）。"""
        lib = (SCRIPTS / "lib-roles.sh").read_text(encoding="utf-8")
        pump = (SCRIPTS / "pump.sh").read_text(encoding="utf-8")
        self.assertIn('redo_hold.py" --backlog "$BACKLOG" held "$i" && continue', lib)
        self.assertIn('redo_hold.py" --backlog "$BACKLOG" filter $(redo_clarify_ids)', pump)
        self.assertIn('redo_hold.py" --backlog "$BACKLOG" filter $(redo_ids)', pump)


if __name__ == "__main__":
    unittest.main()
