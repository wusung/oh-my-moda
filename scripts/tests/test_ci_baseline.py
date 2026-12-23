"""scripts/py/ci_baseline.py 的 unittest（2026-12-23 PR #616／#602：main 最近 100 個 push run 內沒有 merge-base 祖先且有 build／test 結果的 run
→ ci-result.sh 每輪 CI ERROR 無基準，pr-land.sh --scan 當暫時性錯誤重試）。假 gh＝以路徑回 fixture 的函式；git 用拋棄式 repo。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.append(str(HERE.parent / "py"))
import ci_baseline as B  # noqa: E402

REPO = "me/repo"
ENV = {**os.environ, "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1"}


def jobs(build, test):
    return {"jobs": [{"name": "build-test", "steps": [{"name": "cargo build", "conclusion": build}, {"name": "cargo test", "conclusion": test}]}]}


class FakeGh:
    """runs：新到舊的 run 清單（依 per_page 分頁）；results：run id → (build, test)。記錄呼叫過的路徑。"""

    def __init__(self, runs, results, per_page):
        self.runs, self.results, self.per_page, self.calls = runs, results, per_page, []

    def __call__(self, path):
        self.calls.append(path)
        if "/jobs" in path:
            rid = int(path.split("/runs/")[1].split("/")[0])
            return jobs(*self.results.get(rid, ("skipped", "skipped")))
        page = int(path.rsplit("page=", 1)[1])
        return {"workflow_runs": self.runs[(page - 1) * self.per_page: page * self.per_page]}

    def pages(self):
        return [p for p in self.calls if "/jobs" not in p]

    def job_ids(self):
        return [int(p.split("/runs/")[1].split("/")[0]) for p in self.calls if "/jobs" in p]


class Base(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = self.tmp.name
        self.git("init", "-q", "-b", "main")

    def tearDown(self):
        self.tmp.cleanup()

    def git(self, *a):
        return subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid", *a], cwd=self.dir, env=ENV,
                              capture_output=True, text=True, check=True).stdout.strip()

    def commit(self, path=None):
        if path:
            p = pathlib.Path(self.dir, path)
            p.parent.mkdir(parents=True, exist_ok=True)
            with p.open("a") as f:
                f.write("x\n")
            self.git("add", "-A")
        self.git("commit", "-q", "--allow-empty", "-m", path or "empty")
        return self.git("rev-parse", "HEAD")

    def run_(self, rid, sha, n, status="completed", repo=REPO):
        return {"id": rid, "head_sha": sha, "status": status, "created_at": f"2026-12-23T{n // 60:02d}:{n % 60:02d}:00Z",
                "head_repository": {"full_name": repo}}

    def search(self, gh, base, pages=10):
        return B.search(REPO, "ci.yml", base, "build-test", "cargo build", "cargo test", pages=pages, per_page=gh.per_page,
                        api=gh, git=B.Git(self.dir))


class Search(Base):
    def chain(self, n, code_at=0):
        """n 個 commit（舊到新）；第 code_at 個改程式碼，其餘只改 handoff。回 sha 清單（舊到新）。"""
        paths = ["oh-my-moda/crates/a/src/lib.rs" if i == code_at else f"handoff/h{i}.md" for i in range(n)]
        stream = "".join(f"commit refs/heads/main\nmark :{i + 1}\ncommitter t <t@example.invalid> {1700000000 + i} +0000\ndata 1\nc\n"
                         + (f"from :{i}\n" if i else "") + f"M 100644 inline {p}\ndata 2\nx\n\n" for i, p in enumerate(paths))
        subprocess.run(["git", "fast-import", "--quiet"], cwd=self.dir, env=ENV, input=stream, text=True, check=True)
        self.git("reset", "-q", "--hard", "main")
        return self.git("rev-list", "--reverse", "main").split()

    def test_baseline_beyond_100_runs(self):
        """base 之後的 main run 很多、base 以前 120 個只改文件 → 第 2 頁仍找到有結果的 run（舊版 100 個內找不到）。"""
        shas = self.chain(125, code_at=0)
        base = shas[120]
        newer = self.commit("docs/n.md")   # base 之後（非祖先）的 40 個 run
        runs = [self.run_(10000 + i, newer, 2000 - i) for i in range(40)]
        runs += [self.run_(5000 + i, s, 1000 - i) for i, s in enumerate(reversed(shas[:121]))]   # 120 … 0：最舊的 shas[0] 改程式碼
        gh = FakeGh(runs, {5120: ("success", "failure")}, 100)
        r, scanned, page = self.search(gh, base)
        self.assertEqual(r["id"], 5120)
        self.assertEqual(r["head_sha"], shas[0])
        self.assertEqual(page, 2)
        self.assertEqual(gh.job_ids(), [5120], "只改文件的 run 不查 jobs")

    def test_no_baseline_after_all_pages(self):
        """頁數用完仍沒有 → None（ci-result.sh 印 CI ERROR 無基準）。"""
        shas = self.chain(5, code_at=None)
        runs = [self.run_(100 + i, s, 100 - i) for i, s in enumerate(reversed(shas))]
        gh = FakeGh(runs, {}, 2)
        r, scanned, page = self.search(gh, shas[-1], pages=2)
        self.assertIsNone(r)
        self.assertEqual(page, 2)
        self.assertEqual(len(gh.pages()), 2)

    def test_within_window_unchanged(self):
        """第 1 頁就有基準 → 回同一個 run、不讀第 2 頁；cancelled 往更舊（同舊版）。"""
        c1, c2, c3 = self.commit("a.rs"), self.commit("b.rs"), self.commit("c.rs")
        runs = [self.run_(3, c3, 30), self.run_(2, c2, 20), self.run_(1, c1, 10)]
        gh = FakeGh(runs, {2: ("cancelled", "skipped"), 1: ("success", "success")}, 100)
        r, _, page = self.search(gh, c2)
        self.assertEqual((r["id"], page), (1, 1))
        self.assertEqual(len(gh.pages()), 1)
        self.assertEqual(gh.job_ids(), [2, 1], "非祖先的 3 不查")

    def test_pending_ancestor_waits(self):
        """較新的祖先 run 未完成 → 回它（ci-result.sh 等），不越過往更舊。"""
        c1, c2 = self.commit("a.rs"), self.commit("handoff/x.md")
        gh = FakeGh([self.run_(2, c2, 20, "in_progress"), self.run_(1, c1, 10)], {1: ("success", "success")}, 100)
        r, _, _ = self.search(gh, c2)
        self.assertEqual(r["id"], 2)
        self.assertEqual(gh.job_ids(), [])

    def test_crates_md_and_empty_diff_not_skipped(self):
        """crates/ 內的 .md、空差異 → 不算只改文件，照查 jobs（規則同 ci-changes.sh）。"""
        c1 = self.commit("x.rs")
        c2 = self.commit("oh-my-moda/crates/a/README.md")
        c3 = self.commit()
        runs = [self.run_(3, c3, 30), self.run_(2, c2, 20), self.run_(1, c1, 10)]
        gh = FakeGh(runs, {1: ("success", "success")}, 100)
        r, _, _ = self.search(gh, c3)
        self.assertEqual(r["id"], 1)
        self.assertEqual(gh.job_ids(), [3, 2, 1])

    def test_other_repo_runs_ignored(self):
        c1 = self.commit("a.rs")
        gh = FakeGh([self.run_(9, c1, 20, repo="evil/fork"), self.run_(1, c1, 10)], {9: ("success", "success"), 1: ("success", "failure")}, 100)
        r, _, _ = self.search(gh, c1)
        self.assertEqual(r["id"], 1)


class Main(Base):
    def test_cli_output_and_gh_failure(self):
        """main：找不到 → exit 0、空陣列；gh 失敗 → exit 1、stderr 原因。"""
        c1 = self.commit("a.rs")
        bindir = pathlib.Path(self.dir, "bin")
        bindir.mkdir()
        gh = bindir / "gh"
        gh.write_text('#!/bin/sh\n[ -f "$FAILGH" ] && exit 1\necho \'{"workflow_runs":[]}\'\n')
        gh.chmod(0o755)
        env = {**ENV, "PATH": f"{bindir}:{os.environ['PATH']}", "FAILGH": str(pathlib.Path(self.dir, "fail"))}
        cmd = [sys.executable, "-I", str(HERE.parent / "py" / "ci_baseline.py"), REPO, "ci.yml", c1, "build-test", "cargo build", "cargo test"]
        p = subprocess.run(cmd, cwd=self.dir, env=env, capture_output=True, text=True, check=False)
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertEqual(json.loads(p.stdout)["workflow_runs"], [])
        pathlib.Path(self.dir, "fail").touch()
        p = subprocess.run(cmd, cwd=self.dir, env=env, capture_output=True, text=True, check=False)
        self.assertEqual(p.returncode, 1)
        self.assertIn("基準查詢失敗", p.stderr)
        p = subprocess.run(cmd[:5], cwd=self.dir, env=env, capture_output=True, text=True, check=False)
        self.assertEqual(p.returncode, 2)


if __name__ == "__main__":
    unittest.main()
