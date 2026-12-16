"""scripts/py/main_broken.py 的 unittest（2026-12-16 main CI 壞掉事故：PR 不背鍋、MAIN-CI-fail 修正單自動開 worktree）。
gh／ci-result.sh／swe-fix-start.sh 一律以 mock 替換（不連網）；fix_worktree 用暫存的真 git repo（origin 為本機 bare repo）。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import time
import unittest
from unittest import mock

sys.path.append(str(pathlib.Path(__file__).resolve().parents[1] / "py"))
import main_broken as M  # noqa: E402
import pr_lib as L  # noqa: E402

RED = {"status": "fail", "sha": "a" * 40, "run": "900", "jobs": ["lint"], "tests": ["oh_my_moda::t1", "x::t2"], "aborts": ["c:lib"], "build": False}


def git(cwd, *a):
    return subprocess.run(["git", "-C", str(cwd), *a], check=True, capture_output=True, text=True).stdout.strip()


class Base(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name) / "repo"
        (self.root / "handoff").mkdir(parents=True)
        (self.root / "docs" / "coordination").mkdir(parents=True)
        self.ctx = L.Ctx(self.root)

    def tearDown(self):
        self.tmp.cleanup()


class Compare(Base):
    def test_parse_ci(self):
        out = "RUN 9 commit=x\nJOB build-test success\nJOB lint failure\nJOB scripts-e2e timed_out\nJOB deps skipped\nFAILED a::b\nABORT c:lib\nCI FAIL 9 abort=c:lib\n"
        p = M.parse_ci(out)
        self.assertEqual(p["jobs"], ["lint", "scripts-e2e"])
        self.assertEqual((p["tests"], p["aborts"], p["build"]), (["a::b"], ["c:lib"], False))
        self.assertTrue(M.parse_ci("CI FAIL 9 build cargo build 失敗\n")["build"])

    def test_same_as_main(self):
        same = ["CI FAIL 1 job=lint", "CI NEWFAIL 1 x::t2 run=1 base=2", "CI FAIL 1 tests=2 oh_my_moda::t1,x::t2", "CI FAIL 1 abort=c:lib"]
        for last in same:
            self.assertTrue(M.same_as_main(f"RUN 1 commit=x\n{last}\n", RED), last)
        diff = ["CI FAIL 1 job=lint,scripts-e2e", "CI NEWFAIL 2 x::t2,y::t3 run=1 base=2", "CI FAIL 1 abort=d:lib",
                "CI FAIL 1 build cargo build 失敗", "CI FAIL 1 build cargo test 失敗但 log 沒有失敗測試或中止目標（測試編譯失敗？）", "CI PASS 1"]
        for last in diff:
            self.assertFalse(M.same_as_main(last, RED), last)
        self.assertTrue(M.same_as_main("CI FAIL 1 build cargo build 失敗", dict(RED, build=True)))
        self.assertFalse(M.same_as_main("CI FAIL 1 job=lint", {"status": "pass"}))
        self.assertFalse(M.same_as_main("CI FAIL 1 job=lint", {"status": "unknown"}))


class Wait(Base):
    def test_wait_marker_and_hint(self):
        h = "1" * 40
        with mock.patch.object(M, "main_state", return_value=RED) as ms:
            w = M.pr_wait(self.ctx, 221, h, "RUN 5 commit=x\nCI FAIL 5 job=lint\n")
            self.assertEqual(w, f"CI 失敗與 main 相同（main {'a' * 12} 壞了，run 900；等 main 修好後自動重新判定）")
            self.assertEqual(M.marker(self.ctx, 221).read_text(), f"{h} {'a' * 40} 900\n")
            self.assertEqual(M.pr_wait(self.ctx, 221, h, "CI FAIL 5 tests=1 other::t\n"), "")
            ms.reset_mock()
            self.assertEqual(M.pr_wait(self.ctx, 221, h, "CI FAIL 5 tests 看不懂的格式\n"), "")
            ms.assert_not_called()   # 不可比對的失敗不查 main
        self.assertIn("main 已修好", M.green_hint(self.ctx, 221, h))
        self.assertEqual(M.green_hint(self.ctx, 221, "2" * 40), "", "新 head 不附提示")
        self.assertEqual(M.green_hint(self.ctx, 222, h), "")
        self.assertIn("main 已修好", L.land_fail_msg(self.ctx, 221, h, "CI FAIL 5 job=lint"))
        self.assertNotIn("main 已修好", L.land_fail_msg(self.ctx, 222, h, "CI FAIL 5 job=lint"))

    def test_status_mode_writes_nothing(self):
        with mock.patch.object(M, "main_state", return_value=RED):
            self.assertTrue(M.pr_wait(self.ctx, 7, "1" * 40, "CI FAIL 5 job=lint\n", write=False))
        self.assertFalse(M.marker(self.ctx, 7).exists())


class State(Base):
    def runs(self, *rs):
        return {"workflow_runs": [dict(id=i, head_sha=s * 40, status=st, conclusion=c, created_at=t, head_repository={"full_name": "me/r"})
                                  for i, s, st, c, t in rs]}

    def test_latest_completed_run_and_cache(self):
        j = self.runs((3, "c", "in_progress", None, "2026-12-16T03"), (2, "b", "completed", "cancelled", "2026-12-16T02"),
                      (1, "a", "completed", "failure", "2026-12-16T01"))
        out = "RUN 1 commit=a\nJOB lint failure\nJOB build-test success\nCI FAIL 1 job=lint\n"
        with mock.patch.dict(os.environ, {"CI_REPO": "me/r"}), mock.patch.object(L, "run_json", return_value=j), \
                mock.patch.object(L, "run", return_value=(1, out, "")) as r:
            st = M.main_state(self.ctx)
            self.assertEqual((st["status"], st["sha"], st["run"], st["jobs"]), ("fail", "a" * 40, "1", ["lint"]))
            self.assertIn("a" * 40, r.call_args[0][0])
            M.main_state(self.ctx)
            self.assertEqual(r.call_count, 1, "MAIN_TTL 內用快取")

    def test_green_and_unknown(self):
        j = self.runs((5, "d", "completed", "success", "2026-12-16T05"), (1, "a", "completed", "failure", "2026-12-16T01"))
        with mock.patch.dict(os.environ, {"CI_REPO": "me/r"}), mock.patch.object(L, "run_json", return_value=j), \
                mock.patch.object(L, "run") as r:
            self.assertEqual(M.main_state(self.ctx, write=False)["status"], "pass")
            r.assert_not_called()
        with mock.patch.dict(os.environ, {"CI_REPO": "me/r"}), mock.patch.object(L, "run_json", return_value=None):
            self.assertEqual(M.main_state(self.ctx, write=False)["status"], "unknown")


class Worktree(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        t = pathlib.Path(self.tmp.name)
        self.origin, self.root = t / "origin.git", t / "repo"
        subprocess.run(["git", "init", "-q", "--bare", "-b", "main", str(self.origin)], check=True)
        subprocess.run(["git", "clone", "-q", str(self.origin), str(self.root)], check=True, capture_output=True)
        for k, v in (("user.name", "t"), ("user.email", "t@t")):
            git(self.root, "config", k, v)
        git(self.root, "commit", "-q", "--allow-empty", "-m", "base")
        git(self.root, "push", "-q", "origin", "HEAD:main")
        git(self.root, "commit", "-q", "--allow-empty", "-m", "local only（未推）")
        self.ctx = L.Ctx(self.root)

    def tearDown(self):
        self.tmp.cleanup()

    def test_from_origin_main(self):
        wt = M.fix_worktree(self.ctx, "MAIN-CI-fail-41b923d90cb2", "swe-7")
        self.assertEqual(wt, f"{self.root}-wt/MAIN-CI-fail-41b923d90cb2-swe-7")
        self.assertEqual(git(wt, "branch", "--show-current"), "MAIN-CI-fail-41b923d90cb2-swe-7")
        self.assertEqual(git(wt, "rev-parse", "HEAD"), git(self.root, "rev-parse", "origin/main"), "從 origin/main 開，不含本機未推的 commit")
        self.assertEqual(subprocess.run(["git", "-C", wt, "rev-parse", "--abbrev-ref", "@{u}"], capture_output=True).returncode, 128, "--no-track")
        self.assertTrue(L.is_task_branch("MAIN-CI-fail-41b923d90cb2-swe-7"))
        self.assertEqual(L.task_rid("MAIN-CI-fail-41b923d90cb2-swe-7"), "MAIN-CI-fail-41b923d90cb2")

    def test_rejects_other_ids(self):
        for tid, lbl in (("SA-1", "swe-1"), ("MAIN-CI-fail-zz", "swe-1"), ("MAIN-CI-fail-41b923d90cb2", "lead")):
            self.assertIsNone(M.fix_worktree(self.ctx, tid, lbl))


class Dispatch(Base):
    def vf(self, tid, age=0):
        p = self.root / "handoff" / f"{tid}-verify-fail.md"
        p.write_text("**Task ID:** x\n")
        t = time.time() - age
        os.utime(p, (t, t))
        return p

    def test_dispatch_cases(self):
        self.assertEqual(M.fix_dispatch(self.ctx), "MAINFIX NONE")
        self.vf("MAIN-CI-fail-e626d1d3cc1a", age=3600)
        self.vf("MAIN-CI-fail-41b923d90cb2")
        with mock.patch.object(M, "main_state", return_value=RED), \
                mock.patch.object(L, "run", return_value=(0, "SWE-FIX STARTED swe-9 wD:p9\n", "")) as r:
            self.assertEqual(M.fix_dispatch(self.ctx), "MAINFIX SWE-FIX STARTED swe-9 wD:p9")
            self.assertEqual(r.call_args[0][0][-1], "MAIN-CI-fail-41b923d90cb2", "只派最新的一張")
            self.assertIn("秒內已試過", M.fix_dispatch(self.ctx))
            self.assertEqual(r.call_count, 1)
        (self.ctx.pump_dir / "main-fix-try-MAIN-CI-fail-41b923d90cb2").unlink()
        with mock.patch.object(M, "main_state", return_value={"status": "pass", "sha": "b" * 40}), mock.patch.object(L, "run") as r:
            self.assertIn("main 不是紅的", M.fix_dispatch(self.ctx))
            r.assert_not_called()
        (self.root / "handoff" / "MAIN-CI-fail-41b923d90cb2-merge-platform.md").write_text("x")
        self.assertIn("已有 PR 紀錄", M.fix_dispatch(self.ctx))

    def test_stale_ignored(self):
        self.vf("MAIN-CI-fail-41b923d90cb2", age=8 * 86400)
        self.assertEqual(M.fix_dispatch(self.ctx), "MAINFIX NONE")

    def test_cli_pr_wait_exit_codes(self):
        r = subprocess.run([sys.executable, "-I", str(pathlib.Path(M.__file__)), "--root", str(self.root), "pr-wait", "1", "1" * 40],
                           input="CI FAIL 1 tests 不可比對\n", capture_output=True, text=True)
        self.assertEqual((r.returncode, r.stdout), (1, ""))


if __name__ == "__main__":
    unittest.main()
