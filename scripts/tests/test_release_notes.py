import os
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "..", "py", "release_notes.py")
sys.path.insert(0, os.path.join(HERE, "..", "py"))
import release_notes as rn  # noqa: E402

CHANGELOG = """## v0.3.0（2026-12-09，部署 dd5f8833，tag v0.3.0）
- SA-206：甲

## v0.2.0-rc.1（2026-12-09）
- rc 段

## v0.2.0（2026-12-09，tag v0.2.0）
- SA-001：乙
- SA-212：丙

## v0.1.4
- 舊
"""


def run(*args):
    return subprocess.run([sys.executable, "-I", SCRIPT, *args], capture_output=True, text=True, timeout=30)


class T(unittest.TestCase):
    def test_notes_exact_section(self):
        self.assertEqual(rn.notes("v0.2.0", CHANGELOG), "- SA-001：乙\n- SA-212：丙")

    def test_notes_not_confused_with_rc(self):
        self.assertEqual(rn.notes("v0.2.0-rc.1", CHANGELOG), "- rc 段")
        self.assertNotIn("rc 段", rn.notes("v0.2.0", CHANGELOG))

    def test_notes_heading_without_suffix(self):
        self.assertEqual(rn.notes("v0.1.4", CHANGELOG), "- 舊")

    def test_notes_missing(self):
        self.assertIsNone(rn.notes("v9.9.9", CHANGELOG))

    def test_cli_notes_fallback(self):
        with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as f:
            f.write(CHANGELOG)
        try:
            r = run("notes", "v9.9.9", f.name)
            self.assertEqual(r.returncode, 0)
            self.assertIn("尚未寫入", r.stdout)
            r = run("notes", "v0.3.0", f.name)
            self.assertEqual(r.stdout.strip(), "- SA-206：甲")
        finally:
            os.unlink(f.name)

    def test_latest(self):
        tags = ["v0.1.4", "v0.2.0", "v0.3.0", "v0.4.0-rc.1"]
        self.assertTrue(rn.is_latest("v0.3.0", tags))
        self.assertFalse(rn.is_latest("v0.2.0", tags))   # 補建舊版不得搶 latest
        self.assertFalse(rn.is_latest("v0.4.0-rc.1", tags))
        self.assertTrue(rn.is_latest("v0.10.0", tags + ["v0.10.0"]))  # 數值比較而非字串

    def test_check_rejects_bad_tag(self):
        for bad in ["v0.2", "0.2.0", "v0.2.0;rm", "v0.2.0-beta", "deploy-abc"]:
            r = run("check", bad)
            self.assertEqual(r.returncode, 1, bad)
            self.assertTrue(r.stdout.strip().startswith("RELNOTE FAIL"), bad)
        self.assertEqual(run("check", "v0.2.0-rc.3").stdout.strip(), "RELNOTE OK v0.2.0-rc.3 rc")
        self.assertEqual(run("check", "v0.2.0").stdout.strip(), "RELNOTE OK v0.2.0 final")


if __name__ == "__main__":
    unittest.main()
