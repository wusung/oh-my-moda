"""scripts/py/path_log_cache.py：增量結果須與重跑完整 `git log main --format='%H %ct' -- <路徑>` 逐字相同（PUMP-perf 2026-12-24）。

情境：main 線性前進（改到／沒改到該檔）、merge 只走第一親代（分支沒動該檔）、merge 對第一親代改到該檔（分支帶入、衝突解決）、
main 被改寫（舊 commit 不在第一親代鏈上）、刪檔、ref 不存在。每一步都比對三者：完整 git log、帶快取的結果、快取檔重讀後的結果。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

sys.path.append(str(pathlib.Path(__file__).resolve().parents[1] / "py"))
import path_log_cache as P  # noqa: E402
import pr_lib as L  # noqa: E402

T0 = 1797000000
FMT = "%H %ct"
PATHS = ("docs/acceptance/A.md", "oh-my-moda/docs/acceptance/A.md")


class PathLogCacheTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name) / "repo"
        self.root.mkdir()
        self.cache = str(pathlib.Path(self.tmp.name) / "cache.json")
        self.t = T0
        self.git("init", "-q", "-b", "main")
        self.commit({"README": "x\n"}, "init")
        self.ctx = L.Ctx(self.root)
        self.calls = 0

    def tearDown(self):
        self.tmp.cleanup()

    def git(self, *a):
        self.t += 10
        d = f"@{self.t} +0800"
        e = {**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@t", "GIT_COMMITTER_NAME": "t",
             "GIT_COMMITTER_EMAIL": "t@t", "GIT_AUTHOR_DATE": d, "GIT_COMMITTER_DATE": d}
        return subprocess.run(["git", "-C", str(self.root), *a], check=True, capture_output=True, text=True, env=e).stdout

    def commit(self, files, msg):
        for rel, text in files.items():
            p = self.root / rel
            if text is None:
                p.unlink()
                continue
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(text, encoding="utf-8")
        self.git("add", "-A")
        self.git("commit", "-q", "--allow-empty", "-m", msg)

    def counting_git(self, *a, **k):
        if a and a[0] == "log" and "--first-parent" not in a:
            self.calls += 1
        return self.ctx.git(*a, **k)

    def check(self, paths=PATHS, expect_full=None):
        """完整 git log 與快取結果相同；expect_full＝True／False 時另核對是否重跑了完整 log。"""
        want = self.ctx.git("log", "main", f"--format={FMT}", "--", *paths)
        c = P.PathLogCache(self.counting_git, self.cache)
        before = self.calls
        got = c.log("main", FMT, paths)
        c.save()
        self.assertEqual(got[0], want[0])
        self.assertEqual(got[1], want[1])
        if expect_full is not None:
            self.assertEqual(self.calls > before, expect_full)
        return got[1]

    def test_linear(self):
        self.check(expect_full=True)                                   # 沒有快取
        self.commit({"docs/acceptance/A.md": "1\n"}, "acc A")
        self.check(expect_full=False)                                  # 線性前進、改到該檔 → 增量
        self.commit({"handoff/x.md": "h\n"}, "handoff")
        self.commit({"oh-my-moda/docs/acceptance/A.md": "2\n"}, "acc A rs")
        self.assertEqual(len(self.check(expect_full=False).splitlines()), 2)
        self.check(expect_full=False)                                  # 沒有新 commit
        self.commit({"docs/acceptance/A.md": None}, "rm A")            # 刪檔也算改到
        self.assertEqual(len(self.check(expect_full=False).splitlines()), 3)

    def test_merge_first_parent_only(self):
        self.commit({"docs/acceptance/A.md": "1\n"}, "acc A")
        self.check()
        self.git("checkout", "-q", "-b", "feat")
        self.commit({"src/f.rs": "f\n"}, "feat")
        self.git("checkout", "-q", "main")
        self.commit({"docs/acceptance/A.md": "2\n"}, "acc A 2")
        self.git("merge", "-q", "--no-ff", "-m", "Merge pull request #1 from o/feat", "feat")
        self.check(expect_full=False)                                  # merge 對第一親代沒改到 A → 增量

    def test_merge_touching_path_recomputes(self):
        self.commit({"docs/acceptance/A.md": "1\n"}, "acc A")
        self.check()
        self.git("checkout", "-q", "-b", "SA-1-swe-1")
        self.commit({"docs/acceptance/A.md": "branch\n"}, "branch edits A")
        self.git("checkout", "-q", "main")
        self.commit({"README": "y\n"}, "main side")
        self.git("merge", "-q", "--no-ff", "-m", "Merge pull request #2 from o/SA-1-swe-1", "SA-1-swe-1")
        self.check(expect_full=True)                                   # 分支帶入 A → 重跑
        self.check(expect_full=False)
        self.check(paths=("docs/acceptance/B.md",), expect_full=True)  # 新路徑組
        self.commit({"README": "z\n"}, "after")
        self.check(paths=("docs/acceptance/B.md",), expect_full=False)

    def test_rewritten_main_invalidates(self):
        self.commit({"docs/acceptance/A.md": "1\n"}, "acc A")
        self.commit({"docs/acceptance/A.md": "2\n"}, "acc A 2")
        self.check()
        self.git("reset", "-q", "--hard", "HEAD~1")
        self.commit({"README": "other\n"}, "rewrite")
        self.check(expect_full=True)

    def test_unsupported_format_and_missing_ref(self):
        self.commit({"docs/acceptance/A.md": "1\n"}, "acc A")
        c = P.PathLogCache(self.ctx.git, self.cache)
        self.assertEqual(c.log("main", "%H %s", PATHS)[1], self.ctx.git("log", "main", "--format=%H %s", "--", *PATHS)[1])
        self.assertNotEqual(c.log("nope", FMT, PATHS)[0], 0)
        c.save()
        c = P.PathLogCache(self.ctx.git, self.cache)
        self.commit({"docs/acceptance/A.md": "2\n"}, "acc A 2")
        self.assertEqual(c.log("main", "%H %s", PATHS)[1], self.ctx.git("log", "main", "--format=%H %s", "--", *PATHS)[1])

    def test_corrupt_cache_file(self):
        pathlib.Path(self.cache).write_text("{not json", encoding="utf-8")
        self.check(expect_full=True)


if __name__ == "__main__":
    unittest.main()
