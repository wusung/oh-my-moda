"""scripts/py/commit_graph.py：沒有 commit-graph／沒有 Bloom／過期 → 寫入含 Bloom 的 graph；未到期 → 略過（PUMP-perf 2026-12-24）。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import os
import pathlib
import subprocess
import sys
import tempfile
import time
import unittest

sys.path.append(str(pathlib.Path(__file__).resolve().parents[1] / "py"))
import commit_graph as C  # noqa: E402


class CommitGraph(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name)
        e = {**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@t", "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@t"}
        self.g = lambda *a: subprocess.run(["git", "-C", str(self.root), *a], check=True, capture_output=True, env=e)  # noqa: E731
        self.g("init", "-q", "-b", "main")
        (self.root / "a").write_text("1\n", encoding="utf-8")
        self.g("add", "-A")
        self.g("commit", "-q", "-m", "init")
        self.graph = self.root / ".git" / "objects" / "info" / "commit-graph"

    def tearDown(self):
        self.tmp.cleanup()

    def test_write_skip_and_rewrite_without_bloom(self):
        self.assertFalse(self.graph.exists())
        self.assertTrue(C.run(str(self.root), 3600).startswith("COMMIT-GRAPH WRITE "))
        self.assertTrue(C.has_bloom(self.graph))
        self.assertIn("[pump] COMMIT-GRAPH WRITE", (self.root / "docs" / "coordination" / "patrol.log").read_text(encoding="utf-8"))
        self.assertEqual(C.run(str(self.root), 3600), "COMMIT-GRAPH SKIP 未到期")
        self.assertTrue(C.run(str(self.root), 3600, now=time.time() + 7200).startswith("COMMIT-GRAPH WRITE "))   # 過期
        self.g("commit-graph", "write", "--reachable", "--no-changed-paths")                               # gc 式重寫、沒有 Bloom
        self.assertFalse(C.has_bloom(self.graph))
        self.assertEqual(C.need(str(self.graph), 3600, time.time()), "commit-graph 沒有 Bloom filter")
        self.assertTrue(C.run(str(self.root), 3600).startswith("COMMIT-GRAPH WRITE "))
        self.assertTrue(C.has_bloom(self.graph))

    def test_not_a_repo(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertTrue(C.run(d, 3600).startswith("COMMIT-GRAPH FAIL"))
        self.assertFalse(C.has_bloom(self.root / "nope"))


if __name__ == "__main__":
    unittest.main()
