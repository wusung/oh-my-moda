"""scripts/py/merge_record.py：PR 紀錄已合入 → merge_facts done；已合入或早於改 Redo 的紀錄不算處理 Redo（lib-roles.sh redo_handled）。

情境取自 2026-12-20 SA-096（PR #409：紀錄有「已合入」行、紀錄上的 worktree 已移除、另有 Redo worktree）與
SA-104（PR #411：紀錄 Head 已在 main）。暫存 git repo，commit 時間以 GIT_COMMITTER_DATE 固定。
"""
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
PY = os.path.join(HERE, "..", "py", "merge_record.py")
sys.path.append(os.path.join(HERE, "..", "py"))
import merge_record as mr  # noqa: E402

BL = "oh-my-moda/docs/requirements/backlog.md"
T0 = 1_800_000_000


def table(rows, note=""):
    return "| ID | Title | Status | Notes |\n|---|---|---|---|\n" + "".join(f"| {i} | t | {s} | {note} |\n" for i, s in rows.items())


class MergeRecord(unittest.TestCase):
    def setUp(self):
        self.t = tempfile.mkdtemp(prefix="merge-record-test.")
        self.addCleanup(shutil.rmtree, self.t)
        self.root = os.path.join(self.t, "repo")
        os.makedirs(os.path.join(self.root, os.path.dirname(BL)))
        os.makedirs(os.path.join(self.root, "handoff"))
        self.rows = {"SA-096": "Deployed", "SA-104": "Deployed"}
        self.git(T0 - 1000, "init", "-q", "-b", "main")
        self.commit_backlog(T0 - 900, "init")

    def git(self, when, *args):
        env = {"PATH": os.environ.get("PATH", "/usr/bin:/bin"), "HOME": self.t, "GIT_CONFIG_GLOBAL": os.devnull,
               "GIT_CONFIG_NOSYSTEM": "1", "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
               "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid",
               "GIT_AUTHOR_DATE": f"@{when} +0000", "GIT_COMMITTER_DATE": f"@{when} +0000"}
        return subprocess.run(["git", "-C", self.root, *args], check=True, capture_output=True, text=True,
                              timeout=30, env=env).stdout.strip()

    def commit_backlog(self, when, msg, note=""):
        with open(os.path.join(self.root, BL), "w", encoding="utf-8") as f:
            f.write(table(self.rows, note))
        self.git(when, "add", BL)
        self.git(when, "commit", "-qm", msg)

    def setst(self, when, task, st):
        self.rows[task] = st
        self.commit_backlog(when, f"Accept {task}: {st}")

    def task_branch(self, when, task, merge=True):
        """task 分支一個 commit；merge=True 以 --no-ff merge commit 合入 main（同 gh pr merge）。回傳 head sha。"""
        self.git(when, "checkout", "-qb", f"{task}-swe-1")
        with open(os.path.join(self.root, f"{task}.txt"), "w", encoding="utf-8") as f:
            f.write(task)
        self.git(when, "add", f"{task}.txt")
        self.git(when, "commit", "-qm", f"{task}: work")
        head = self.git(when, "rev-parse", "HEAD")
        self.git(when, "checkout", "-q", "main")
        if merge:
            self.git(when + 1, "merge", "-q", "--no-ff", "-m", f"Merge pull request from {task}-swe-1", f"{task}-swe-1")
        return head

    def record(self, task, head, mtime, merged_line=None):
        p = os.path.join(self.root, "handoff", f"{task}-merge-platform.md")
        with open(p, "w", encoding="utf-8") as f:
            f.write(f"**Task ID:** {task}\n**PR:** #1\n**分支：** {task}-swe-1\n"
                    f"**Worktree:** /nonexistent/{task}-swe-1\n**Head：** {head}\n\n<!-- task_pr.py：以下為 PR 說明 -->\n本文\n")
            if merged_line:
                f.write(f"\n**已合入：** {merged_line}（pr_merge.py）\n")
        os.utime(p, (mtime, mtime))
        return p

    def cli(self, *args):
        return subprocess.run([sys.executable, "-I", PY, "--root", self.root, *args],
                              capture_output=True, text=True, check=False, timeout=60)

    # ── SA-096：紀錄有「已合入」行（PR merge commit 不在本機 main 也算）──
    def test_sa096_merged_line(self):
        head = "5fc378c17443a9b06f36eaabf34a36d9ee7556aa"   # 本機沒有此 commit：只靠已合入行
        rec = self.record("SA-096", head, T0 - 500, "PR #409 7004b91b41a5ed0d72d319f025b59b6d83e5f4d0")
        self.setst(T0, "SA-096", "Redo")
        ok, why = mr.merged(self.root, rec)
        self.assertTrue(ok)
        self.assertIn("PR #409", why)
        self.assertFalse(mr.handles_redo(self.root, "SA-096", rec, BL)[0])
        r = self.cli("merged", rec)
        self.assertEqual(r.returncode, 0)
        self.assertIn("已合入", r.stdout)
        self.assertEqual(self.cli("--backlog", BL, "handles-redo", "SA-096", rec).returncode, 1)

    # ── SA-104：紀錄沒有已合入行，但 Head 已是 main 祖先 ──
    def test_sa104_head_in_main(self):
        head = self.task_branch(T0 - 600, "SA-104")
        rec = self.record("SA-104", head, T0 - 500)
        self.setst(T0, "SA-104", "Redo")
        ok, why = mr.merged(self.root, rec)
        self.assertTrue(ok)
        self.assertIn(head[:12], why)
        self.assertFalse(mr.handles_redo(self.root, "SA-104", rec, BL)[0])
        self.assertEqual(self.cli("merged", rec).returncode, 0)

    def test_pending_not_merged(self):
        head = self.task_branch(T0 - 600, "SA-104", merge=False)
        rec = self.record("SA-104", head, T0 - 500)
        self.assertEqual(mr.merged(self.root, rec), (False, ""))
        self.assertEqual(self.cli("merged", rec).returncode, 1)

    def test_verify_fail_newer_skips_head_rule(self):
        head = self.task_branch(T0 - 600, "SA-104")
        rec = self.record("SA-104", head, T0 - 500)
        vf = os.path.join(self.root, "handoff", "SA-104-verify-fail.md")
        with open(vf, "w", encoding="utf-8") as f:
            f.write("fail\n")
        os.utime(vf, (T0 - 100, T0 - 100))
        self.assertFalse(mr.merged(self.root, rec)[0])

    # ── 未合入紀錄 vs 改 Redo 時間 ──
    def test_pending_older_than_redo_not_handled(self):
        head = self.task_branch(T0 - 600, "SA-096", merge=False)
        rec = self.record("SA-096", head, T0 - 500)
        self.setst(T0, "SA-096", "Redo")
        self.assertEqual(mr.redo_time(self.root, "SA-096", BL), T0)
        ok, why = mr.handles_redo(self.root, "SA-096", rec, BL)
        self.assertFalse(ok)
        self.assertIn("早於", why)
        self.assertEqual(self.cli("--backlog", BL, "handles-redo", "SA-096", rec).returncode, 1)

    def test_pending_newer_than_redo_handled(self):
        self.setst(T0, "SA-096", "Redo")
        head = self.task_branch(T0 + 100, "SA-096", merge=False)
        rec = self.record("SA-096", head, T0 + 200)
        self.assertTrue(mr.handles_redo(self.root, "SA-096", rec, BL)[0])
        self.assertEqual(self.cli("--backlog", BL, "handles-redo", "SA-096", rec).returncode, 0)

    def test_redo_time_is_first_change_not_note_edit(self):
        """改成 Redo 之後只改備註的 commit 不算新的 Redo 時間（promote_gate.verdicts 規則）。"""
        self.setst(T0, "SA-096", "Redo")
        self.commit_backlog(T0 + 500, "touch notes", "備註")
        self.assertEqual(mr.redo_time(self.root, "SA-096", BL), T0)

    def test_redo_uncommitted_uses_backlog_mtime(self):
        head = self.task_branch(T0 - 600, "SA-096", merge=False)
        rec = self.record("SA-096", head, T0 - 500)
        self.rows["SA-096"] = "Redo"
        p = os.path.join(self.root, BL)
        with open(p, "w", encoding="utf-8") as f:
            f.write(table(self.rows))
        os.utime(p, (T0, T0))
        self.assertEqual(mr.redo_time(self.root, "SA-096", BL), T0)
        self.assertFalse(mr.handles_redo(self.root, "SA-096", rec, BL)[0])

    def test_not_redo_no_time_filter(self):
        head = self.task_branch(T0 - 600, "SA-096", merge=False)
        rec = self.record("SA-096", head, T0 - 500)
        self.assertIsNone(mr.redo_time(self.root, "SA-096", BL))
        self.assertTrue(mr.handles_redo(self.root, "SA-096", rec, BL)[0])

    def test_missing_record(self):
        missing = os.path.join(self.root, "handoff", "SA-999-merge-platform.md")
        self.assertEqual(mr.merged(self.root, missing), (False, ""))
        self.assertFalse(mr.handles_redo(self.root, "SA-999", missing, BL)[0])


    # ── PR-HOLD 審查（2026-12-23 #651）：退回後才寫入／移除「**暫緩合併：**」行，紀錄比 verify-fail 新仍待修 ──
    def test_refail_same_head_after_hold_edit(self):
        head = self.task_branch(T0, "SA-201", merge=False)
        vf = os.path.join(self.root, "handoff", "SA-201-verify-fail.md")
        with open(vf, "w", encoding="utf-8") as f:
            f.write(f"**Task ID:** SA-201\n**來源：** 任務分支 `SA-201-swe-1` 的 PR #1 CI FAIL（head {head}）\n> CI FAIL\n")
        os.utime(vf, (T0 + 10, T0 + 10))
        rec = self.record("SA-201", head, T0 + 20)   # 紀錄較新（PM 在退回後才加暫緩行）
        with open(rec, "a", encoding="utf-8") as f:
            f.write("**暫緩合併：** 等 v0.10.0 backport\n")
        os.utime(rec, (T0 + 20, T0 + 20))
        self.assertTrue(mr.refail(rec))
        self.assertEqual(self.cli("refail", rec).returncode, 0)
        self.assertFalse(mr.merged(self.root, rec)[0])
        rec = self.record("SA-201", "1" * 40, T0 + 30)   # 修正後重推：Head 已換 → 不再補判 fail
        self.assertFalse(mr.refail(rec))
        self.assertEqual(self.cli("refail", rec).returncode, 1)

    def test_refail_without_verify_fail(self):
        rec = self.record("SA-202", "2" * 40, T0)
        self.assertFalse(mr.refail(rec))

if __name__ == "__main__":
    unittest.main()
