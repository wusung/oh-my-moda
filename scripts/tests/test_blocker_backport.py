import os
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "..", "py", "blocker_backport.py")
sys.path.append(os.path.join(HERE, "..", "py"))
import blocker_backport as bb  # noqa: E402

ENV = dict(os.environ, GIT_CONFIG_GLOBAL="/dev/null", GIT_CONFIG_NOSYSTEM="1")
BR = "SA-070-backport-v0.7.0"


def git(root, *args):
    return subprocess.run(["git", "-C", root, *args], check=True, capture_output=True, text=True, env=ENV).stdout.strip()


class T(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp(prefix="blkbp-")
        r = self.root = os.path.join(self.d, "repo")
        subprocess.run(["git", "init", "-q", "-b", "main", r], check=True, env=ENV)
        git(r, "config", "user.name", "t")
        git(r, "config", "user.email", "t@example.invalid")
        git(r, "commit", "-q", "--allow-empty", "-m", "base")
        self.main = git(r, "rev-parse", "HEAD")
        git(r, "branch", BR)
        git(r, "checkout", "-q", BR)
        git(r, "commit", "-q", "--allow-empty", "-m", "revert SA-070")
        self.head = git(r, "rev-parse", "HEAD")
        git(r, "checkout", "-q", "main")
        self.hd = os.path.join(r, "handoff")
        os.makedirs(os.path.join(self.hd, "archive"))
        self.reg = os.path.join(self.d, "backports")
        self.tk = self.ticket(f"{BR}-swe-20261605.md", 1000)

    def tearDown(self):
        shutil.rmtree(self.d, ignore_errors=True)

    def ticket(self, name, mtime, sub="", body=""):
        p = os.path.join(self.hd, sub, name)
        with open(p, "w", encoding="utf-8") as fh:
            fh.write(f"**Task ID:** {name[:-3]}\n**To:** swe-1\n出版阻斷\n**Worktree:** /x/{BR}\n{body}")
        os.utime(p, (mtime, mtime))
        return p

    def register(self, *lines):
        with open(self.reg, "a", encoding="utf-8") as fh:
            for ln in lines:
                fh.write(ln + "\n")

    def done(self, path=None, since=1000):
        return bb.done(self.root, self.reg, path or self.tk, since)

    def test_branch_parse(self):
        p = self.ticket("X.md", 1000, body="also 0123456789ab-backport-v1.2.3 and xSA-070-backport-v0.7.0 SA-071-backport-v0.7.0.1")
        self.assertEqual(bb.branches_of(p), ["0123456789ab-backport-v1.2.3", BR])
        self.assertEqual(bb.branches_of(self.tk), [BR])

    def test_branch_parse_backlog_style_ids(self):
        """非數字結尾的 Task ID（task_ids.GRAMMAR；2026-12-20 OMMD-UTF8-ERROR）也認得。"""
        p = self.ticket("Y.md", 1000, body="OMMD-UTF8-ERROR-backport-v0.8.0、MAIN-CI-fail-cd682be20296-backport-v0.8.0")
        self.assertEqual(bb.branches_of(p), ["MAIN-CI-fail-cd682be20296-backport-v0.8.0", "OMMD-UTF8-ERROR-backport-v0.8.0", BR])

    def test_no_branch_not_done(self):
        p = os.path.join(self.hd, "FIX-1.md")
        with open(p, "w") as fh:
            fh.write("**To:** swe-1\nINTEGRATE-fail-abcdef1\n")
        self.assertIsNone(bb.done(self.root, self.reg, p, 0))

    def test_unregistered_not_done(self):
        self.assertIsNone(self.done())

    def test_registered_unsealed_not_done(self):
        self.register(f"{BR} SA-070 0.7.0 - {self.main} -")
        self.assertIsNone(self.done())

    def test_sealed_head_equals_tip_done(self):
        self.register(f"{BR} SA-070 0.7.0 - {self.main} -", f"{BR} SA-070 0.7.0 {self.head} {self.main} -")
        self.assertIn("已封存", self.done())

    def test_sealed_then_branch_moved_not_done(self):
        self.register(f"{BR} SA-070 0.7.0 {self.head} {self.main} -")
        git(self.root, "checkout", "-q", BR)
        git(self.root, "commit", "-q", "--allow-empty", "-m", "more")
        git(self.root, "checkout", "-q", "main")
        self.assertIsNone(self.done())

    def test_reregistered_after_seal_not_done(self):
        self.register(f"{BR} SA-070 0.7.0 {self.head} {self.main} -", f"{BR} SA-070 0.7.0 - {self.main} -")
        self.assertIsNone(self.done())

    def test_sealed_branch_deleted_uses_registered_head(self):
        self.register(f"{BR} SA-070 0.7.0 {self.head} {self.main} -")
        git(self.root, "branch", "-q", "-D", BR)
        self.assertIn("已封存", self.done())

    def test_newer_ticket_same_branch_done(self):
        self.ticket(f"{BR}-swe-20261648.md", 2000)
        self.assertIn("較新的派工單", self.done())

    def test_newer_ticket_in_archive_done(self):
        self.ticket(f"{BR}-swe-20261648.md", 2000, sub="archive")
        self.assertIn("swe-20261648", self.done())

    def test_older_ticket_or_other_branch_not_done(self):
        self.ticket(f"{BR}-swe-20261500.md", 500)
        self.ticket("SA-202-backport-v0.7.0-swe-20261700.md", 3000)
        self.assertIsNone(self.done())

    def test_cli_exit_codes(self):
        run = lambda: subprocess.run([sys.executable, "-I", SCRIPT, "--root", self.root, "--reg", self.reg,
                                      "done", self.tk, "1000"], capture_output=True, text=True, env=ENV)
        self.assertEqual(run().returncode, 1)
        self.register(f"{BR} SA-070 0.7.0 {self.head} {self.main} -")
        r = run()
        self.assertEqual(r.returncode, 0)
        self.assertIn(BR, r.stdout)

    def test_cli_default_reg_from_env(self):
        self.register(f"{BR} SA-070 0.7.0 {self.head} {self.main} -")
        r = subprocess.run([sys.executable, "-I", SCRIPT, "--root", self.root, "done", self.tk, "1000"],
                           capture_output=True, text=True, env=dict(ENV, BPREG=self.reg))
        self.assertEqual(r.returncode, 0)


if __name__ == "__main__":
    unittest.main()
