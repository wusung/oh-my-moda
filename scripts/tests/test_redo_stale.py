"""scripts/py/redo_stale.py：Redo 開工紀錄之後 PR 紀錄歸檔 → 過時（lib-roles.sh redo_handled、work_audit.py）。"""
import os
import pathlib
import subprocess
import sys
import tempfile
import time
import unittest

sys.path.append(str(pathlib.Path(__file__).resolve().parents[1] / "py"))
import redo_stale  # noqa: E402

PY = pathlib.Path(__file__).resolve().parents[1] / "py" / "redo_stale.py"


def git(root, *a, env=None):
    subprocess.run(["git", "-C", str(root), *a], check=True, capture_output=True,
                   env={**os.environ, "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1", **(env or {})})


class RedoStale(unittest.TestCase):
    def setUp(self):
        self.td = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.td.name)
        (self.root / "handoff" / "archive").mkdir(parents=True)
        self.marker = self.root / ".redo-SA-180"
        self.now = int(time.time())
        self.marker.write_text(f"{self.now - 1000}\n")

    def tearDown(self):
        self.td.cleanup()

    def arch(self, name, mtime):
        f = self.root / "handoff" / "archive" / name
        f.write_text("x\n")
        os.utime(f, (mtime, mtime))
        return f

    def run_cli(self):
        return subprocess.run([sys.executable, "-I", str(PY), "--root", str(self.root), "SA-180", str(self.marker)],
                              capture_output=True, check=False).returncode

    def test_no_archive(self):
        self.assertFalse(redo_stale.stale(self.root, "SA-180", self.marker))
        self.assertEqual(self.run_cli(), 1)

    def test_archive_newer_mtime(self):
        self.arch("SA-180-merge-platform-pr271.md", self.now)
        self.assertTrue(redo_stale.stale(self.root, "SA-180", self.marker))
        self.assertEqual(self.run_cli(), 0)

    def test_archive_older(self):
        self.arch("SA-180-merge-platform-pr186.md", self.now - 5000)
        self.assertFalse(redo_stale.stale(self.root, "SA-180", self.marker))

    def test_other_task_ignored(self):
        self.arch("SA-1800-merge-platform.md", self.now)
        self.arch("SA-18-merge-platform.md", self.now)
        self.assertFalse(redo_stale.stale(self.root, "SA-180", self.marker))

    def test_git_commit_time_when_mtime_old(self):
        """git mv 保留舊 mtime：以歸檔 commit 時間判定。"""
        git(self.root, "init", "-q", "-b", "main")
        f = self.arch("SA-180-merge-platform.md", self.now - 5000)
        git(self.root, "add", "-A")
        d = f"@{self.now} +0000"
        git(self.root, "commit", "-q", "-m", "archive",
            env={"GIT_COMMITTER_DATE": d, "GIT_AUTHOR_DATE": d, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@e",
                 "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@e"})
        os.utime(f, (self.now - 5000, self.now - 5000))
        self.assertTrue(redo_stale.stale(self.root, "SA-180", self.marker))

    def test_marker_non_numeric_uses_mtime(self):
        self.marker.write_text("garbage\n")
        os.utime(self.marker, (self.now - 1000, self.now - 1000))
        self.arch("SA-180-merge-platform.md", self.now)
        self.assertTrue(redo_stale.stale(self.root, "SA-180", self.marker))

    def test_marker_missing(self):
        self.marker.unlink()
        self.arch("SA-180-merge-platform.md", self.now)
        self.assertFalse(redo_stale.stale(self.root, "SA-180", self.marker))


if __name__ == "__main__":
    unittest.main()
