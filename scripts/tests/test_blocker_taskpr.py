import os
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "..", "py", "blocker_taskpr.py")
sys.path.append(os.path.join(HERE, "..", "py"))
import blocker_taskpr as bt  # noqa: E402

ENV = dict(os.environ, GIT_CONFIG_GLOBAL="/dev/null", GIT_CONFIG_NOSYSTEM="1")
BR = "D-056-swe-20261928"


def git(root, *args):
    return subprocess.run(["git", "-C", root, *args], check=True, capture_output=True, text=True, env=ENV).stdout.strip()


class T(unittest.TestCase):
    """2026-12-20 D-056：派工單 D-056-swe-20261928.md，PR 紀錄 D-056-merge-platform.md（task_pr.py 以 Task ID 命名）。"""

    def setUp(self):
        self.d = tempfile.mkdtemp(prefix="blktpr-")
        r = self.root = os.path.join(self.d, "repo")
        subprocess.run(["git", "init", "-q", "-b", "main", r], check=True, env=ENV)
        git(r, "config", "user.name", "t")
        git(r, "config", "user.email", "t@example.invalid")
        git(r, "commit", "-q", "--allow-empty", "-m", "base")
        git(r, "branch", BR)
        git(r, "checkout", "-q", BR)
        git(r, "commit", "-q", "--allow-empty", "-m", "D-056: fix")
        self.head = git(r, "rev-parse", "HEAD")
        git(r, "checkout", "-q", "main")
        self.hd = os.path.join(r, "handoff")
        os.makedirs(os.path.join(self.hd, "archive"))
        self.wt = os.path.join(self.d, "wt", BR)
        self.tk = os.path.join(self.hd, f"{BR}.md")
        self.write(self.tk, f"**Task ID:** D-056\n**From:** lead\n**To:** swe-20261928\n"
                            f"**Worktree:** {self.wt}（分支 {BR}，從 main 開）\n出版阻斷\n**Reply:**\n")

    def tearDown(self):
        shutil.rmtree(self.d, ignore_errors=True)

    def write(self, p, body):
        with open(p, "w", encoding="utf-8") as fh:
            fh.write(body)
        return p

    def record(self, branch, wt, head, sub=""):
        return self.write(os.path.join(self.hd, sub, "D-056-merge-platform.md"),
                          f"**Task ID:** D-056\n**PR:** #468\n**分支：** {branch}\n**Worktree:** {wt}\n**Head：** {head}\n")

    def done(self, since=0):
        return bt.done(self.root, self.tk, since)

    def test_d056_branch_record_closed(self):
        self.record(BR, self.wt, self.head)
        self.assertIn("屬本單", self.done() or "")

    def test_no_record_idle(self):
        self.assertIsNone(self.done())

    def test_other_branch_record_idle(self):
        self.record("D-056-swe-1", os.path.join(self.d, "wt", "D-056-swe-1"), "0" * 40)
        self.assertIsNone(self.done())

    def test_worktree_only_match(self):
        self.record("renamed-branch", self.wt + "/oh-my-moda", "0" * 40)
        self.assertIsNotNone(self.done())

    def test_head_reachable_from_branch(self):
        self.record("other", "/elsewhere", self.head)
        self.assertIn("Head", self.done() or "")

    def test_head_already_in_main_before_ticket_idle(self):
        base = git(self.root, "rev-parse", "main")
        git(self.root, "commit", "-q", "--allow-empty", "-m", "later")
        self.record("other", "/elsewhere", base)
        self.assertIsNone(self.done(since=2**31 - 1))

    def test_archived_record(self):
        self.record(BR, self.wt, self.head, sub="archive")
        self.assertIsNotNone(self.done())

    def test_prefix_tid_record_not_counted(self):
        self.write(os.path.join(self.hd, "D-0561-merge-platform.md"), f"**分支：** {BR}\n")
        self.assertIsNone(self.done())

    def test_cli_exit_codes(self):
        run = lambda: subprocess.run([sys.executable, "-I", SCRIPT, "--root", self.root, "done", self.tk, "0"],
                                     capture_output=True, text=True, env=ENV).returncode
        self.assertEqual(run(), 1)
        self.record(BR, self.wt, self.head)
        self.assertEqual(run(), 0)


if __name__ == "__main__":
    unittest.main()
