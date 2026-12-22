"""scripts/py/lead_slots.py：Redo 保留名額與 Pending 可派數（2026-12-22 LEAD-MSG-redo-reserve）。

lib-roles.sh lead_msg 的端到端（swe=3/CAP=4 有待派 Redo 不出現「有空位」等 AC）：smoke-test.sh S5。
"""
import pathlib
import subprocess
import sys
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import lead_slots  # noqa: E402

PY = SCRIPTS / "py" / "lead_slots.py"


def run(*args):
    return subprocess.run([sys.executable, "-I", str(PY), *args], capture_output=True, text=True, check=False)


class LeadSlots(unittest.TestCase):
    def test_ticket_ac(self):
        self.assertEqual(lead_slots.slots(3, 4, "", "ZT-904"), (1, 0), "swe=3/4＋待派 Redo → 可派 0")
        self.assertEqual(lead_slots.slots(3, 4, "", ""), (0, 1), "沒有 Redo → 可派 1")
        self.assertEqual(lead_slots.slots(2, 4, "", "ZT-904"), (1, 1), "swe=2/4＋Redo → 可派 1")

    def test_redo_active_reserves(self):
        self.assertEqual(lead_slots.slots(3, 4, "swe-9:ZT-904", ""), (1, 0))
        self.assertEqual(lead_slots.slots(1, 4, " \n", " "), (0, 3), "只有空白 → 不保留")

    def test_never_negative(self):
        self.assertEqual(lead_slots.slots(5, 4, "", "x"), (1, 0))

    def test_cli(self):
        p = run("3", "4", "", "ZT-904")
        self.assertEqual((p.returncode, p.stdout), (0, "1 0\n"))
        p = run("2", "4")
        self.assertEqual((p.returncode, p.stdout), (0, "0 2\n"))

    def test_cli_bad_args(self):
        for args in ((), ("3",), ("x", "4"), ("-1", "4"), ("1", "2", "a", "b", "c")):
            p = run(*args)
            self.assertEqual(p.returncode, 2, args)
            self.assertIn("LEAD-SLOTS FAIL", p.stderr)
            self.assertEqual(p.stdout, "")

    def test_shared_by_callers(self):
        """pump.sh 規則 3、lead_msg、watch-files.sh 都經 lead_slots.py（不各自判斷 s<CAP）。"""
        lib = (SCRIPTS / "lib-roles.sh").read_text(encoding="utf-8")
        pump = (SCRIPTS / "pump.sh").read_text(encoding="utf-8")
        wf = (SCRIPTS / "watch-files.sh").read_text(encoding="utf-8")
        self.assertIn('lead_slots.py" "$s" "$CAP" "$(redo_active)" "$(redo_next || true)"', lib)
        self.assertNotIn('if [ "$s" -lt "$CAP" ] && [ "$p" -gt 0 ]', lib)
        self.assertIn('lead_slots.py" "$s" "$CAP" "$ra" "$rn"', pump)
        self.assertIn('[[ "$m" == *"swe 有空位"* ]] || {', wf)


if __name__ == "__main__":
    unittest.main()
