"""scripts/py/include_line.py：任務的合併全部 sha 納入到較新的線、原線未出貨 → 任務改歸（2026-12-23 RELEASE-include-line）。"""
import io
import pathlib
import subprocess
import sys
import unittest

PY = pathlib.Path(__file__).resolve().parents[1] / "py"
sys.path.append(str(PY))
import include_line as IL  # noqa: E402


def run(pending, lines):
    return IL.reassign(set(pending.split()), *IL.parse(io.StringIO("\n".join(lines) + "\n")))


class Reassign(unittest.TestCase):
    def test_frozen_reverted_then_included_to_open_line(self):
        """D-077：在凍結線 0.10.0 切點內、已被 rc revert（最新 rc 合併清單不含），合併 sha 納入 0.11.0（開放線）→ 取消歸屬"""
        got = run("0.9.0 0.10.0", ["own D-077 0.10.0", "own D-065 0.10.0", "merge c559 D-077", "merge c631 D-065",
                                   "incl c559 0.11.0", "has 0.10.0 c631"])
        self.assertEqual(got, [("D-077", "-")])

    def test_included_to_newer_pending_line(self):
        got = run("0.9.0 0.10.0", ["own T-1 0.9.0", "merge c1 T-1", "incl c1 0.10.0"])
        self.assertEqual(got, [("T-1", "0.10.0")])

    def test_oldest_newer_version_wins(self):
        got = run("0.9.0 0.10.0", ["own T-1 0.9.0", "merge c1 T-1", "merge c2 T-1", "incl c1 0.11.0", "incl c2 0.10.0"])
        self.assertEqual(got, [("T-1", "0.10.0")])

    def test_shipped_in_line_rc_keeps_owner(self):
        """本線最新 rc 已含該合併（已出貨）→ 不改歸"""
        self.assertEqual(run("0.10.0", ["own T-1 0.10.0", "merge c1 T-1", "incl c1 0.11.0", "has 0.10.0 c1"]), [])

    def test_partial_include_keeps_owner(self):
        """只有部分合併納入較新的線 → 不改歸"""
        self.assertEqual(run("0.10.0", ["own T-1 0.10.0", "merge c1 T-1", "merge c2 T-1", "incl c1 0.11.0"]), [])

    def test_include_same_or_older_line_keeps_owner(self):
        self.assertEqual(run("0.9.0 0.10.0", ["own T-1 0.10.0", "merge c1 T-1", "incl c1 0.10.0"]), [])
        self.assertEqual(run("0.9.0 0.10.0", ["own T-1 0.10.0", "merge c1 T-1", "incl c1 0.9.0"]), [])

    def test_no_merges_or_not_owned(self):
        self.assertEqual(run("0.10.0", ["own T-1 0.10.0", "incl c1 0.11.0"]), [])
        self.assertEqual(run("0.10.0", ["merge c1 T-2", "incl c1 0.11.0"]), [])

    def test_version_compare_numeric(self):
        """0.10.0 > 0.9.0（數字比較，不是字串）"""
        self.assertEqual(run("0.9.0 0.10.0", ["own T-1 0.9.0", "merge c1 T-1", "incl c1 0.10.0"]), [("T-1", "0.10.0")])
        self.assertEqual(run("0.9.0 0.10.0", ["own T-1 0.10.0", "merge c1 T-1", "incl c1 0.9.0"]), [])

    def test_cli(self):
        p = subprocess.run([sys.executable, "-I", str(PY / "include_line.py"), "0.10.0"], input="own D-077 0.10.0\nmerge c559 D-077\nincl c559 0.11.0\njunk\n",
                           capture_output=True, text=True, check=False)
        self.assertEqual((p.returncode, p.stdout), (0, "D-077 -\n"))
        p = subprocess.run([sys.executable, "-I", str(PY / "include_line.py")], input="", capture_output=True, text=True, check=False)
        self.assertEqual(p.returncode, 2)


if __name__ == "__main__":
    unittest.main()
