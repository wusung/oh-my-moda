"""swe_facts.py「待拆除」：沒有派工單、分支 0 commit、工作樹乾淨、任務已有合入 main 的 PR → done（推進器規則 2 關 tab），不催「尚無 commit」。
起因（2026-12-22 SWE-SLOT-D-067）：swe-20262175 的 D-067 已由 PR #585（別的 swe 分支）合入，分支完全在 main 裡、無派工單，
推進器一直催 commit 並佔 swe 名額。剛開工（無已合入 PR）與 Redo（有派工單、有舊的已合入 PR）仍照常催。
拋棄式 git repo＋<root>-wt/<分支> worktree；不碰 herdr、gh。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import os
import pathlib
import subprocess
import sys
import tempfile
import time
import unittest
from unittest import mock

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import pr_lib as L  # noqa: E402
import swe_facts  # noqa: E402

ENV = {"GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1", "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
       "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid"}
TID, LBL, OLD = "D-67", "swe-75", "swe-68"
BR = f"{TID}-{LBL}"


class Teardown(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name).resolve() / "repo"
        self.root.mkdir()
        self._env = {k: os.environ.get(k) for k in ENV}
        os.environ.update(ENV)
        L._CACHE.clear()
        self.git("init", "-q", "-b", "main")
        (self.root / "f").write_text("x\n")
        self.git("add", "f")
        self.git("commit", "-qm", "base")
        self.ctx = L.Ctx(self.root)
        self.hd = self.ctx.handoff
        self.hd.mkdir()
        self.wt = pathlib.Path(f"{self.root}-wt") / BR
        self.git("worktree", "add", "-q", "-b", BR, str(self.wt), "main")   # 從 main 開、0 commit、乾淨
        self.age_wt(3600)   # worktree 建立已超過寬限 SWE_TEARDOWN_GRACE（預設 900 秒）
        self.mr = self.hd / f"{TID}-merge-platform.md"

    def tearDown(self):
        for k, v in self._env.items():
            if v is None:
                os.environ.pop(k, None)
            else:
                os.environ[k] = v
        L._CACHE.clear()
        self.tmp.cleanup()

    def git(self, *a, cwd=None):
        return subprocess.run(["git", "-C", str(cwd or self.root), *a], capture_output=True, text=True, check=True).stdout.strip()

    def age_wt(self, sec):
        """worktree 建立時間＝<wt>/.git 的 mtime（swe_facts 寬限起算點）。"""
        t = time.time() - sec
        os.utime(self.wt / ".git", (t, t))

    def merged_record(self, path=None):
        """別的 swe 分支（D-67-swe-68）開的 PR 已合入（pr_merge.py 追加「**已合入：**」）。"""
        p = path or self.mr
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(f"**Task ID:** {TID}\n**PR:** #585 u\n**分支：** {TID}-{OLD}\n**Worktree:** {self.root}-wt/{TID}-{OLD}\n"
                     f"**Head：** {'b' * 40}\n**標題：** t\n\n{L.BODY_MARK}\nx\n\n**已合入：** PR #585 {'c' * 40}（pr_merge.py）\n")
        os.utime(p, (1, 1))   # 固定早於 HEAD commit 時間：避免 handed()（紀錄 mtime > commit 秒）隨時鐘跨秒變動

    def stage(self):
        return swe_facts.facts(self.ctx, LBL)

    # (a) D-067 情境
    def test_no_ticket_merged_record_is_teardown(self):
        self.merged_record()
        st, tid, msg = self.stage()
        self.assertEqual((st, tid), ("done", TID), msg)
        self.assertIn("待拆除", msg)
        self.assertNotIn("尚無 commit", msg)

    def test_no_ticket_archived_record_is_teardown(self):
        """PR 紀錄已封存到 handoff/archive/ 也算。"""
        self.merged_record(self.hd / "archive" / f"{TID}-merge-platform.md")
        self.assertEqual(self.stage()[0], "done")

    def test_no_ticket_main_merge_commit_is_teardown(self):
        """沒有 PR 紀錄，但 main 有 GitHub 合併 commit「Merge pull request #N from <owner>/<TID>-…」→ 待拆除。"""
        self.git("checkout", "-q", "-b", "side")
        self.git("commit", "-q", "--allow-empty", "-m", "side")
        self.git("checkout", "-q", "main")
        self.git("merge", "-q", "--no-ff", "side", "-m", f"Merge pull request #585 from o/{TID}-{OLD}")
        self.git("merge", "-q", "--ff-only", "main", cwd=self.wt)   # 分支跟上 main，仍 0 個領先 commit
        st, _, msg = self.stage()
        self.assertEqual(st, "done", msg)
        self.assertIn("main 合併 commit", msg)

    def test_no_ticket_untracked_file_still_dev(self):
        """有未追蹤檔（新檔也算在開發）→ 不拆除，照常 dev。"""
        self.merged_record()
        (self.wt / "new.rs").write_text("x\n")
        self.assertEqual(self.stage()[0], "dev")

    # 寬限：lead 先建 worktree／tab 再寫派工單的空窗（PR #602 review）
    def test_within_grace_is_dev(self):
        """剛建 worktree、還沒有派工單、任務有舊的已合入 PR → 寬限內仍 dev，不關 tab。"""
        self.merged_record()
        self.age_wt(60)
        st, _, msg = self.stage()
        self.assertEqual(st, "dev", msg)
        self.assertIn("尚無 commit", msg)

    def test_after_grace_is_teardown(self):
        self.merged_record()
        self.age_wt(60)
        with mock.patch.dict(os.environ, {"SWE_TEARDOWN_GRACE": "30"}):
            self.assertEqual(self.stage()[0], "done")
        self.age_wt(901)
        self.assertEqual(self.stage()[0], "done")

    def test_git_failure_not_teardown(self):
        """git rev-list 或 status 失敗／逾時 → 不判 done（失敗會被當成 0 commit／乾淨）。"""
        self.merged_record()
        real = swe_facts.L.run
        for sub, extra in (("rev-list", None), ("status", "--porcelain")):
            def fake(cmd, *a, sub=sub, extra=extra, **k):
                if sub in cmd and (extra is None or cmd[-1] == extra):
                    return 124, "", "逾時"
                return real(cmd, *a, **k)
            with self.subTest(sub=sub), mock.patch.object(swe_facts.L, "run", fake):
                self.assertNotEqual(self.stage()[0], "done")

    # (b) 剛開工：沒有已合入的 PR → 照常催
    def test_fresh_no_merged_pr_is_dev(self):
        st, _, msg = self.stage()
        self.assertEqual(st, "dev", msg)
        self.assertIn("尚無 commit", msg)

    def test_fresh_unmerged_record_is_dev(self):
        """有別的分支的 PR 紀錄但未合入 → 仍 dev。"""
        self.mr.write_text(f"**Task ID:** {TID}\n**分支：** {TID}-{OLD}\n**Head：** {'b' * 40}\n")
        os.utime(self.mr, (1, 1))   # 固定早於 HEAD commit 時間（同上）
        self.assertEqual(self.stage()[0], "dev")

    # (c) Redo：有派工單、有舊的已合入 PR → 照常催
    def test_redo_with_ticket_and_old_merged_pr_is_dev(self):
        self.merged_record()
        t = self.hd / f"{BR}.md"
        t.write_text(f"**Task ID:** {TID}\n**Worktree:** {self.wt}\n\n## Reply\n")
        os.utime(self.mr, (1, 1))   # 舊的已合入 PR 紀錄早於派工
        st, _, msg = self.stage()
        self.assertEqual(st, "dev", msg)
        self.assertIn("尚無 commit", msg)


if __name__ == "__main__":
    unittest.main()
