"""swe_facts.py 的 pane cwd 退路（2026-12-12：swe-1352 在 SA-016-swe-1092 worktree 閒置，label 對不上任何單據 → unknown、推進器規則 2 沒關 tab）。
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

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import pr_lib as L  # noqa: E402
import swe_facts  # noqa: E402

ENV = {"GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1", "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
       "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid"}


class CwdFallback(unittest.TestCase):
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
        self.ctx.handoff.mkdir()
        # SA-16 的 worktree 由舊 swe-1092 開；目前在裡面工作的 tab 叫 swe-1352（沒有 *-swe-1352.md 派工單）
        self.wt = pathlib.Path(f"{self.root}-wt") / "SA-16-swe-1092"
        self.git("worktree", "add", "-q", "-b", "SA-16-swe-1092", str(self.wt), "main")
        (self.wt / "oh-my-moda").mkdir()
        (self.wt / "oh-my-moda" / "a.rs").write_text("a\n")
        self.git("add", "-A", cwd=self.wt)
        self.git("commit", "-qm", "SA-16: a", cwd=self.wt)
        self.cwd = str(self.wt / "oh-my-moda")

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

    def record(self, branch, wt):
        p = self.ctx.handoff / "SA-16-merge-platform.md"
        p.write_text(f"**Task ID:** SA-16\n**PR:** #34 u\n**分支：** {branch}\n**Worktree:** {wt}\n")
        old = time.time() - 3600   # PR 紀錄比分支最新 commit 舊（swe 推 PR 後又 commit 同步紀錄）
        os.utime(p, (old, old))
        return p

    def test_decide_when_ticket_asks_lead_and_no_commit(self):
        """2026-12-14 swe-20261316／SA-216：派工單 ## Reply 寫「請 Lead 裁決」「無額外變更」、分支 0 commit → decide（不再催 swe 改程式碼）。"""
        wt = pathlib.Path(f"{self.root}-wt") / "SA-17-swe-9"
        self.git("worktree", "add", "-q", "-b", "SA-17-swe-9", str(wt), "main")
        h = self.ctx.handoff / "SA-17-swe-9.md"
        h.write_text("**Task ID:** SA-17\n**Notes:** 若無變更請回報\n\n## Reply\n")
        self.assertEqual(swe_facts.facts(self.ctx, "swe-9")[0], "dev", "Reply 區沒有結論 → 仍是 dev（Notes 裡的字不算）")
        h.write_text("**Task ID:** SA-17\n\n## Reply\n### 結論（請 Lead 裁決）\n已在 main 完整實作，本分支無額外變更。\n")
        st, tid, msg = swe_facts.facts(self.ctx, "swe-9")
        self.assertEqual((st, tid), ("decide", "SA-17"))
        self.assertIn("交 lead 結案或重派", msg)
        (wt / "g").write_text("y\n")
        self.git("add", "g", cwd=wt)
        self.git("commit", "-qm", "SA-17: g", cwd=wt)
        self.assertEqual(swe_facts.facts(self.ctx, "swe-9")[0], "handoff", "有 commit → 照常 handoff，不是 decide")

    def test_lease_expired_no_commit_decide(self):
        """租約（SWE_LEASE）：派工單超過租約、0 commit、乾淨、Reply 沒有 DECIDE_RE 字樣 → decide（2026-12-16 swe-20261448 回「事實不變」佔名額 16 小時）。"""
        wt = pathlib.Path(f"{self.root}-wt") / "SA-18-swe-9"
        self.git("worktree", "add", "-q", "-b", "SA-18-swe-9", str(wt), "main")
        h = self.ctx.handoff / "SA-18-swe-9.md"
        h.write_text("**Task ID:** SA-18\n\n## Reply\n事實不變\n")
        self.assertEqual(swe_facts.facts(self.ctx, "swe-9")[0], "dev", "租約內 → dev")
        old = time.time() - 6000
        os.utime(h, (old, old))
        st, tid, msg = swe_facts.facts(self.ctx, "swe-9")
        self.assertEqual((st, tid), ("decide", "SA-18"))
        self.assertIn("租約到期", msg)
        (wt / "d").write_text("x\n")
        self.assertEqual(swe_facts.facts(self.ctx, "swe-9")[0], "dev", "有未提交改動 → 仍在開發，不收回")

    def test_same_head_as_rejected_is_fix(self):
        """2026-12-16 #184：PR 紀錄比派工單新，但分支 HEAD＝退回檔最後一段的 head（沒改就重推）→ fix，不是 wait（不關 tab）。"""
        wt = pathlib.Path(f"{self.root}-wt") / "SA-19-swe-9"
        self.git("worktree", "add", "-q", "-b", "SA-19-swe-9", str(wt), "main")
        (wt / "g").write_text("g\n")
        self.git("add", "g", cwd=wt)
        self.git("commit", "-qm", "SA-19: g", cwd=wt)
        head = self.git("rev-parse", "HEAD", cwd=wt)
        old = time.time() - 600
        vf = self.ctx.handoff / "SA-19-verify-fail.md"
        vf.write_text(f"## 重驗：PR #9 merge-guard FAIL（head {head}）\n> x\n")
        h = self.ctx.handoff / "SA-19-swe-9.md"
        h.write_text("**Task ID:** SA-19\n")
        for f in (vf, h):
            os.utime(f, (old, old))
        (self.ctx.handoff / "SA-19-merge-platform.md").write_text(f"**Task ID:** SA-19\n**PR:** #9 u\n**分支：** SA-19-swe-9\n**Worktree:** {wt}\n")
        st, tid, msg = swe_facts.facts(self.ctx, "swe-9")
        self.assertEqual((st, tid), ("fix", "SA-19"))
        self.assertIn("相同", msg)
        (wt / "g").write_text("h\n")
        self.git("commit", "-qam", "SA-19: fix", cwd=wt)
        self.assertEqual(swe_facts.facts(self.ctx, "swe-9")[0], "wait", "修正後重推 → wait")

    def test_prep_branch_not_nudged(self):
        """2026-12-23 REGRESS-verdict-gate 第 9 點：派工單指定的 worktree 在 prep/*（出版準備分支）且有 commit → prep，不催 task_pr.py open。"""
        wt = pathlib.Path(f"{self.root}-wt") / "D-165-v0.8.0-prep"
        self.git("worktree", "add", "-q", "-b", "prep/D-165-v0.8.0", str(wt), "main")
        (wt / "p").write_text("p\n")
        self.git("add", "p", cwd=wt)
        self.git("commit", "-qm", "D-165: p", cwd=wt)
        (self.ctx.handoff / "D-165-swe-9.md").write_text("**Task ID:** D-165\n**分支：** prep/D-165-v0.8.0\n")
        st, tid, msg = swe_facts.facts(self.ctx, "swe-9")
        self.assertEqual((st, tid), ("prep", "D-165"))
        self.assertIn("出版準備分支 prep/D-165-v0.8.0", msg)
        self.assertNotIn("task_pr.py open", msg)

    def test_prep_branch_done_exit(self):
        """PR-664 review：prep/* 無未提交改動且派工單 ## Reply 在最後一個 commit 之後寫過 → wait（hook／規則 2 可關 tab 釋放名額）；
        Reply 早於 commit 或有未提交改動 → 仍 prep。"""
        wt = pathlib.Path(f"{self.root}-wt") / "D-166-v0.8.0-prep"
        self.git("worktree", "add", "-q", "-b", "prep/D-166-v0.8.0", str(wt), "main")
        (wt / "p").write_text("p\n")
        self.git("add", "p", cwd=wt)
        self.git("commit", "-qm", "D-166: p", cwd=wt)
        h = self.ctx.handoff / "D-166-swe-9.md"
        h.write_text("**Task ID:** D-166\n**分支：** prep/D-166-v0.8.0\n\n## Reply\n")
        st, _, msg = swe_facts.facts(self.ctx, "swe-9")
        self.assertEqual(st, "prep", "Reply 空白 → prep")
        self.assertIn("## Reply", msg)
        h.write_text(h.read_text() + "完成：commit abc，驗收輸出 ok\n")
        old = time.time() - 7200
        os.utime(h, (old, old))
        self.assertEqual(swe_facts.facts(self.ctx, "swe-9")[0], "prep", "Reply 早於最後 commit → prep")
        os.utime(h, None)
        st, tid, msg = swe_facts.facts(self.ctx, "swe-9")
        self.assertEqual((st, tid), ("wait", "D-166"))
        self.assertNotIn("task_pr.py open", msg)
        (wt / "p").write_text("dirty\n")
        self.assertEqual(swe_facts.facts(self.ctx, "swe-9")[0], "prep", "有未提交改動 → prep")
        (wt / "p").write_text("p\n")
        os.utime(h, None)
        self.assertEqual(swe_facts.facts(self.ctx, "swe-9")[0], "wait")
        (wt / "new.txt").write_text("forgot git add\n")
        self.assertEqual(swe_facts.facts(self.ctx, "swe-9")[0], "prep", "未追蹤檔（忘了 git add）→ prep")

    def test_prep_branch_zero_own_commits_not_wait(self):
        """PR-664 review 第 2 輪：prep/* 從 rc tag 開（tag 上有不在 main 的 cherry-pick，main..HEAD > 0）、0 個自有 commit、工作樹乾淨、
        派工單 ## Reply 已寫收單／請裁決 → 仍 prep（不得判 wait 關 tab）；之後 commit 一個自有 commit 並寫 Reply → wait。"""
        line = pathlib.Path(f"{self.root}-wt") / "rel-line"
        self.git("worktree", "add", "-q", "-b", "rel-line", str(line), "main")
        (line / "cp").write_text("cherry-picked onto rc\n")
        self.git("add", "cp", cwd=line)
        self.git("commit", "-qm", "cherry-pick X", cwd=line)
        self.git("tag", "v0.8.0-rc.3", "rel-line")
        self.git("worktree", "remove", "--force", str(line))
        self.git("branch", "-D", "rel-line")
        wt = pathlib.Path(f"{self.root}-wt") / "D-167-v0.8.0-prep"
        self.git("worktree", "add", "-q", "-b", "prep/D-167-v0.8.0", str(wt), "v0.8.0-rc.3")
        h = self.ctx.handoff / "D-167-swe-9.md"
        h.write_text("**Task ID:** D-167\n**分支：** prep/D-167-v0.8.0\n\n## Reply\n收單；請派工者裁決基底\n")
        st, tid, msg = swe_facts.facts(self.ctx, "swe-9")
        self.assertEqual((st, tid), ("prep", "D-167"), msg)
        self.assertIn("尚無自有 commit", msg)
        self.assertNotIn("已 commit", msg)
        (wt / "fix").write_text("fix\n")
        self.git("add", "fix", cwd=wt)
        self.git("commit", "-qm", "D-167: fix", cwd=wt)
        old = time.time() - 7200
        os.utime(h, (old, old))
        self.assertEqual(swe_facts.facts(self.ctx, "swe-9")[0], "prep", "Reply 早於自有 commit → prep")
        os.utime(h, None)
        st, _, msg = swe_facts.facts(self.ctx, "swe-9")
        self.assertEqual(st, "wait", msg)
        self.assertIn("1 個自有 commit", msg)

    def test_prep_own_git_failure_is_none(self):
        """prep_own：git 失敗（非 repo）→ None，prep_stage 視同 0 個自有 commit、不判 wait。"""
        self.assertIsNone(swe_facts.prep_own(str(pathlib.Path(self.tmp.name) / "nope")))

    def test_no_cwd_still_unknown(self):
        st, tid, msg = swe_facts.facts(self.ctx, "swe-1352")
        self.assertEqual((st, tid), ("unknown", "?"))
        self.assertIn("pane cwd", msg)

    def test_cwd_outside_worktrees_unknown(self):
        self.assertEqual(swe_facts.facts(self.ctx, "swe-1352", (str(self.root), "/tmp"))[0], "unknown")

    def test_cwd_with_own_pr_record_is_wait(self):
        """PR 紀錄指向 cwd 所在分支 → wait（規則 2 關 tab），即使紀錄比分支最新 commit 舊。"""
        self.record("SA-16-swe-1092", self.wt)
        st, tid, msg = swe_facts.facts(self.ctx, "swe-1352", ("", self.cwd))
        self.assertEqual((st, tid), ("wait", "SA-16"))
        self.assertIn("SA-16-merge-platform.md", msg)

    def test_cwd_record_matches_by_branch_only(self):
        self.record("SA-16-swe-1092", "/elsewhere/SA-16-swe-1092")
        self.assertEqual(swe_facts.facts(self.ctx, "swe-1352", (self.cwd,))[0], "wait")

    def test_cwd_without_pr_nudges_task_pr(self):
        """沒有 PR 紀錄 → handoff：提示本人以 task_pr.py 開 PR。"""
        st, tid, msg = swe_facts.facts(self.ctx, "swe-1352", (self.cwd,))
        self.assertEqual((st, tid), ("handoff", "SA-16"))
        self.assertIn("task_pr.py open SA-16", msg)
        self.assertIn(str(self.wt), msg)

    def test_cwd_other_branch_record_not_wait(self):
        """PR 紀錄屬同 Task ID 的別的分支（且比較新）→ 不得當成本分支已開 PR。"""
        p = self.record("SA-16-swe-2000", "/elsewhere/SA-16-swe-2000")
        os.utime(p, None)
        self.assertEqual(swe_facts.facts(self.ctx, "swe-1352", (self.cwd,))[0], "handoff")

    def test_cli_positional_cwds(self):
        self.record("SA-16-swe-1092", self.wt)
        o = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "swe_facts.py"), "--root", str(self.root), "swe-1352", "", self.cwd],
                           capture_output=True, text=True, check=True).stdout
        self.assertTrue(o.startswith("wait\tSA-16\t"), o)


if __name__ == "__main__":
    unittest.main()


class LongTaskId(CwdFallback):
    """Task ID 含 -swe-（SA-206-swe-ommd-task-mismatch-defect）：派工單、worktree、cwd 都要認出完整 ID（2026-12-13 swe-20261291）。"""
    TID = "SA-26-swe-ommd-mismatch"

    def setUp(self):
        super().setUp()
        self.lwt = pathlib.Path(f"{self.root}-wt") / f"{self.TID}-swe-7"
        self.git("worktree", "add", "-q", "-b", f"{self.TID}-swe-7", str(self.lwt), "main")
        (self.lwt / "oh-my-moda").mkdir()

    def test_ticket_task_id_field_full(self):
        (self.ctx.handoff / f"{self.TID}-swe-7.md").write_text(f"**Task ID:** {self.TID}\n")
        st, tid, _ = swe_facts.facts(self.ctx, "swe-7")
        self.assertEqual(tid, self.TID)
        self.assertNotEqual(st, "unknown")

    def test_ticket_task_id_field_branch_name(self):
        (self.ctx.handoff / f"{self.TID}-swe-7.md").write_text(f"**Task ID:** {self.TID}-swe-7\n")
        self.assertEqual(swe_facts.facts(self.ctx, "swe-7")[1], self.TID)

    def test_worktree_without_ticket(self):
        st, tid, msg = swe_facts.facts(self.ctx, "swe-7")
        self.assertEqual(tid, self.TID)
        self.assertIn("由 worktree", msg)

    def test_cwd_fallback(self):
        st, tid, _ = swe_facts.facts(self.ctx, "swe-99", (str(self.lwt / "oh-my-moda"),))
        self.assertEqual(tid, self.TID)
