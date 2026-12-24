"""scripts/py/ci_tested_base.py 的 unittest（2026-12-24 handoff/CI-main-docs-run-masks-code-coordinator.md：程式碼 push 的 main run 被
concurrency 取代，接手的文件 push 以 event.before 為基準 → cargo build／test 略過、main 編譯不過卻綠燈）。
假 gh＝以路徑回 fixture 的函式；git 用拋棄式 repo。執行：python3 -I -m unittest discover -s scripts/tests -p 'test_ci_tested_base.py'
"""
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

HERE = pathlib.Path(__file__).resolve().parent
sys.path.append(str(HERE.parent / "py"))
import ci_baseline as B  # noqa: E402
import ci_tested_base as T  # noqa: E402

REPO = "me/repo"
ENV = {**os.environ, "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1"}


class FakeGh:
    """runs：run 清單（依 per_page 分頁）；results：run id → (build, test)。"""

    def __init__(self, runs, results, per_page=100):
        self.runs, self.results, self.per_page, self.calls = runs, results, per_page, []

    def __call__(self, path):
        self.calls.append(path)
        if "/jobs" in path:
            rid = int(path.split("/runs/")[1].split("/")[0])
            b, t = self.results.get(rid, ("skipped", "skipped"))
            return {"jobs": [{"name": "build-test", "steps": [{"name": "cargo build", "conclusion": b}, {"name": "cargo test", "conclusion": t}]}]}
        page = int(path.rsplit("page=", 1)[1])
        return {"workflow_runs": self.runs[(page - 1) * self.per_page: page * self.per_page]}

    def job_ids(self):
        return [int(p.split("/runs/")[1].split("/")[0]) for p in self.calls if "/jobs" in p]


class Find(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = self.tmp.name
        self.git("init", "-q", "-b", "main")
        self.n = 0

    def tearDown(self):
        self.tmp.cleanup()

    def git(self, *a):
        return subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid", *a], cwd=self.dir, env=ENV,
                              capture_output=True, text=True, check=True).stdout.strip()

    def commit(self, path):
        p = pathlib.Path(self.dir, path)
        p.parent.mkdir(parents=True, exist_ok=True)
        with p.open("a") as f:
            f.write(f"{self.n}\n")
        self.git("add", "-A")
        self.git("commit", "-q", "-m", path)
        return self.git("rev-parse", "HEAD")

    def run_(self, rid, sha, status="completed", event="push", repo=REPO):
        self.n += 1
        return {"id": rid, "head_sha": sha, "status": status, "event": event, "created_at": f"2026-12-24T10:{self.n:02d}:00Z",
                "head_repository": {"full_name": repo}}

    def find(self, gh, head, **kw):
        return T.find(REPO, "ci.yml", head, "build-test", api=gh, git=B.Git(self.dir), per_page=gh.per_page, **kw)

    def test_replaced_code_run_then_docs_push(self):
        """P 測過通過 → C（程式碼）的 run 被取代（cancelled）→ D（只改文件）：基準＝P，P..D 含 C 的程式碼 → 補跑 cargo test。"""
        p = self.commit("oh-my-moda/crates/a/src/lib.rs")
        c = self.commit("oh-my-moda/crates/a/src/lib.rs")
        d = self.commit("handoff/X-lead.md")
        rp, rc = self.run_(1, p), self.run_(2, c)
        rc["conclusion"] = "cancelled"
        gh = FakeGh([rc, rp], {1: ("success", "success"), 2: ("skipped", "skipped")})
        r, why = self.find(gh, d)
        self.assertEqual(r["head_sha"], p, why)
        self.assertFalse(B.docs_only(B.Git(self.dir).changed(p, d)), "P..D 含程式碼 → ci-changes code=true")

    def test_docs_pushes_after_tested_code_skip(self):
        """C（程式碼）測過通過 → D1、D2 只改文件（D1 的 run 略過）：D2 的基準＝C，差異只有文件 → 仍略過；D1 的 run 不查 jobs。"""
        self.commit("oh-my-moda/crates/a/src/lib.rs")
        c = self.commit("oh-my-moda/crates/a/src/lib.rs")
        d1 = self.commit("docs/a.md")
        d2 = self.commit("handoff/B-lead.md")
        gh = FakeGh([self.run_(1, c), self.run_(2, d1)][::-1], {1: ("success", "success")})
        r, why = self.find(gh, d2)
        self.assertEqual(r["head_sha"], c, why)
        self.assertTrue(B.docs_only(B.Git(self.dir).changed(c, d2)))
        self.assertEqual(gh.job_ids(), [1], "只改文件的 run 不查 jobs")

    def test_failed_test_run_not_base(self):
        """C 的 cargo test 失敗：之後的文件 push 不以 C 為基準（紅燈不被文件 run 蓋成綠燈）→ 往更舊找到 P。"""
        p = self.commit("oh-my-moda/crates/a/src/lib.rs")
        c = self.commit("oh-my-moda/crates/a/src/lib.rs")
        d = self.commit("docs/a.md")
        gh = FakeGh([self.run_(1, p), self.run_(2, c)][::-1], {1: ("success", "success"), 2: ("success", "failure")})
        self.assertEqual(self.find(gh, d)[0]["head_sha"], p)

    def test_workflow_dispatch_counts_schedule_and_foreign_not(self):
        p = self.commit("oh-my-moda/crates/a/src/lib.rs")
        c = self.commit("oh-my-moda/crates/a/src/lib.rs")
        d = self.commit("docs/a.md")
        runs = [self.run_(1, p), self.run_(2, c), self.run_(3, c, event="workflow_dispatch"), self.run_(4, d, event="schedule"),
                self.run_(5, d, repo="fork/repo")][::-1]
        gh = FakeGh(runs, {1: ("success", "success"), 2: ("skipped", "skipped"), 3: ("success", "success"),
                           4: ("success", "success"), 5: ("success", "success")})
        r, _ = self.find(gh, d)
        self.assertEqual((r["id"], r["head_sha"]), (3, c))
        self.assertNotIn(4, gh.job_ids())
        self.assertNotIn(5, gh.job_ids())

    def test_non_ancestor_and_incomplete_ignored(self):
        p = self.commit("oh-my-moda/crates/a/src/lib.rs")
        self.git("checkout", "-q", "-b", "side")
        s = self.commit("oh-my-moda/crates/a/src/x.rs")
        self.git("checkout", "-q", "main")
        h = self.commit("oh-my-moda/crates/a/src/lib.rs")
        runs = [self.run_(1, p), self.run_(2, s), self.run_(3, h, status="in_progress")][::-1]
        gh = FakeGh(runs, {1: ("success", "success"), 2: ("success", "success"), 3: ("success", "success")})
        self.assertEqual(self.find(gh, h)[0]["id"], 1)

    def test_none_found_and_max_jobs(self):
        p = self.commit("oh-my-moda/crates/a/src/lib.rs")
        c = self.commit("oh-my-moda/crates/a/src/lib.rs")
        gh = FakeGh([self.run_(1, p), self.run_(2, c)][::-1], {})
        self.assertIsNone(self.find(gh, c)[0])
        gh = FakeGh([self.run_(1, p), self.run_(2, c)][::-1], {1: ("success", "success")})
        r, why = self.find(gh, c, max_jobs=1)
        self.assertIsNone(r)
        self.assertIn("1 個 run", why)

    def test_main_fail_safe_prints_empty(self):
        """gh 失敗或沒有 repo 名稱 → stdout 空（呼叫端全跑），exit 0。"""
        head = self.commit("a.rs")
        out = []
        with mock.patch.dict(os.environ, {"CI_REPO": "", "GITHUB_REPOSITORY": ""}), mock.patch("builtins.print", side_effect=lambda *a, **k: out.append((a, k))):
            self.assertEqual(T.main([head]), 0)
        self.assertEqual(out[0][0], ("",))
        out.clear()
        with mock.patch.dict(os.environ, {"CI_REPO": REPO}), mock.patch.object(T, "find", side_effect=RuntimeError("gh api 失敗")), \
                mock.patch("builtins.print", side_effect=lambda *a, **k: out.append((a, k))):
            self.assertEqual(T.main([head]), 0)
        self.assertEqual(out[0][0], ("",))
        self.assertIn("查詢失敗", out[1][0][0])


if __name__ == "__main__":
    unittest.main()
