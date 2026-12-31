"""quick_test.py：分支／PR／輸入檢查、觸發參數、結果判定（git、gh、push 全以假的 L.run 代替）。"""
import contextlib
import io
import json
import os
import pathlib
import sys
import tempfile
import types
import unittest
from unittest import mock

sys.path.append(str(pathlib.Path(__file__).resolve().parents[1] / "py"))
import quick_test as Q  # noqa: E402

SHA = "a" * 40


class Quick(unittest.TestCase):
    def setUp(self):
        self.branch, self.dirty, self.concl, self.remote = "SA-1-swe-1", "", "success", SHA
        self.log = "quick\t執行\t2026-12-28T10:00:00.0Z test result: ok. 3 passed; 0 failed"
        self.calls, self.pushok, self.local = [], "PUSH OK x", (75, "", "")   # 預設本機名額已滿
        self.limits = []   # 依序回給 gh api -i 的限流標頭
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.cache, self.ttl = os.path.join(tmp.name, "runs.json"), "0"

    def fake(self, cmd, **kw):
        self.calls.append((cmd, kw))
        s = " ".join(cmd)
        if "--show-current" in s:
            return 0, self.branch + "\n", ""
        if "status --porcelain" in s:
            return 0, self.dirty, ""
        if "cargo-limit.sh" in s:
            return self.local
        if "--show-toplevel" in s:
            return 0, "/wt/SA-1-swe-1\n", ""
        if "rev-parse" in s:
            return 0, SHA + "\n", ""
        if "ls-remote" in s:
            return 0, f"{self.remote}\trefs/heads/pr/quick-sa-1-swe-1\n", ""
        if "push-remote.sh" in s:
            return (0 if self.pushok.startswith("PUSH OK") else 1), self.pushok, ""
        if cmd[:3] == ["gh", "api", "-i"]:
            if self.limits:
                return 1, f"HTTP/2.0 403 Forbidden\r\n{self.limits.pop(0)}\r\n\r\n" + '{"message":"API rate limit exceeded"}', ""
            n = next(x for c, _ in self.calls for x in c if x.startswith("nonce="))[6:]
            run = {"id": 7, "display_title": f"quick-test {n}", "status": "completed", "conclusion": self.concl, "html_url": "u7"}
            body = run if cmd[3].endswith("/runs/7") else {"workflow_runs": [{**run, "id": 1, "display_title": "quick-test other"}, run]}
            return 0, "HTTP/2.0 200 OK\r\n\r\n" + json.dumps(body), ""
        if "run view" in s:
            return 0, self.log, ""
        return 0, "", ""

    def go(self, *argv):
        out = io.StringIO()
        env = {"OMMD_TEST_ROOT": "/nonexistent-root", "QUICK_POLL": "0", "QUICK_WAIT": "5",
               "QUICK_CACHE": self.cache, "QUICK_SHARE_TTL": self.ttl}
        with mock.patch.object(Q.L, "run", self.fake), mock.patch.dict(os.environ, env), contextlib.redirect_stdout(out):
            rc = Q.main(list(argv))
        return rc, out.getvalue().strip().splitlines()[-1]

    def did(self, word):
        return [c for c, _ in self.calls if word in " ".join(c)]

    def test_pass_and_fields(self):
        self.assertEqual(self.go("test", "oh-my-moda-agent", "sa191_"), (0, "QUICK PASS u7"))
        c = self.did("workflow run")[0]
        for f in (f"sha={SHA}", "branch=SA-1-swe-1", "mode=test", "package=oh-my-moda-agent", "target=it", "filter=sa191_"):
            self.assertIn(f, c)
        self.assertEqual([kw["env"] for x, kw in self.calls if "push-remote.sh" in " ".join(x)], [{"OMMD_PR_PUSH": "1"}])

    def test_temp_branch_pushed_and_removed(self):
        self.go("check", "oh-my-moda-agent")
        t = "pr/quick-sa-1-swe-1"
        self.assertEqual(self.did("push-remote.sh")[0][-3:], ["--branch", t, "--quiet"])
        self.assertEqual(self.did("DELETE")[0][-1], f"repos/{{owner}}/{{repo}}/git/refs/heads/{t}")
        self.assertEqual(self.did("update-ref -d")[0][-2:], [f"refs/heads/{t}", SHA])

    def test_cleanup_on_failure_and_not_others_commit(self):
        self.concl = "failure"
        self.go("check", "oh-my-moda-agent")
        self.assertTrue(self.did("DELETE"))
        self.setUp()
        self.remote = "b" * 40   # 同分支較新的一次已推：不刪它的
        self.go("check", "oh-my-moda-agent")
        self.assertEqual(self.did("DELETE"), [])

    def test_check_uses_free_local_slot(self):
        self.local, self.dirty = (0, "", "    Finished `dev` profile in 3s"), " M a.rs\n"
        self.assertEqual(self.go("check", "oh-my-moda-agent"), (0, f"QUICK PASS local {SHA[:9]}＋未 commit 改動"))
        cmd, kw = next(x for x in self.calls if "cargo-limit.sh" in " ".join(x[0]))
        self.assertEqual(cmd[2:], ["check", "-p", "oh-my-moda-agent", "--tests"])
        self.assertEqual((kw["cwd"], kw["env"]["CARGO_LIMIT_NOWAIT"]), ("/wt/SA-1-swe-1/oh-my-moda", "1"))
        self.assertEqual(self.did("push-remote.sh") + self.did("workflow run"), [])

    def test_local_compile_error_fails_without_github(self):
        self.local = (101, "", "error[E0425]: cannot find value `x`")
        rc, line = self.go("check", "oh-my-moda-agent")
        self.assertEqual((rc, line), (1, f"QUICK FAIL local {SHA[:9]}（exit 101）"))
        self.assertEqual(self.did("workflow run"), [])

    def test_no_slot_falls_back(self):
        self.assertEqual(self.go("check", "oh-my-moda-agent"), (0, "QUICK PASS u7"))

    def test_tests_and_github_flag_skip_local(self):
        self.go("test", "oh-my-moda-agent", "sa1_")
        self.go("check", "oh-my-moda-agent", "--github")
        self.assertEqual(self.did("cargo-limit.sh"), [])
        self.assertEqual(len(self.did("workflow run")), 2)

    def test_lib_target(self):
        self.go("test", "oh-my-moda-agent", "--lib", "tasks::")
        self.assertIn("target=lib", self.did("workflow run")[0])

    def test_failure(self):
        self.concl, self.log = "failure", "q\tx\t2026-12-28T10:00:00Z error[E0425]: cannot find"
        self.assertEqual(self.go("check", "oh-my-moda-agent"), (1, "QUICK FAIL failure u7"))

    def test_zero_tests_is_not_pass(self):
        self.log = "q\tx\t2026-12-28T10:00:00Z test result: ok. 0 passed; 0 failed"
        rc, line = self.go("test", "oh-my-moda-agent", "typo_")
        self.assertEqual(rc, 1)
        self.assertIn("沒有執行到任何測試", line)

    def test_rate_limit_waits_then_passes(self):
        self.limits = ["x-ratelimit-remaining: 0\r\nx-ratelimit-reset: 0"]
        self.assertEqual(self.go("check", "oh-my-moda-agent"), (0, "QUICK PASS u7"))

    def test_rate_limit_beyond_wait_is_not_fail(self):
        self.limits = ["x-ratelimit-remaining: 0\r\nx-ratelimit-reset: 9999999999"]
        rc, line = self.go("check", "oh-my-moda-agent")
        self.assertEqual(rc, 75)
        self.assertTrue(line.startswith("QUICK LIMIT "), line)
        self.assertTrue(self.did("DELETE"))

    def test_waiters_share_one_query(self):
        self.calls.append((["nonce=abc"], {}))
        ctx = types.SimpleNamespace(root=pathlib.Path("."))
        with mock.patch.object(Q.L, "run", self.fake), mock.patch.dict(os.environ, {"QUICK_CACHE": self.cache, "QUICK_SHARE_TTL": "60"}):
            first, second = Q.shared_runs(ctx), Q.shared_runs(ctx)
        self.assertEqual(first, second)
        self.assertEqual(len(self.did("gh api -i")), 1)

    def test_refuse_before_push(self):
        for k, v in (("branch", "main"), ("branch", "pr/x"), ("dirty", " M a.rs\n")):
            with self.subTest(k=k, v=v):
                self.setUp()
                setattr(self, k, v)
                self.assertEqual(self.go("check", "oh-my-moda-agent")[0], 1)
                self.assertEqual(self.did("push-remote.sh") + self.did("workflow run"), [])

    def test_bad_input(self):
        for a in (("check", "serde"), ("test", "oh-my-moda-agent", "a;b"), ("test", "oh-my-moda-agent", "$(x)")):
            self.assertEqual(self.go(*a)[0], 1)
        self.assertEqual(self.calls, [])

    def test_push_fail_stops(self):
        self.pushok = "PUSH FAIL gitleaks"
        self.assertEqual(self.go("check", "oh-my-moda-agent")[0], 1)
        self.assertEqual(self.did("workflow run"), [])


if __name__ == "__main__":
    unittest.main()
