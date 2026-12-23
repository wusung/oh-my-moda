"""swe_facts.py：backport 分支不推 task_pr.py（2026-12-22 BACKPORT-pump-task-pr）。
rel-swe-20262212 在 D-100-backport-v0.10.0（worktree <root>-wt/<分支>，派工單 D-100-backport-v0.10.0-rel-swe-20262212.md，
Task ID 欄＝分支名、沒有 **Worktree:** 欄）commit 後被推「還沒開 task PR，執行 task_pr.py open」；backport 依 roles.md 只 commit＋--seal。
拋棄式 git repo；不碰 herdr、gh。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import os
import pathlib
import time
import unittest

from test_swe_facts_stage_order import Repo, age, swe_facts

BP = "D-100-backport-v0.10.0"
REL = "rel-swe-90"


class BackportNoTaskPr(Repo):
    def setUp(self):
        super().setUp()
        self.reg = pathlib.Path(self.tmp.name) / "backports"
        self._bpreg = os.environ.get("BPREG")
        os.environ["BPREG"] = str(self.reg)
        self.bwt = pathlib.Path(f"{self.root}-wt") / BP   # backport-register.sh：<root>-wt/<分支>
        self.git("worktree", "add", "-q", "-b", BP, str(self.bwt), "main")
        (self.bwt / "b.txt").write_text("b\n")
        self.git("add", "b.txt", cwd=self.bwt)
        self.git("commit", "-qm", "D-100: backport", cwd=self.bwt)
        self.btip = self.git("rev-parse", "HEAD", cwd=self.bwt)
        self.bticket = self.hd / f"{BP}-{REL}.md"
        self.bticket.write_text(f"**Task ID:** {BP}\n**Scope:** 只在 `{self.bwt}` 加 commit。\n\n## Reply\n")
        age(self.bticket, 3600)

    def tearDown(self):
        if self._bpreg is None:
            os.environ.pop("BPREG", None)
        else:
            os.environ["BPREG"] = self._bpreg
        super().tearDown()

    def facts(self, *cwds):
        return swe_facts.facts(self.ctx, REL, cwds)

    def test_commits_no_pr_is_seal_not_task_pr(self):
        for cwds in ((str(self.bwt),), ()):   # pump 傳 pane cwd；patrol／dashboard 不傳（worktree 由 <root>-wt/<Task ID> 找到，不判 start）
            st, tid, msg = self.facts(*cwds)
            self.assertEqual((st, tid), ("seal", BP), msg)
            self.assertNotIn("task_pr", msg)
            self.assertIn(f"backport-register.sh --seal {BP}", msg)
            self.assertIn("## Reply", msg)

    def test_reply_written_is_wait(self):
        self.bticket.write_text(self.bticket.read_text() + "**結果：** 完成，待 rel-triage seal\n")
        os.utime(self.bticket, (time.time() + 5, time.time() + 5))
        st, _, msg = self.facts(str(self.bwt))
        self.assertEqual(st, "wait", msg)
        self.assertNotIn("task_pr", msg)

    def test_reply_before_last_commit_still_seal(self):
        self.bticket.write_text(self.bticket.read_text() + "進度：A 完成\n")
        age(self.bticket, 3600)
        (self.bwt / "b.txt").write_text("c\n")
        self.git("commit", "-qam", "D-100: more", cwd=self.bwt)
        self.assertEqual(self.facts(str(self.bwt))[0], "seal")

    def test_sealed_is_done(self):
        self.reg.write_text(f"{BP} D-100 0.10.0 {self.btip} {'b' * 40} -\n")
        st, _, msg = self.facts(str(self.bwt))
        self.assertEqual(st, "done", msg)

    def test_dirty_backport_is_dev(self):
        (self.bwt / "b.txt").write_text("c\n")
        self.assertEqual(self.facts(str(self.bwt))[0], "dev")

    def test_normal_swe_unchanged(self):
        st, tid, msg = self.stage()   # Repo 的一般 swe：D-31-swe-83 有 commit、沒有 PR 紀錄
        self.assertEqual(st, "handoff", msg)
        self.assertIn("task_pr.py open", msg)


class BackportFromRcTag(Repo):
    """基底是 rc tag、rc 上有不在 main 的 cherry-pick（backport-register.sh base_of）；PR-606 review：0 個自有 commit 不得判 seal／wait。"""

    def setUp(self):
        super().setUp()
        self.reg = pathlib.Path(self.tmp.name) / "backports"
        self._bpreg = os.environ.get("BPREG")
        os.environ["BPREG"] = str(self.reg)
        rel = pathlib.Path(self.tmp.name) / "rel"
        self.git("worktree", "add", "-q", "-b", "release/v0.10.0", str(rel), "main")
        for i in (1, 2):   # release.sh 在 rc 上 cherry-pick 的 commit，不在 main
            (rel / "r.txt").write_text(f"{i}\n")
            self.git("add", "r.txt", cwd=rel)
            self.git("commit", "-qm", f"cherry-pick {i}", cwd=rel)
        self.git("tag", "v0.10.0-rc.2", "release/v0.10.0")
        self.bwt = pathlib.Path(f"{self.root}-wt") / BP
        self.git("worktree", "add", "-q", "-b", BP, str(self.bwt), "v0.10.0-rc.2")
        self.bticket = self.hd / f"{BP}-{REL}.md"
        self.bticket.write_text(f"**Task ID:** {BP}\n**Scope:** 只在 `{self.bwt}` 加 commit。\n\n## Reply\n")
        age(self.bticket, 600)

    def tearDown(self):
        os.environ.pop("BPREG", None) if self._bpreg is None else os.environ.update(BPREG=self._bpreg)
        super().tearDown()

    def facts(self, *cwds):
        return swe_facts.facts(self.ctx, REL, cwds)

    def test_no_own_commit_empty_reply_is_dev(self):
        st, tid, msg = self.facts(str(self.bwt))
        self.assertEqual((st, tid), ("dev", BP), msg)

    def test_no_own_commit_received_only_is_not_wait(self):
        self.bticket.write_text(self.bticket.read_text() + "**Received：** 開工\n")
        st, _, msg = self.facts(str(self.bwt))
        self.assertNotIn(st, ("seal", "wait"), msg)
        self.assertEqual(st, "dev", msg)

    def test_own_commit_is_seal(self):
        (self.bwt / "b.txt").write_text("b\n")
        self.git("add", "b.txt", cwd=self.bwt)
        self.git("commit", "-qm", "D-100: backport", cwd=self.bwt)
        self.assertEqual(self.facts(str(self.bwt))[0], "seal")


if __name__ == "__main__":
    unittest.main()
