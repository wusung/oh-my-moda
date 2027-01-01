"""scripts/py/swe_ommd_dispatch.py：派正式任務給 swe-ommd（使用者 2026-12-27 ommd 上線）。

拋棄式 git repo；GitHub 以假函式代替，不碰 live herdr。
"""
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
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
        self.heads, self.merged, self.stage, self.sent = [], [], "wait", []
        self.saved = D.pr_heads, D.facts, D.ommd_pane, D.send, D.run
        D.pr_heads = lambda state: self.heads if state == "open" else self.merged
        D.facts = lambda root: (self.stage, "下一步")
        D.ommd_pane = lambda root: "p"
        D.send = lambda pane, text: self.sent.append(text) or True
        real = D.run
        self.herdr, self.real_dispatch = [], D.dispatch
        D.run = lambda *c, **k: (self.herdr.append(c), (0, "", ""))[1] if c[0] == "herdr" else real(*c, **k)

    def tearDown(self):
        D.pr_heads, D.facts, D.ommd_pane, D.send, D.run = self.saved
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

    def rows(self, *rows):
        (self.root / "oh-my-moda/docs/requirements/backlog.md").write_text(
            "".join(f"| {i} | {k} | 說明 | {s} | {p} | {a} | {n} |\n" for i, k, s, p, a, n in rows), encoding="utf-8")

    def test_next_takes_trial_work_first(self):
        self.git("branch", "D-4-swe-ommd")   # 沒有 commit 的試跑不算成果
        self.trial("D-2")   # 已部署的不收
        self.trial("D-4x")   # backlog 查無
        self.assertTrue(self.go("next").startswith("OK D-1"))   # 沒有成果 → backlog
        self.trial("D-3")
        self.assertTrue(self.go("next").startswith("OK D-3"))

    def test_next_picks_backlog_by_priority_and_skips_unfit(self):
        self.rows(("D-9", "defect", "Pending", "Low", "lead", ""), ("D-8", "defect", "Pending", "High", "sa", ""),
                  ("D-7", "defect", "Pending", "High", "lead", "暫緩"), ("SA-6", "sa", "Pending", "High", "lead", ""),
                  ("D-5", "defect", "Pending", "Highest", "lead", ""), ("D-12", "defect", "Redo", "Medium", "lead", ""),
                  ("D-11", "defect", "Pending", "Medium", "lead", ""))
        self.assertTrue(self.go("next").startswith("OK D-11"))
        self.merged = ["D-11-swe-1", "D-12-swe-1"]   # Pending 已合入＝狀態落後；Redo 本來就有舊 PR
        self.assertTrue(self.go("next").startswith("OK D-12"))
        self.heads = ["D-12-swe-2"]
        self.assertTrue(self.go("next").startswith("OK D-9"))
        self.git("branch", "D-9-swe-3")
        self.assertTrue(self.go("next").startswith("NONE"))

    def session(self, task, ver="v1"):
        p = self.root / "docs/coordination/.swe-ommd-session"
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(f"session=x\nbin={ver}\ntask={task}\n", encoding="utf-8")

    def test_auto_moves_on_only_when_finished(self):
        self.session("D-4-swe-7")
        for self.stage in ("wait", "done", "fix", "decide"):
            self.assertTrue(D.auto(self.root, True).startswith("OK D-1"), self.stage)
        self.stage = "dev"
        for n in (1, 2, 3):
            self.assertIn(f"CONTINUE D-4-swe-7（第 {n} 次）", D.auto(self.root, False))
        self.assertEqual(len(self.sent), 3)
        self.assertIn("handoff/D-4-swe-7.md", self.sent[0])
        self.assertTrue(D.auto(self.root, True).startswith("OK D-1"))   # 達上限 → 換下一張
        self.session("D-4-swe-ommd")   # 試跑任務不提示
        self.assertTrue(D.auto(self.root, True).startswith("OK D-1"))

    def test_auto_pauses_after_repeated_giveups_until_new_version(self):
        self.stage = "dev"
        D.dispatch = lambda root, tid, dry: "OK D-1"
        self.addCleanup(setattr, D, "dispatch", self.real_dispatch)
        for task in ("D-4-swe-7", "D-5-swe-8"):
            self.session(task)
            for _ in range(3):
                self.assertTrue(D.auto(self.root, False).startswith("CONTINUE"))
            if task == "D-4-swe-7":
                self.assertTrue(D.auto(self.root, False).startswith("OK"))
        for _ in range(2):
            with self.assertRaises(D.Stop):
                D.auto(self.root, False)
        self.assertEqual(sum("暫停自動派工" in str(c) for c in self.herdr), 1)   # 只通知一次
        self.session("D-5-swe-8", "v2")
        self.assertTrue(D.auto(self.root, False).startswith("OK"))

    def test_failed_start_leaves_nothing_behind(self):
        """啟動失敗 → 收回 worktree、分支、交接單；否則自動派工每次失敗都多卡住一個任務。"""
        (self.root / "scripts/py").mkdir(parents=True, exist_ok=True)
        (self.root / "scripts/py/swe_seq.py").write_text("print('swe-9')\n", encoding="utf-8")
        (self.root / "scripts/swe-ommd-start.sh").write_text("echo 'SWE-OMMD FAIL x'; exit 1\n", encoding="utf-8")
        with self.assertRaises(D.Stop) as c:
            D.dispatch(self.root, "D-1", False)
        self.assertIn("已收回", str(c.exception.args))
        self.assertNotIn("D-1-swe-9", D.local_branches(self.root))
        self.assertFalse((self.root / "handoff/D-1-swe-9.md").exists())

    def test_auto_trial_session(self):
        self.session("D-4-swe-ommd")
        self.assertTrue(D.auto(self.root, True).startswith("OK D-1"))

    def test_conflicting_trial_is_not_brought_in(self):
        self.trial("D-1")
        (self.root / "D-1.txt").write_text("other", encoding="utf-8")
        self.git("add", "D-1.txt")
        self.git("commit", "-qm", "conflict")
        c = D.trial_commits(self.root, "D-1", D.local_branches(self.root))
        self.assertIn("衝突", D.bring_trial(self.root, self.root, "D-1", c))
        st = subprocess.run(["git", "-C", str(self.root), "status", "--porcelain"], capture_output=True, text=True, check=True, env=ENV)
        self.assertEqual(st.stdout, "")

    def test_prereq_no_lead_line(self):
        (self.root / "handoff/D-1-lead.md").write_text("背景：待 D-9 合併後再派。\n", encoding="utf-8")
        self.assertTrue(self.go("D-1").startswith("OK D-1"))

    def test_prereq_none(self):
        (self.root / "handoff/D-1-lead.md").write_text("**前置：無**。D-9 合併後再說。\n", encoding="utf-8")
        self.assertTrue(self.go("D-1").startswith("OK D-1"))

    def test_prereq_id_satisfied(self):
        (self.root / "handoff/D-1-lead.md").write_text("**前置：D-9。說明文字不解析。\n", encoding="utf-8")
        self.merged = ["D-9-swe-1"]
        self.assertTrue(self.go("D-1").startswith("OK D-1"))

    def test_prereq_id_unmet_then_skips_next(self):
        (self.root / "handoff/D-1-lead.md").write_text("**前置：D-9**。\n", encoding="utf-8")
        self.assertIn("SKIP", self.go("D-1"))          # 無已合併 PR
        self.merged = ["D-9-swe-1"]
        self.assertTrue(self.go("D-1").startswith("OK D-1"))
        self.heads = ["D-9-swe-2"]                      # 有 OPEN PR 也未滿足
        self.assertIn("SKIP", self.go("D-1"))
        self.heads = []
        self.merged = []                               # 前置再度未滿足
        self.assertTrue(self.go("next").startswith("OK D-4"))  # D-1 讓位給下一張

    def test_prereq_pr_satisfied(self):
        (self.root / "handoff/D-1-lead.md").write_text("**前置：#11**。\n", encoding="utf-8")
        real = self.saved[4]
        D.run = lambda *c, **k: (0, '{"state": "MERGED"}', "") if (c and c[0] == "gh" and len(c) > 2 and c[2] == "view") else real(*c, **k)
        self.assertTrue(self.go("D-1").startswith("OK D-1"))

    def test_prereq_pr_unmet(self):
        (self.root / "handoff/D-1-lead.md").write_text("**前置：#11**。\n", encoding="utf-8")
        real = self.saved[4]
        D.run = lambda *c, **k: (0, '{"state": "OPEN"}', "") if (c and c[0] == "gh" and len(c) > 2 and c[2] == "view") else real(*c, **k)
        self.assertIn("SKIP", self.go("D-1"))

    def test_prereq_unparseable(self):
        (self.root / "handoff/D-1-lead.md").write_text("**前置：xxx**。\n", encoding="utf-8")
        self.assertIn("SKIP", self.go("D-1"))
        (self.root / "handoff/D-1-lead.md").write_text("**前置：**。\n", encoding="utf-8")
        self.assertIn("SKIP", self.go("D-1"))


if __name__ == "__main__":
    unittest.main()
