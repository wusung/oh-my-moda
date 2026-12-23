"""archive_commit.py（RELEASE-archive-commit）：出版 PASS 後只提交 RELEASE-fail 單的歸檔搬移。

AC1 無殘留；AC2 不帶入他人 staged／未提交改動（且他人的 staged 仍維持 staged）；AC3 index.lock 被占用 → exit 0、印 FAIL 行、lock 不刪。
"""
import os
import shutil
import subprocess
import sys
import tempfile
import time
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "..", "py", "archive_commit.py")
ENV = dict(os.environ, GIT_CONFIG_GLOBAL="/dev/null", GIT_CONFIG_NOSYSTEM="1")


def git(root, *args):
    return subprocess.run(["git", "-C", root, *args], check=True, capture_output=True, text=True, env=ENV).stdout


def write(root, rel, text):
    p = os.path.join(root, rel)
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w") as f:
        f.write(text)


class T(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp(prefix="archcommit-")
        r = self.root = os.path.join(self.d, "repo")
        subprocess.run(["git", "init", "-q", "-b", "main", r], check=True, env=ENV)
        git(r, "config", "user.name", "t")
        git(r, "config", "user.email", "t@example.invalid")
        write(r, "handoff/RELEASE-fail-v0.2.0-rc.1-triage.md", "rc1\n")
        write(r, "handoff/other.md", "o\n")
        write(r, "src.txt", "s\n")
        git(r, "add", "-A")
        git(r, "commit", "-q", "-m", "base")

    def tearDown(self):
        shutil.rmtree(self.d, ignore_errors=True)

    def release_mv(self):
        """模擬 release.sh 第 694 行：rc.1（已追蹤）與 rc.2（未追蹤）都追加結案行後搬到 archive/。"""
        r = self.root
        write(r, "handoff/RELEASE-fail-v0.2.0-rc.2-triage.md", "rc2\n")
        os.makedirs(os.path.join(r, "handoff/archive"), exist_ok=True)
        for n in ("rc.1", "rc.2"):
            src = os.path.join(r, f"handoff/RELEASE-fail-v0.2.0-{n}-triage.md")
            with open(src, "a") as f:
                f.write("（結案歸檔）\n")
            shutil.move(src, os.path.join(r, "handoff/archive"))

    def run_script(self, *extra):
        p = subprocess.run([sys.executable, "-I", SCRIPT, "--root", self.root, "--ver", "0.2.0", "--rc", "0.2.0-rc.3",
                            "--tries", "2", "--delay", "0.05", *extra], capture_output=True, text=True, env=ENV)
        return p.returncode, p.stdout.strip()

    def status(self, *paths):
        return git(self.root, "status", "--porcelain", "-uall", "--", *paths)

    def test_ac1_no_residue_one_commit(self):
        self.release_mv()
        head0 = git(self.root, "rev-parse", "HEAD").strip()
        rc, out = self.run_script()
        self.assertEqual(rc, 0)
        self.assertRegex(out, r"^ARCHIVE COMMIT [0-9a-f]+ 3 個路徑$")
        self.assertEqual(self.status("handoff/"), "")
        self.assertEqual(git(self.root, "rev-list", "--count", f"{head0}..HEAD").strip(), "1")
        files = git(self.root, "show", "--name-status", "--format=%s", "HEAD").split("\n")
        self.assertEqual(files[0], "release: v0.2.0-rc.3 PASS，RELEASE-fail 單歸檔（3 個路徑）")
        self.assertIn("D\thandoff/RELEASE-fail-v0.2.0-rc.1-triage.md", files)
        self.assertIn("A\thandoff/archive/RELEASE-fail-v0.2.0-rc.1-triage.md", files)
        self.assertIn("A\thandoff/archive/RELEASE-fail-v0.2.0-rc.2-triage.md", files)

    def test_nothing_to_commit_silent(self):
        head0 = git(self.root, "rev-parse", "HEAD").strip()
        self.assertEqual(self.run_script(), (0, ""))
        self.assertEqual(git(self.root, "rev-parse", "HEAD").strip(), head0)

    def test_ac2_other_changes_not_included(self):
        r = self.root
        write(r, "src.txt", "staged by someone\n")
        git(r, "add", "src.txt")
        write(r, "handoff/other.md", "unstaged edit\n")
        write(r, "handoff/new-untracked.md", "u\n")
        write(r, "handoff/RELEASE-fail-v0.3.0-rc.1-triage.md", "other line\n")
        self.release_mv()
        rc, out = self.run_script()
        self.assertEqual(rc, 0)
        self.assertTrue(out.startswith("ARCHIVE COMMIT "), out)
        names = set(git(r, "show", "--name-only", "--format=", "HEAD").split())
        self.assertEqual(names, {"handoff/RELEASE-fail-v0.2.0-rc.1-triage.md",
                                 "handoff/archive/RELEASE-fail-v0.2.0-rc.1-triage.md",
                                 "handoff/archive/RELEASE-fail-v0.2.0-rc.2-triage.md"})
        self.assertEqual(git(r, "diff", "--cached", "--name-only").split(), ["src.txt"])  # 他人的 staged 仍 staged
        self.assertEqual(git(r, "show", ":src.txt"), "staged by someone\n")
        st = self.status()
        self.assertIn("M  src.txt", st)
        self.assertIn(" M handoff/other.md", st)
        self.assertIn("?? handoff/new-untracked.md", st)
        self.assertIn("?? handoff/RELEASE-fail-v0.3.0-rc.1-triage.md", st)
        self.assertNotIn("v0.2.0", st)

    def test_ac3_lock_busy_fail_logged_exit0(self):
        self.release_mv()
        lock = os.path.join(self.root, ".git", "index.lock")
        open(lock, "w").close()
        head0 = git(self.root, "rev-parse", "HEAD").strip()
        rc, out = self.run_script()
        self.assertEqual(rc, 0)
        self.assertTrue(out.startswith("ARCHIVE COMMIT FAIL index.lock 被占用"), out)
        self.assertIn("出版不受影響", out)
        self.assertTrue(os.path.exists(lock))  # 不刪 lock
        self.assertEqual(git(self.root, "rev-parse", "HEAD").strip(), head0)
        os.remove(lock)
        rc, out = self.run_script()  # lock 釋放後重跑即可提交
        self.assertRegex(out, r"^ARCHIVE COMMIT [0-9a-f]+ 3 個路徑$")

    def test_lock_released_during_retry(self):
        self.release_mv()
        lock = os.path.join(self.root, ".git", "index.lock")
        open(lock, "w").close()
        p = subprocess.Popen([sys.executable, "-I", SCRIPT, "--root", self.root, "--ver", "0.2.0", "--rc", "0.2.0-rc.3",
                              "--tries", "40", "--delay", "0.05"], stdout=subprocess.PIPE, text=True, env=ENV)
        time.sleep(0.3)
        os.remove(lock)
        out, _ = p.communicate(timeout=30)
        self.assertEqual(p.returncode, 0)
        self.assertRegex(out.strip(), r"^ARCHIVE COMMIT [0-9a-f]+ 3 個路徑$")

    def test_commit_error_unstages_and_exit0(self):
        self.release_mv()
        hook = os.path.join(self.root, ".git", "hooks", "pre-commit")
        with open(hook, "w") as f:
            f.write("#!/bin/sh\necho blocked >&2\nexit 1\n")
        os.chmod(hook, 0o755)
        rc, out = self.run_script()
        self.assertEqual(rc, 0)
        self.assertTrue(out.startswith("ARCHIVE COMMIT FAIL git commit："), out)
        self.assertEqual(git(self.root, "diff", "--cached", "--name-only"), "")  # 已取消本次 staging

    def test_bad_version(self):
        p = subprocess.run([sys.executable, "-I", SCRIPT, "--root", self.root, "--ver", "x;y", "--rc", "r"],
                           capture_output=True, text=True, env=ENV)
        self.assertEqual(p.returncode, 0)
        self.assertTrue(p.stdout.startswith("ARCHIVE COMMIT FAIL 版號不合法"))


if __name__ == "__main__":
    unittest.main()
