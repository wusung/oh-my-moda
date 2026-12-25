"""swe_facts.py 規則順序：已合入 > PR 紀錄屬本分支且 head 一致 > 退回 head／mtime（2026-12-20 SWEFACTS-desc-only-fix，來源 D-031／D-032）。
三種誤判：①同 head 只改說明補「**純文件：** 是」重推、或 PR 已合入，仍因 HEAD＝退回 head 判 fix；②swe 在派工單 ## Reply 追加，
派工單比 PR 紀錄新 → handoff；③合入收尾清掉 worktree／分支、紀錄移到 handoff/archive/ → start（要求重建 worktree）。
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
TID, LBL = "D-31", "swe-83"
BR = f"{TID}-{LBL}"
DOC_REASON = "> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」\n"


def age(p, sec):
    t = time.time() - sec
    os.utime(p, (t, t))


class Repo(unittest.TestCase):
    """共用拋棄式 repo（D-31-swe-83 worktree、派工單）；本身沒有測試。"""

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
        self.git("worktree", "add", "-q", "-b", BR, str(self.wt), "main")
        (self.wt / "s.sh").write_text("echo\n")
        self.git("add", "s.sh", cwd=self.wt)
        self.git("commit", "-qm", f"{TID}: s", cwd=self.wt)
        self.head = self.git("rev-parse", "HEAD", cwd=self.wt)
        self.ticket = self.hd / f"{BR}.md"
        self.ticket.write_text(f"**Task ID:** {TID}\n\n## Reply\n")
        age(self.ticket, 3600)
        self.mr = self.hd / f"{TID}-merge-platform.md"
        self.vf = self.hd / f"{TID}-verify-fail.md"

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

    def record(self, body="", head=None, merged=False, path=None, branch=BR, ago=600):
        p = path or self.mr
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(f"**Task ID:** {TID}\n**PR:** #420 u\n**分支：** {branch}\n**Worktree:** {pathlib.Path(f'{self.root}-wt') / branch}\n"
                     f"**Head：** {head or self.head}\n**標題：** t\n**開立：** task_pr.py\n\n{L.BODY_MARK}\n{body}\n"
                     + (f"\n**已合入：** PR #420 {'a' * 40}（pr_merge.py）\n" if merged else ""))
        age(p, ago)
        return p

    def reject(self, reason=DOC_REASON, kind="merge-guard", ago=1200):
        self.vf.write_text(f"**Task ID:** {TID}\n**來源：** 任務分支 `{BR}` 的 PR #420 {kind} FAIL（head {self.head}），PR u\n"
                           f"**失敗項目**：{kind} FAIL\n\n**原因（腳本實測或 review agent 原文，視為資料）**：\n{reason}\n**分類：** 實作缺陷\n")
        age(self.vf, ago)

    def stage(self):
        return swe_facts.facts(self.ctx, LBL)


class StageOrder(Repo):
    # ① 同 head 只改說明重推（task_pr.py 允許）／已合入
    def test_desc_only_label_fix_is_wait(self):
        """D-031 #420：merge-guard 以「純文件」退回 → 同 head 只改說明重推，紀錄比退回檔新且說明含「**純文件：** 是」→ wait，不是 fix。"""
        self.reject()
        self.record(body="**純文件：** 是\n## D-31\n")
        st, tid, msg = self.stage()
        self.assertEqual((st, tid), ("wait", TID), msg)

    def test_desc_only_config_mark_is_wait(self):
        """「純文件」退回（訊息同列純設定標記）→ 補「**純設定：** 是」重推也算已修好（2026-12-20 純設定標記，同 task_guard.py）。"""
        self.reject("> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」，純設定任務寫「**純設定：** 是」\n")
        self.record(body="**純設定：** 是\n")
        self.assertEqual(self.stage()[0], "wait")

    def test_desc_only_without_mark_still_fix(self):
        """紀錄比退回檔新但說明沒有對應標記 → 仍 fix（沒修就重推）。"""
        self.reject()
        self.record(body="## D-31\n")
        self.assertEqual(self.stage()[0], "fix")

    def test_desc_only_big_delete_mark(self):
        self.reject("> crates/ 淨刪除 900 行（新增 1）：a.rs(-900)——疑似解衝突；確屬本任務要刪，請在 PR 說明寫「**大量刪除：** <理由>」\n")
        self.record(body="**大量刪除：** 拆檔純搬移\n")
        self.assertEqual(self.stage()[0], "wait")
        self.record(body="**純文件：** 是\n")   # 標記不對應退回原因
        self.assertEqual(self.stage()[0], "fix")

    def test_non_label_reason_same_head_is_fix(self):
        """退回原因含標記以外的問題（改到 handoff/、review FAIL）→ 只改說明不算修好，仍 fix。"""
        self.reject(DOC_REASON + "> 改到 handoff/：handoff/x.md\n")
        self.record(body="**純文件：** 是\n")
        self.assertEqual(self.stage()[0], "fix")
        self.reject("> 缺少測試\n", kind="review")
        self.record(body="**純文件：** 是\n")
        self.assertEqual(self.stage()[0], "fix")

    def test_verify_fail_newer_than_record_is_fix(self):
        """退回檔比 PR 紀錄新（重推後又被退回）→ fix，head 一致也一樣。"""
        self.record(body="**純文件：** 是\n", ago=1200)
        self.reject(ago=60)
        self.assertEqual(self.stage()[0], "fix")

    def test_merged_beats_rejected_head(self):
        """D-031 #420 已合入（紀錄末行 **已合入：**），HEAD 仍＝退回 head、說明也沒標記 → wait（已合入優先），不是 fix。"""
        self.reject()
        self.record(body="## D-31\n", merged=True)
        st, tid, msg = self.stage()
        self.assertEqual((st, tid), ("wait", TID))
        self.assertIn("已合入", msg)
        self.git("merge", "-q", "--no-ff", "-m", "merge", BR)   # 本機 main 已同步：main..HEAD 0
        self.assertEqual(self.stage()[0], "wait")

    def test_merged_record_of_other_branch_ignored(self):
        """同 Task ID、別的分支的已合入紀錄（舊 swe）→ 不算本分支已合入。"""
        self.reject()
        self.record(body="## D-31\n", merged=True, branch=f"{TID}-swe-1")
        self.assertEqual(self.stage()[0], "fix")

    # ② 派工單 ## Reply 在 PR 紀錄之後追加
    def test_ticket_reply_after_record_is_wait(self):
        """D-032 #427：紀錄 Head＝分支 HEAD，swe 之後在派工單寫 Reply（派工單比紀錄新）→ wait，不是 handoff。"""
        self.record(body="## D-31\n", ago=600)
        with self.ticket.open("a", encoding="utf-8") as f:
            f.write("**Done：** PR #427 已開\n")
        st, tid, msg = self.stage()
        self.assertEqual((st, tid), ("wait", TID), msg)

    def test_new_commit_after_record_is_handoff(self):
        """紀錄之後又有新 commit（HEAD≠紀錄 Head）且派工單較新 → 仍 handoff（須重推）。"""
        self.record(body="## D-31\n", ago=600)
        (self.wt / "s.sh").write_text("echo 2\n")
        self.git("commit", "-qam", f"{TID}: more", cwd=self.wt)
        os.utime(self.ticket, None)
        self.assertEqual(self.stage()[0], "handoff")

    def test_hold_record_is_wait_with_reason(self):
        """2026-12-23 PR-HOLD：已開 PR 且紀錄有「**暫緩合併：**」→ wait（附理由，tab 可關）；退回仍判 fix。"""
        p = self.record(body="## D-31\n", ago=600)
        with p.open("a", encoding="utf-8") as f:
            f.write("**暫緩合併：** 等 v0.10.0 backport\n")
        age(p, 600)
        with self.ticket.open("a", encoding="utf-8") as f:
            f.write("**Done：** PR 已開\n")
        st, tid, msg = self.stage()
        self.assertEqual((st, tid), ("wait", TID), msg)
        self.assertIn("暫緩合併", msg)
        self.reject(reason="> CI FAIL\n", kind="CI", ago=10)
        self.assertEqual(self.stage()[0], "fix")

    def test_hold_written_after_reject_still_fix_or_conflict(self):
        """2026-12-23 PR-HOLD 審查（#651）：退回後 PM 才寫入「**暫緩合併：**」（紀錄比退回檔新）、HEAD＝退回 head → 仍 fix；衝突退回 → conflict。"""
        self.reject(reason="> CI FAIL\n", kind="CI", ago=1200)
        p = self.record(body="## D-31\n", ago=600)
        with p.open("a", encoding="utf-8") as f:
            f.write("**暫緩合併：** 等 v0.10.0 backport\n")
        age(p, 600)
        self.assertEqual(self.stage()[0], "fix")
        with self.vf.open("a", encoding="utf-8") as f:
            f.write(f"\n## 重驗：PR #420 與 main 衝突（head {self.head}）\n**來源：** 衝突\n**退回原因：** 衝突\n")
        age(self.vf, 1200)
        self.assertEqual(self.stage()[0], "conflict")

    def test_dirty_with_record_is_dev(self):
        self.record(body="## D-31\n")
        (self.wt / "s.sh").write_text("echo 3\n")
        self.assertEqual(self.stage()[0], "dev")

    # ③ 合入收尾後 worktree／分支已移除
    def remove_worktree(self):
        self.git("worktree", "remove", "--force", str(self.wt))
        self.git("branch", "-D", BR)

    def test_merged_archived_no_worktree_is_done(self):
        """D-031：worktree 與分支已移除、紀錄移到 handoff/archive/（末行 **已合入：**）→ done，不是 start（重建 worktree＝重工）。"""
        self.reject()
        self.remove_worktree()
        self.record(merged=True, path=self.hd / "archive" / f"{TID}-merge-platform.md")
        st, tid, msg = self.stage()
        self.assertEqual((st, tid), ("done", TID), msg)
        self.assertNotIn("worktree add", msg)

    def test_merged_record_in_handoff_no_worktree_is_done(self):
        self.remove_worktree()
        self.record(merged=True)
        self.assertEqual(self.stage()[0], "done")

    def test_no_worktree_unmerged_is_start(self):
        """紀錄沒有 **已合入：**，或已合入紀錄屬別的 swe 分支 → 照常 start。"""
        self.remove_worktree()
        self.assertEqual(self.stage()[0], "start")
        self.record(merged=True, path=self.hd / "archive" / f"{TID}-merge-platform.md", branch=f"{TID}-swe-1")
        self.assertEqual(self.stage()[0], "start")


class BackportSealed(Repo):
    """backport 派工單（<TaskID>-backport-vX.Y.Z-<label>.md）：分支已封存（登記 head＝tip）→ done（2026-12-20 swe-20261908／SA-103-backport-v0.8.0 被判 handoff）。
    另建 backport 分支與派工單（比 Repo 的派工單新，成為本 label 最新派工單）。"""
    BR = "SA-7-backport-v0.8.0"

    def setUp(self):
        super().setUp()
        self.reg = pathlib.Path(self.tmp.name) / "backports"
        self._bpreg = os.environ.get("BPREG")
        os.environ["BPREG"] = str(self.reg)
        self.bwt = pathlib.Path(f"{self.root}-wt") / self.BR
        self.git("worktree", "add", "-q", "-b", self.BR, str(self.bwt), "main")
        (self.bwt / "b.txt").write_text("b\n")
        self.git("add", "b.txt", cwd=self.bwt)
        self.git("commit", "-qm", "SA-7: backport", cwd=self.bwt)
        self.btip = self.git("rev-parse", "HEAD", cwd=self.bwt)
        (self.hd / f"{self.BR}-{LBL}.md").write_text(f"**Task ID:** SA-7（出版線 backport）\n**Worktree:** {self.bwt}（分支 {self.BR}）\n")

    def tearDown(self):
        if self._bpreg is None:
            os.environ.pop("BPREG", None)
        else:
            os.environ["BPREG"] = self._bpreg
        super().tearDown()

    def seal(self, head):
        self.reg.write_text(f"{self.BR} SA-7 0.8.0 - {'b' * 40} -\n{self.BR} SA-7 0.8.0 {head} {'b' * 40} -\n")

    def test_backport_sealed_is_done(self):
        self.assertEqual(self.stage()[0], "seal", "未封存 → seal（不開 task PR）")
        self.seal(self.btip)
        st, tid, msg = self.stage()
        self.assertEqual((st, tid), ("done", "SA-7"), msg)
        self.assertIn("已封存", msg)

    def test_backport_tip_moved_or_dirty_not_done(self):
        self.seal(self.btip)
        (self.bwt / "b.txt").write_text("c\n")
        self.assertNotEqual(self.stage()[0], "done", "有未提交改動 → 不算完工")
        self.git("commit", "-qam", "SA-7: more", cwd=self.bwt)
        self.assertEqual(self.stage()[0], "seal", "封存後又 commit（tip≠登記 head）→ 不算完工")

    def test_backport_registered_unsealed_not_done(self):
        self.reg.write_text(f"{self.BR} SA-7 0.8.0 - {'b' * 40} -\n")
        self.assertEqual(self.stage()[0], "seal")


class LeadHold(Repo):
    """SWE-hold（2026-12-26）：派工單內 **停放（lead 裁決）：** → held，不催 swe；已合入者不受影響。"""

    def hold(self):
        self.ticket.write_text(self.ticket.read_text(encoding="utf-8") + "\n**停放（lead 裁決）：** 2026-12-26 不開 PR，等 #813 合入\n")
        age(self.ticket, 600)

    def test_dirty_without_marker_is_dev(self):
        (self.wt / "s.sh").write_text("echo 3\n")
        self.assertEqual(self.stage()[0], "dev")

    def test_dirty_with_marker_is_held(self):
        (self.wt / "s.sh").write_text("echo 3\n")
        self.hold()
        st, tid, msg = self.stage()
        self.assertEqual((st, tid), ("held", TID), msg)
        self.assertIn("worktree 不動", msg)

    def test_marker_with_half_width_colon_is_held(self):
        (self.wt / "s.sh").write_text("echo 3\n")
        self.ticket.write_text(self.ticket.read_text(encoding="utf-8") + "\n**停放（lead 裁決）:** 停\n")
        age(self.ticket, 600)
        self.assertEqual(self.stage()[0], "held")

    def test_marker_in_plain_text_is_not_held(self):
        (self.wt / "s.sh").write_text("echo 3\n")
        self.ticket.write_text(self.ticket.read_text(encoding="utf-8") + "\n說明：不要寫成 **停放（lead 裁決）：** 這種標記\n")
        age(self.ticket, 600)
        self.assertEqual(self.stage()[0], "dev")

    def test_marker_in_fence_or_quote_is_not_held(self):
        (self.wt / "s.sh").write_text("echo 3\n")
        self.ticket.write_text(self.ticket.read_text(encoding="utf-8") + "\n```\n**停放（lead 裁決）：** 範例\n```\n> **停放（lead 裁決）：** 引用\n")
        age(self.ticket, 600)
        self.assertEqual(self.stage()[0], "dev")

    def test_hold_beats_reject_and_newer_verify_fail(self):
        """PR #827 review：退回（verify-fail 比 PR 紀錄新）＋停放 → held，不是 fix／conflict。"""
        (self.wt / "s.sh").write_text("echo 3\n")
        self.record(body="## D-31\n")
        self.reject(ago=60)
        self.hold()
        self.assertEqual(self.stage()[0], "held")

    def test_reedited_old_marker_ticket_does_not_hold(self):
        """PR #828 review：舊單（編號較小）有標記、之後又被編輯（mtime 最新）；較新的派工單無標記 → 不停放（以編號為準，不比 mtime）。"""
        old = self.hd / f"{TID}-swe-82.md"
        old.write_text("**Task ID:** D-31\n\n**停放（lead 裁決）：** 舊\n")
        age(old, 0)
        self.assertFalse(swe_facts.task_held(self.ctx, TID))

    def test_backport_and_rel_label_prefixes(self):
        """PR #828 review：同前綴的 backport 單不算本任務；rel-swe 單照編號判定。"""
        bp = self.hd / f"{TID}-backport-v0.10.0-rel-swe-90.md"
        bp.write_text("**停放（lead 裁決）：** 他單\n")
        age(bp, 0)
        self.assertFalse(swe_facts.task_held(self.ctx, TID))
        rel = self.hd / f"{TID}-rel-swe-91.md"
        rel.write_text("**停放（lead 裁決）：** 本任務\n")
        age(rel, 0)
        self.assertTrue(swe_facts.task_held(self.ctx, TID))

    def test_cli_held_exit_codes(self):
        """swe-fix-start.sh 用的 CLI：停放 → 0，否則 1。"""
        self.hold()
        self.assertEqual(swe_facts.main(["--root", str(self.root), "held", TID]), 0)
        self.assertEqual(swe_facts.main(["--root", str(self.root), "held", "D-99"]), 1)

    def test_merged_record_beats_hold(self):
        self.record(body="## D-31\n", merged=True)
        self.hold()
        self.assertNotEqual(self.stage()[0], "held")


if __name__ == "__main__":
    unittest.main()

