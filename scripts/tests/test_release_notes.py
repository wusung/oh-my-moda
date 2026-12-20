import os
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "..", "py", "release_notes.py")
sys.path.append(os.path.join(HERE, "..", "py"))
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

    def test_notes_product_heading(self):
        text = "## oh my jet v0.9.0-rc.1（2026-12-20，部署 abc1234）\n- SA-1：新\n\n" + CHANGELOG
        self.assertEqual(rn.notes("v0.9.0-rc.1", text), "- SA-1：新")
        self.assertIsNone(rn.notes("v0.9.0", text), "正式版不得誤配 rc 段落")
        self.assertEqual(rn.notes("v0.2.0", text), "- SA-001：乙\n- SA-212：丙", "舊格式段落照常辨識")

    def test_title(self):
        self.assertEqual(rn.title("v0.9.0-rc.1"), "oh my jet v0.9.0-rc.1")
        r = run("title", "v0.9.0")
        self.assertEqual((r.returncode, r.stdout.strip()), (0, "oh my jet v0.9.0"))
        self.assertEqual(run("title", "0.9.0").returncode, 1)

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

    # ── Redo 的任務不寫成本版功能（handoff/PROMOTE-STALE-VERDICT-lead.md）──
    REDO_BODY = "- SA-1: 功能甲\n- SA-2: 沒過的乙\n  REQ：x.md\n  註：續行\n- SA-3: 功能丙"
    ST = {"SA-1": "Done", "SA-2": "Redo", "SA-3": "Done"}

    def test_render_final_moves_redo_with_continuation(self):
        out = rn.render("v0.4.0", self.REDO_BODY, self.ST)
        main, redo = out.split("\n\n### 未通過驗收，待重做\n")
        self.assertEqual(main, "- SA-1: 功能甲\n- SA-3: 功能丙")
        self.assertIn("不是本版功能", redo)
        self.assertTrue(redo.endswith("- SA-2: 沒過的乙\n  REQ：x.md\n  註：續行"), redo)

    def test_render_rc_does_not_use_backlog(self):
        self.assertEqual(rn.render("v0.4.0-rc.1", self.REDO_BODY, self.ST), self.REDO_BODY)

    def test_render_without_redo_unchanged(self):
        self.assertEqual(rn.render("v0.4.0", self.REDO_BODY, {}), self.REDO_BODY)
        self.assertEqual(rn.render("v0.4.0", self.REDO_BODY, None), self.REDO_BODY)

    def test_pm_placed_redo_section_is_frozen(self):
        body = "- SA-1: 功能甲\n\n### 未通過驗收，待重做\nPM 的說明\n- SA-2: 乙\n  續行"
        st = {"SA-1": "Done", "SA-2": "Done"}             # 日後 SA-2 改 Done：仍留在待重做小節
        main, redo, placed, moved = rn.split_redo(body, st)
        self.assertEqual((main, placed, moved), ("- SA-1: 功能甲", ["SA-2"], []))
        self.assertEqual(redo, "- SA-2: 乙\n  續行")
        out = rn.render("v0.4.0", body, st)
        self.assertNotIn("PM 的說明", out)
        self.assertEqual(out.count("### 未通過驗收，待重做"), 1)
        self.assertEqual(rn.render("v0.4.0-rc.1", body, None), out)

    def test_cli_notes_reads_backlog(self):
        d = tempfile.mkdtemp()
        try:
            os.makedirs(os.path.join(d, "docs"))
            os.makedirs(os.path.join(d, "oh-my-moda", "docs", "requirements"))
            cl = os.path.join(d, "docs", "changelog.md")
            with open(cl, "w", encoding="utf-8") as f:
                f.write("## v0.4.0（x）\n" + self.REDO_BODY + "\n")
            bl = os.path.join(d, "oh-my-moda", "docs", "requirements", "backlog.md")
            with open(bl, "w", encoding="utf-8") as f:
                f.write("| ID | T | S |\n|---|---|---|\n| SA-1 | a | Done |\n| SA-2 | b | Redo |\n| SA-3 | c | Done |\n")
            r = run("notes", "v0.4.0", cl)                  # 預設：changelog 旁的 ../oh-my-moda/docs/requirements/backlog.md
            self.assertEqual(r.returncode, 0, r.stdout)
            self.assertTrue(r.stdout.startswith("- SA-1: 功能甲\n- SA-3: 功能丙\n\n### 未通過驗收，待重做\n"), r.stdout)
            self.assertEqual(run("notes", "v0.4.0", cl, bl).stdout, r.stdout)
            r = run("notes", "v0.4.0", cl, os.path.join(d, "nope.md"))
            self.assertEqual(r.returncode, 1)
            self.assertTrue(r.stdout.startswith("RELNOTE FAIL 讀不到 backlog"), r.stdout)
            os.unlink(bl)                                    # 預設路徑不存在：不依狀態移動
            self.assertEqual(run("notes", "v0.4.0", cl).stdout.strip(), self.REDO_BODY)
        finally:
            shutil.rmtree(d)

    def test_check_rejects_bad_tag(self):
        for bad in ["v0.2", "0.2.0", "v0.2.0;rm", "v0.2.0-beta", "deploy-abc"]:
            r = run("check", bad)
            self.assertEqual(r.returncode, 1, bad)
            self.assertTrue(r.stdout.strip().startswith("RELNOTE FAIL"), bad)
        self.assertEqual(run("check", "v0.2.0-rc.3").stdout.strip(), "RELNOTE OK v0.2.0-rc.3 rc")
        self.assertEqual(run("check", "v0.2.0").stdout.strip(), "RELNOTE OK v0.2.0 final")


if __name__ == "__main__":
    unittest.main()
