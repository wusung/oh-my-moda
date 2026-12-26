"""scripts/py/swe_ommd_dispatch.py：派正式任務給 swe-ommd（使用者 2026-12-27 ommd 上線）。

拋棄式 git repo；GitHub 以假函式代替，不碰 live herdr。
"""
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS / "py"))
import swe_ommd_dispatch as D  # noqa: E402

ENV = {"PATH": "/usr/bin:/bin", "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1", "GIT_AUTHOR_NAME": "t",
       "GIT_AUTHOR_EMAIL": "t@example.invalid", "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid"}


class Dispatch(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name) / "r"
        (self.root / "oh-my-moda/docs/requirements").mkdir(parents=True)
        (self.root / "handoff").mkdir()
        rows = [("D-1", "Pending"), ("D-2", "Deployed"), ("D-3", "In Progress"), ("D-4", "Redo")]
        (self.root / "oh-my-moda/docs/requirements/backlog.md").write_text(
            "".join(f"| {i} | defect | 說明 `a \\| b` | {s} | Low | lead | 備註 |\n" for i, s in rows), encoding="utf-8")
        self.git("init", "-q", "-b", "main")
        self.git("add", ".")
        self.git("commit", "-qm", "base")
        self.heads = []
        self.saved = D.open_pr_heads
        D.open_pr_heads = lambda root: self.heads

    def tearDown(self):
        D.open_pr_heads = self.saved
        self.tmp.cleanup()

    def git(self, *a):
        subprocess.run(["git", "-C", str(self.root), *a], check=True, capture_output=True, env=ENV)

    def trial(self, tid):
        self.git("checkout", "-q", "-b", f"{tid}-swe-ommd")
        (self.root / f"{tid}.txt").write_text("x", encoding="utf-8")
        self.git("add", f"{tid}.txt")
        self.git("commit", "-qm", tid)
        self.git("checkout", "-q", "main")

    def go(self, tid):
        try:
            return D.dispatch(self.root, tid, True)
        except D.Stop as s:
            return str(s)

    def test_state_decides(self):
        self.assertTrue(self.go("D-1").startswith("OK D-1"))
        self.assertTrue(self.go("D-4").startswith("OK D-4"))
        self.assertIn("SKIP", self.go("D-2"))
        self.assertIn("查無此列", self.go("D-9"))

    def test_in_progress_needs_trial_and_no_merge(self):
        self.assertIn("SKIP", self.go("D-3"))
        self.trial("D-3")
        self.assertTrue(self.go("D-3").startswith("OK D-3"))
        (self.root / "handoff/D-3-merge-platform.md").write_text("**已合入：** abc\n", encoding="utf-8")
        self.assertIn("已有合入 main 的 PR", self.go("D-3"))

    def test_open_pr_or_branch_blocks(self):
        self.heads = ["D-1-swe-123"]
        self.assertIn("SKIP", self.go("D-1"))
        self.heads = ["D-10-swe-123"]   # 前綴相同的別的任務不算
        self.assertTrue(self.go("D-1").startswith("OK D-1"))
        self.git("branch", "D-1-swe-5")
        self.assertIn("SKIP", self.go("D-1"))

    def test_next_takes_trial_work_only(self):
        self.assertTrue(self.go("next").startswith("NONE"))
        self.git("branch", "D-4-swe-ommd")   # 沒有 commit 的試跑不收
        self.assertTrue(self.go("next").startswith("NONE"))
        self.trial("D-2")   # 已部署的不收
        self.trial("D-1")
        self.assertTrue(self.go("next").startswith("OK D-1"))

    def test_conflicting_trial_is_not_brought_in(self):
        self.trial("D-1")
        (self.root / "D-1.txt").write_text("other", encoding="utf-8")
        self.git("add", "D-1.txt")
        self.git("commit", "-qm", "conflict")
        c = D.trial_commits(self.root, "D-1", D.local_branches(self.root))
        self.assertIn("衝突", D.bring_trial(self.root, self.root, "D-1", c))
        st = subprocess.run(["git", "-C", str(self.root), "status", "--porcelain"], capture_output=True, text=True, check=True, env=ENV)
        self.assertEqual(st.stdout, "")


if __name__ == "__main__":
    unittest.main()
