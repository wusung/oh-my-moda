"""scripts/py/shared_recheck.py 的 unittest（2026-12-19 PR #384：多分支共同失敗 WAIT 中 main 已修好，head 不變就永遠 WAIT）。
暫存的真 git repo（origin 為本機 bare repo）；gh（run created_at）與 push-remote.sh 一律 mock（不連網、不推送）。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

sys.path.append(str(pathlib.Path(__file__).resolve().parents[1] / "py"))
import pr_lib as L  # noqa: E402
import shared_recheck as S  # noqa: E402

REAL_RUN = L.run
NOW = 4_000_000_000
PAST = {"created_at": "2001-01-01T00:00:00Z"}     # 失敗 run 早於 main 的 merge commit
FUTURE = {"created_at": "2099-01-01T00:00:00Z"}   # 之後 main 沒有新 merge commit


def git(cwd, *a, env=None):
    return subprocess.run(["git", "-C", str(cwd), *a], check=True, capture_output=True, text=True,
                          env={**os.environ, **(env or {})}).stdout.strip()


class Recheck(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        t = pathlib.Path(self.tmp.name)
        self.origin, self.root = t / "origin.git", t / "repo"
        subprocess.run(["git", "init", "-q", "--bare", "-b", "main", str(self.origin)], check=True)
        subprocess.run(["git", "clone", "-q", str(self.origin), str(self.root)], check=True, capture_output=True)
        for k, v in (("user.name", "t"), ("user.email", "t@t")):
            git(self.root, "config", k, v)
        self.commit("a.txt", "base\n", "base")
        git(self.root, "push", "-q", "origin", "HEAD:main")
        git(self.root, "checkout", "-q", "-b", "pr/x")
        self.commit("pr.txt", "pr\n", "PR 的改動")
        self.head = git(self.root, "rev-parse", "HEAD")
        git(self.root, "push", "-q", "origin", "pr/x")
        git(self.root, "checkout", "-q", "main")
        git(self.root, "checkout", "-q", "-b", "fix")   # main 的修正（例：PR #383）以 merge commit 合入
        self.commit("a.txt", "fixed\n", "fix")
        git(self.root, "checkout", "-q", "main")
        git(self.root, "merge", "-q", "--no-ff", "-m", "Merge pull request #383 from me/fix", "fix")
        git(self.root, "push", "-q", "origin", "main")
        git(self.root, "fetch", "-q", "origin")
        self.ctx = L.Ctx(self.root)
        self.out = f"RUN 77 commit={self.head} branch=pr/x\nFAILED cli::t\nCI NEWFAIL 1 cli::t run=77 base=1\n"

    def tearDown(self):
        self.tmp.cleanup()

    def commit(self, f, text, msg):
        (self.root / f).write_text(text)
        git(self.root, "add", f)
        git(self.root, "commit", "-q", "-m", msg)

    def go(self, created=PAST, push="PUSH OK 分支 pr/x", out=None, now=NOW, n=384):
        pushes = []

        def fake(cmd, *a, **k):
            if cmd[0] == "git":
                return REAL_RUN(cmd, *a, **k)
            pushes.append((cmd, k.get("env")))
            return (0 if push.startswith("PUSH OK") else 1), f"...\n{push}\n", ""
        with mock.patch.object(L, "run_json", return_value=created) as rj, mock.patch.object(L, "run", side_effect=fake):
            r = S.maybe(self.ctx, n, self.head, self.out if out is None else out, lambda: "me/r", now=now)
        return r, pushes, rj

    def test_main_moved_updates_and_pushes(self):
        r, pushes, rj = self.go()
        self.assertIn("已自動併 origin/main 重推", r)
        self.assertIn("Merge pull request #383", r)
        new = git(self.root, "rev-parse", "refs/heads/pr/x")
        self.assertEqual(git(self.root, "rev-list", "--parents", "-n1", new).split()[1:],
                         [self.head, git(self.root, "rev-parse", "origin/main")], "第一親代 PR head、第二親代 origin/main")
        self.assertEqual(git(self.root, "show", f"{new}:a.txt"), "fixed")
        self.assertEqual(len(pushes), 1)
        cmd, env = pushes[0]
        self.assertEqual((cmd[0], pathlib.Path(cmd[1]).name, cmd[2:]), ("bash", "push-remote.sh", ["--branch", "pr/x", "--quiet"]))
        self.assertEqual(env, {"OMMD_PR_PUSH": "1"})
        self.assertEqual(rj.call_args[0][0], ["gh", "api", "repos/me/r/actions/runs/77"])
        self.assertEqual(self.go()[:2], ("", []), "同一 head RETRY 秒內不重試")
        self.assertEqual((self.ctx.pump_dir / "run-created-77").read_text().strip(), "978307200", "created_at 永久快取")

    def test_main_not_moved_no_action(self):
        self.assertEqual(self.go(created=FUTURE)[:2], ("", []))
        self.assertEqual(git(self.root, "rev-parse", "refs/heads/pr/x"), self.head)
        self.assertEqual(self.go(created=None)[:2], ("", []), "查不到 created_at → 不動作")

    def test_skip_cases(self):
        self.assertEqual(self.go(out=self.out.replace("branch=pr/x", "branch=main"))[:2], ("", []), "非 PR 分支")
        self.assertEqual(self.go(out="CI NEWFAIL 1 cli::t run=77 base=1\n")[:2], ("", []), "沒有 RUN 行")
        git(self.root, "branch", "-f", "pr/x", "fix")
        self.assertEqual(self.go()[:2], ("", []), "本機分支不是 PR head（作者有未推的 commit）→ 不動")
        self.assertEqual(git(self.root, "rev-parse", "refs/heads/pr/x"), git(self.root, "rev-parse", "fix"))

    def test_already_contains_main(self):
        git(self.root, "branch", "-f", "pr/x", "origin/main")
        self.head = git(self.root, "rev-parse", "pr/x")
        self.out = self.out.replace(self.out.split()[2], f"commit={self.head}")
        self.assertEqual(self.go()[:2], ("", []), "PR 已含 origin/main：新 CI 會照實判定")

    def test_worktree_clean_and_dirty(self):
        wt = pathlib.Path(self.tmp.name) / "wt"
        git(self.root, "worktree", "add", "-q", str(wt), "pr/x")
        (wt / "pr.txt").write_text("改到一半\n")
        r, pushes, _ = self.go()
        self.assertEqual((r, pushes), ("", []), "worktree 有未提交改動 → 不動")
        self.assertEqual(git(wt, "rev-parse", "HEAD"), self.head)
        git(wt, "checkout", "-q", "--", "pr.txt")
        r, pushes, _ = self.go(now=NOW + S.RETRY)
        self.assertIn("已自動併", r)
        self.assertEqual(git(wt, "rev-parse", "HEAD"), git(self.root, "rev-parse", "refs/heads/pr/x"))
        self.assertEqual(git(wt, "status", "--porcelain"), "", "worktree 跟著 ff，沒有殘留差異")
        self.assertEqual((wt / "a.txt").read_text(), "fixed\n")

    def test_push_fail_retries_same_commit(self):
        r, pushes, _ = self.go(push="PUSH FAIL gitleaks 不在")
        self.assertEqual((r, len(pushes)), ("", 1))
        c = git(self.root, "rev-parse", "refs/heads/pr/x")
        self.assertEqual(self.go()[:2], ("", []), "RETRY 秒內不重推")
        r, pushes, _ = self.go(now=NOW + S.RETRY)
        self.assertIn(c[:7], r)
        self.assertEqual(len(pushes), 1)
        self.assertEqual(git(self.root, "rev-parse", "refs/heads/pr/x"), c, "只重推，不再建新的合併 commit")

    def test_conflict_no_action(self):
        git(self.root, "checkout", "-q", "pr/x")
        self.commit("a.txt", "PR 也改了\n", "conflict")
        self.head = git(self.root, "rev-parse", "HEAD")
        git(self.root, "checkout", "-q", "main")
        self.out = self.out.replace(self.out.split()[2], f"commit={self.head}")
        self.assertEqual(self.go()[:2], ("", []))
        self.assertEqual(git(self.root, "rev-parse", "refs/heads/pr/x"), self.head)
        self.assertIn("衝突", (self.root / "docs" / "coordination" / "patrol.log").read_text())


if __name__ == "__main__":
    unittest.main()
