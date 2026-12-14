"""scripts/py/pr_close.py 的 unittest（關閉非資源／決策的 task PR；使用者 2026-12-13）。
gh 用假的（暫存目錄的 PATH 前置假指令，記錄參數）；根目錄以 OMMD_TEST_ROOT 注入；不連網。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
FAKE_GH = """#!/bin/sh
{ printf 'gh %s' "$*" | tr '\\n' '|'; echo; } >> "$FAKE_LOG"   # 多行留言以 | 接成一行
case "$1 $2" in
  "pr view") cat "$FAKE_DIR/pr-$3.json" 2>/dev/null || exit 1 ;;
  "pr close") exit "${FAKE_CLOSE_RC:-0}" ;;
  "api user") echo me ;;
  *) exit 1 ;;
esac
"""


def pr(n, ref, state="OPEN", login="me", base="main", cross=False):
    return {"number": n, "state": state, "headRefName": ref, "baseRefName": base, "isCrossRepository": cross, "author": {"login": login}}


class PrClose(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        t = pathlib.Path(self.tmp.name)
        self.root, self.bin, self.log = t / "repo", t / "bin", t / "gh.log"
        self.pump = self.root / "docs" / "coordination" / ".pump"
        for d in (self.bin, self.pump):
            d.mkdir(parents=True)
        (self.bin / "gh").write_text(FAKE_GH)
        (self.bin / "gh").chmod(0o755)

    def tearDown(self):
        self.tmp.cleanup()

    def prs(self, *ps):
        for p in ps:
            (pathlib.Path(self.tmp.name) / f"pr-{p['number']}.json").write_text(json.dumps(p))

    def run_pc(self, *args, **env):
        e = {"PATH": f"{self.bin}:/usr/bin:/bin", "HOME": self.tmp.name, "OMMD_TEST_ROOT": str(self.root), "PR_GH_LOGIN": "me",
             "FAKE_LOG": str(self.log), "FAKE_DIR": self.tmp.name, **env}
        r = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "pr_close.py"), *args], capture_output=True, text=True, env=e, timeout=60)
        return r.returncode, r.stdout.strip().splitlines()[-1] if r.stdout.strip() else r.stderr

    def gh_calls(self):
        return self.log.read_text().splitlines() if self.log.exists() else []

    def closed(self):
        return [c for c in self.gh_calls() if c.startswith("gh pr close")]

    def test_ok_close(self):
        self.prs(pr(77, "SA-200-swe-1121"))
        (self.pump / "review-try-77-x").write_text("")
        rc, last = self.run_pc("77", "--reason", "lead 裁決不需改程式碼\x07")
        self.assertEqual((rc, last), (0, "PR-CLOSE OK #77"))
        c = self.closed()
        self.assertEqual(len(c), 1)
        self.assertTrue(c[0].startswith("gh pr close 77 --comment 關閉理由：lead 裁決不需改程式碼"), c[0])
        self.assertIn("使用者 2026-12-13 授權", c[0])
        self.assertNotIn("--delete-branch", c[0])
        self.assertFalse((self.pump / "review-try-77-x").exists(), "清推進器狀態檔")
        self.assertIn("pr-close #77", (self.root / "docs" / "coordination" / "patrol.log").read_text())

    def test_superseded_ok(self):
        self.prs(pr(65, "SA-208-swe-20261249"), pr(81, "SA-208-swe-20261265"))
        rc, last = self.run_pc("65", "--superseded-by", "81", "--reason", "由 #81 取代")
        self.assertEqual((rc, last), (0, "PR-CLOSE OK #65"))
        self.assertIn("由 #81 取代。", self.closed()[0])

    def test_superseded_by_merged_ok(self):
        self.prs(pr(65, "SA-208-swe-1"), pr(81, "SA-208-swe-2", state="MERGED"))
        self.assertEqual(self.run_pc("65", "--superseded-by", "81", "--reason", "x")[0], 0)

    def test_superseded_mismatch_task_id(self):
        self.prs(pr(65, "SA-208-swe-1"), pr(81, "SA-209-swe-2"))
        rc, last = self.run_pc("65", "--superseded-by", "81", "--reason", "x")
        self.assertEqual(rc, 1)
        self.assertTrue(last.startswith("PR-CLOSE FAIL ") and "Task ID" in last, last)
        self.assertEqual(self.closed(), [])

    def test_superseded_same_branch_or_closed(self):
        self.prs(pr(65, "SA-208-swe-1"), pr(81, "SA-208-swe-1"), pr(82, "SA-208-swe-3", state="CLOSED"), pr(83, "SA-208-swe-4", login="x"))
        for m in ("81", "82", "83", "65"):
            rc, last = self.run_pc("65", "--superseded-by", m, "--reason", "x")
            self.assertEqual(rc, 1, m)
            self.assertTrue(last.startswith("PR-CLOSE FAIL "), last)
        self.assertEqual(self.closed(), [])

    def test_refuse_pr_and_batch_heads(self):
        self.prs(pr(5, "pr/flow-x"), pr(6, "batch-20261213-1200"), pr(7, "feature-x"))
        for n in ("5", "6", "7"):
            rc, last = self.run_pc(n, "--reason", "x")
            self.assertEqual(rc, 1, n)
            self.assertTrue(last.startswith("PR-CLOSE FAIL "), last)
        self.assertEqual(self.closed(), [])

    def test_flow_pr_superseded(self):
        """pr/*：只有 --superseded-by 另一張本帳號 pr/* PR 才關（使用者 2026-12-14 #110）。"""
        self.prs(pr(110, "pr/a"), pr(112, "pr/a-v2", state="MERGED"), pr(113, "SA-1-swe-2"), pr(114, "pr/b", login="other"), pr(115, "pr/a"))
        self.assertEqual(self.run_pc("110", "--reason", "x", "--superseded-by", "113")[0], 1, "取代者是 task PR → FAIL")
        self.assertEqual(self.run_pc("110", "--reason", "x", "--superseded-by", "114")[0], 1, "取代者非本帳號 → FAIL")
        self.assertEqual(self.run_pc("110", "--reason", "x", "--superseded-by", "115")[0], 1, "同一分支 → FAIL")
        self.assertEqual(self.closed(), [])
        self.assertEqual(self.run_pc("110", "--reason", "第一個 commit 違反 bash_lint", "--superseded-by", "112"), (0, "PR-CLOSE OK #110"))
        self.assertEqual(len(self.closed()), 1)

    def test_refuse_non_own(self):
        self.prs(pr(8, "SA-1-swe-1", login="other"), pr(9, "SA-1-swe-2", cross=True), pr(10, "SA-1-swe-3", base="develop"))
        for n in ("8", "9", "10"):
            rc, last = self.run_pc(n, "--reason", "x")
            self.assertEqual(rc, 1, n)
            self.assertTrue(last.startswith("PR-CLOSE FAIL "), last)
        self.assertEqual(self.closed(), [])

    def test_merged_fail_closed_skip(self):
        self.prs(pr(11, "SA-1-swe-1", state="MERGED"), pr(12, "SA-1-swe-2", state="CLOSED"))
        rc, last = self.run_pc("11", "--reason", "x")
        self.assertEqual(rc, 1)
        self.assertTrue(last.startswith("PR-CLOSE FAIL "), last)
        self.assertEqual(self.run_pc("12", "--reason", "x"), (0, "PR-CLOSE SKIP #12 已關閉"))
        self.assertEqual(self.closed(), [])

    def test_missing_reason(self):
        self.prs(pr(13, "SA-1-swe-1"))
        for args in (("13",), ("13", "--reason", "  "), ("13", "--reason", "\x07\x1b")):
            rc, last = self.run_pc(*args)
            self.assertEqual(rc, 1, args)
            self.assertTrue(last.startswith("PR-CLOSE FAIL --reason"), last)
        self.assertEqual(self.gh_calls(), [], "缺理由不查 gh")

    def test_gh_failures(self):
        rc, last = self.run_pc("404", "--reason", "x")
        self.assertEqual(rc, 1)
        self.assertTrue(last.startswith("PR-CLOSE FAIL gh pr view #404"), last)
        self.prs(pr(14, "SA-1-swe-1"))
        rc, last = self.run_pc("14", "--reason", "x", FAKE_CLOSE_RC="1")
        self.assertEqual(rc, 1)
        self.assertTrue(last.startswith("PR-CLOSE FAIL gh pr close #14"), last)
        self.assertFalse((self.root / "docs" / "coordination" / "patrol.log").exists(), "關閉失敗不記 OK")


if __name__ == "__main__":
    unittest.main()
