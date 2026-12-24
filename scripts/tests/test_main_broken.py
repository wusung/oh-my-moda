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


REAL_RUN = L.run


def sh(rv):
    """mock L.run 的 side_effect：git 照真的跑（ctx.git 也走 L.run），其他指令（swe-fix-start.sh、ci-result.sh）回 rv。"""
    return lambda cmd, *a, **k: REAL_RUN(cmd, *a, **k) if cmd[0] == "git" else rv


def nongit(r):
    return [c[0][0] for c in r.call_args_list if c[0][0][0] != "git"]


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
                mock.patch.object(L, "run", return_value=(0, "RUN 5 commit=d\nJOB build-test success\nCI PASS 5\n", "")) as r:
            self.assertEqual(M.main_state(self.ctx, write=False)["status"], "pass")
            self.assertEqual(r.call_count, 1, "success run 只查一次是否略過 cargo test")
            self.assertEqual(r.call_args[0][0][-6:], ["--branch", "main", "--timeout", "0", "--require", ""])
        with mock.patch.dict(os.environ, {"CI_REPO": "me/r"}), mock.patch.object(L, "run_json", return_value=None):
            self.assertEqual(M.main_state(self.ctx, write=False)["status"], "unknown")

    def test_workflow_dispatch_clears_red(self):
        """2026-12-24 triage：修正的 push run 被取消、之後的 push run 略過 cargo test，手動 run 通過仍停在紅燈（只查 event=push）。
        workflow_dispatch run 納入、一律算實跑（不以 ci-result.sh --branch 查，它只認 push run）；schedule／pull_request 不算。"""
        j = self.runs((9, "f", "completed", "success", "2026-12-24T09"), (8, "e", "completed", "success", "2026-12-24T08"),
                      (7, "d", "completed", "success", "2026-12-24T07"), (1, "a", "completed", "failure", "2026-12-24T01"))
        for r, ev in zip(j["workflow_runs"], ("schedule", "workflow_dispatch", "push", "push")):
            r["event"] = ev
        with mock.patch.dict(os.environ, {"CI_REPO": "me/r"}), mock.patch.object(L, "run_json", return_value=j) as rj, \
                mock.patch.object(L, "run", return_value=(0, "SKIPPED 7 x\nCI PASS 7\n", "")) as r:
            st = M.main_state(self.ctx, write=False)
            self.assertEqual((st["status"], st["sha"], st["run"]), ("pass", "e" * 40, "8"))
            self.assertEqual(r.call_count, 0, "手動 run 不查是否略過")
            self.assertNotIn("event=push", rj.call_args[0][0][-1])
            self.assertEqual([x[0] for x in M.main_runs(self.ctx, "me/r")], ["8", "7", "1"], "schedule run 不算")

    def test_nonblocking_job_only_is_pass(self):
        """2026-12-19：main 的 windows-build 持續失敗、ci-result.sh 判 CI PASS（不在 --require），main 不算紅、記 run-verdict。"""
        j = self.runs((7, "e", "completed", "failure", "2026-12-19T01"))
        out = "RUN 7 commit=e\nJOB build-test success\nJOB lint success\nJOB windows-build failure\nCI PASS 7\n"
        with mock.patch.dict(os.environ, {"CI_REPO": "me/r"}), mock.patch.object(L, "run_json", return_value=j), \
                mock.patch.object(L, "run", return_value=(0, out, "")):
            st = M.main_state(self.ctx, write=False)
            self.assertEqual((st["status"], st["nonblocking"], st["jobs"]), ("pass", ["windows-build"], []))
            self.assertFalse(M.run_green(self.ctx, "7", "failure"), "write=False 不寫 run-verdict")
            st = M.main_state(self.ctx)
            self.assertEqual(st["status"], "pass")
            self.assertTrue(M.run_green(self.ctx, "7", "failure"), "CI PASS 的 failure run 算綠")
        self.assertFalse(M.same_as_main("CI FAIL 3 job=windows-build", st), "main 不算紅 → PR 失敗不比對")
        bad = "RUN 7 commit=e\nJOB build-test success\nJOB lint failure\nJOB windows-build failure\nCI FAIL 7 job=lint\n"
        (self.ctx.pump_dir / "main-ci-state").unlink()
        with mock.patch.dict(os.environ, {"CI_REPO": "me/r"}), mock.patch.object(L, "run_json", return_value=j), \
                mock.patch.object(L, "run", return_value=(1, bad, "")):
            st = M.main_state(self.ctx)
            self.assertEqual((st["status"], st["jobs"]), ("fail", ["lint", "windows-build"]))
            self.assertFalse(M.run_green(self.ctx, "7", "failure"))
        self.assertTrue(M.run_green(self.ctx, "99", "success"))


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
        with mock.patch.object(M, "main_state", return_value=RED), mock.patch.object(M, "_repo", return_value="me/r"), \
                mock.patch.object(M, "main_runs", return_value=[]), \
                mock.patch.object(L, "run", side_effect=sh((0, "SWE-FIX STARTED swe-9 wD:p9\n", ""))) as r:
            self.assertEqual(M.fix_dispatch(self.ctx), "MAINFIX SWE-FIX STARTED swe-9 wD:p9")
            self.assertEqual(r.call_args[0][0][-1], "MAIN-CI-fail-41b923d90cb2", "只派最新的一張")
            self.assertIn("秒內已試過", M.fix_dispatch(self.ctx))
            self.assertEqual(len(nongit(r)), 1)
        (self.ctx.pump_dir / "main-fix-try-MAIN-CI-fail-41b923d90cb2").unlink()
        with mock.patch.object(M, "main_state", return_value={"status": "pass", "sha": "b" * 40}), mock.patch.object(L, "run", side_effect=sh((0, "", ""))) as r:
            self.assertIn("main 不是紅的", M.fix_dispatch(self.ctx))
            (self.ctx.pump_dir / "main-fix-try-MAIN-CI-fail-41b923d90cb2").unlink()
            self.assertEqual(nongit(r), [])
        (self.root / "handoff" / "MAIN-CI-fail-41b923d90cb2-merge-platform.md").write_text("x")
        self.assertIn("已有 PR 紀錄", M.fix_dispatch(self.ctx))

    def test_stale_ignored(self):
        self.vf("MAIN-CI-fail-41b923d90cb2", age=8 * 86400)
        self.assertEqual(M.fix_dispatch(self.ctx), "MAINFIX NONE")

    def test_cli_pr_wait_exit_codes(self):
        r = subprocess.run([sys.executable, "-I", str(pathlib.Path(M.__file__)), "--root", str(self.root), "pr-wait", "1", "1" * 40],
                           input="CI FAIL 1 tests 不可比對\n", capture_output=True, text=True)
        self.assertEqual((r.returncode, r.stdout), (1, ""))


class Shared(Base):
    """2026-12-19：main 只改文件、CI 略過 cargo test 而綠，instance 測試競態讓所有 PR 都 NEWFAIL → 多分支共同失敗不算 PR 的錯。"""
    NOW = 1_800_000_000
    PR = "RUN 50 commit=" + "1" * 40 + " branch=pr/x\nFAILED cli::t_a\nFAILED cli::t_b\nCI NEWFAIL 2 cli::t_a,cli::t_b run=50 base=40\n"

    def runs(self, *rs):
        iso = lambda age: time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(self.NOW - age))
        return {"workflow_runs": [dict(id=i, head_branch=b, head_sha=c * 40, status="completed", conclusion=k, created_at=iso(age),
                                       head_repository={"full_name": "me/r"}) for i, b, c, k, age in rs]}

    def go(self, j, fails, write=True):
        ci = lambda cmd, *a, **k: REAL_RUN(cmd, *a, **k) if cmd[0] == "git" else (1, "".join(f"FAILED {t}\n" for t in fails[cmd[3][0]]) + "CI FAIL 1 tests=1 x\n", "")
        with mock.patch.dict(os.environ, {"CI_REPO": "me/r"}), mock.patch.object(M, "main_state", return_value={"status": "pass"}), \
                mock.patch.object(L, "run_json", return_value=j), mock.patch.object(L, "run", side_effect=ci) as r, \
                mock.patch.object(M.shared_recheck, "maybe", return_value="") as rc:
            w = M.pr_wait(self.ctx, 351, "1" * 40, self.PR, write=write, now=self.NOW)
        self.assertEqual(rc.call_count, int(bool(w) and write), "只在寫入模式、判為共同失敗時重新判定")
        return w, [c[0][0] for c in r.call_args_list]

    def test_shared_wait_ticket_dedup(self):
        j = self.runs((61, "SA-201-swe-1", "b", "failure", 600), (60, "SA-201-swe-1", "c", "failure", 900),   # 同分支只取最新
                      (59, "pr/x", "d", "failure", 300), (58, "SA-9-swe-2", "e", "success", 100))   # 本分支、綠的分支不算
        w, calls = self.go(j, {"b": ["cli::t_a", "cli::t_b", "cli::t_c"]})
        self.assertIn("多分支共同失敗", w)
        self.assertIn("SA-201-swe-1", w)
        self.assertEqual([c[3] for c in calls], ["b" * 40], "只查其他分支最新的失敗 run")
        self.assertEqual(M.marker(self.ctx, 351).read_text().split()[1:], ["shared", "61"])
        self.assertIn("其他分支共同失敗", M.green_hint(self.ctx, 351, "1" * 40))
        t = (self.root / "handoff" / M.SHARED_TICKET).read_text()
        self.assertIn("- PR #351（pr/x）run 50：cli::t_a,cli::t_b", t)
        self.assertIn("- SA-201-swe-1 run 61：cli::t_a,cli::t_b", t)
        self.assertIn(f"**To:** lead（{L.LEAD_PANE}）", t)
        w2, calls = self.go(j, {})
        self.assertEqual((w2, calls), (w, []), "run 結果與清單都用快取")
        self.assertEqual((self.root / "handoff" / M.SHARED_TICKET).read_text(), t, "已列過的 run 不重複追加")
        M.shared_ticket(self.ctx, 400, "SA-7-swe-3", "RUN 70 commit=f branch=SA-7-swe-3\n", ["cli::t_a"], {"cli::t_a": [("61", "SA-201-swe-1")]})
        t2 = (self.root / "handoff" / M.SHARED_TICKET).read_text()
        self.assertEqual(t2.count("run 61："), 1)
        self.assertIn("- PR #400（SA-7-swe-3）run 70：cli::t_a（追加", t2)

    def test_not_shared(self):
        j = self.runs((61, "SA-201-swe-1", "b", "failure", 600))
        self.assertEqual(self.go(j, {"b": ["cli::t_a"]})[0], "", "t_b 只有本 PR 失敗 → 照舊退回")
        (self.ctx.pump_dir / "shared-pr-runs").unlink()
        old = self.runs((61, "SA-201-swe-1", "b", "failure", M.SHARED_HOURS * 3600 + 60))
        self.assertEqual(self.go(old, {"b": ["cli::t_a", "cli::t_b"]}), ("", []), "超過 SHARED_HOURS 不算")
        self.assertFalse((self.root / "handoff" / M.SHARED_TICKET).exists())

    def test_status_mode_and_no_branch(self):
        j = self.runs((61, "SA-201-swe-1", "b", "failure", 600))
        self.assertTrue(self.go(j, {"b": ["cli::t_a", "cli::t_b"]}, write=False)[0])
        self.assertFalse((self.root / "handoff" / M.SHARED_TICKET).exists())
        self.assertFalse(M.marker(self.ctx, 351).exists())
        self.assertIsNone(M.shared_fail(self.ctx, 1, "CI NEWFAIL 1 cli::t_a run=1 base=2\n", now=self.NOW), "沒有 branch= 不查")


class SkippedRun(Base):
    """2026-12-20：815599e00／be80dd119 只改文件（build-test「略過：只改文件」、cargo test skipped）被當「上次綠」，
    同一 d060 失敗連開 3 張 triage 單（28a37c105b61、93a593a0b9cf、72d19985fa82）。略過的 run 不算綠也不算紅。"""
    SKIP = "RUN 8 commit=d\nJOB build-test success\nSKIPPED 8 build-test 只改文件（handoff／docs／tasks／*.md），cargo build／test 未執行\nCI PASS 8\n"
    FAIL = "RUN 1 commit=a\nJOB build-test failure\nFAILED cli::d060\nCI FAIL 1 tests=1 cli::d060\n"

    def test_skipped_run_not_green(self):
        j = State.runs(self, (8, "d", "completed", "success", "2026-12-20T08"), (1, "a", "completed", "failure", "2026-12-20T01"))
        out = lambda cmd, *a, **k: (0, self.SKIP, "") if "--branch" in cmd else (1, self.FAIL, "")   # noqa: E731
        with mock.patch.dict(os.environ, {"CI_REPO": "me/r"}), mock.patch.object(L, "run_json", return_value=j), \
                mock.patch.object(L, "run", side_effect=out) as r:
            st = M.main_state(self.ctx)
            self.assertEqual((st["status"], st["sha"], st["tests"], st["skipped"]), ("fail", "a" * 40, ["cli::d060"], ["8"]),
                             "最新 run 略過 cargo test → 以更舊、有跑 cargo test 的 run 判定")
            self.assertEqual(r.call_count, 2)
            self.assertEqual(M._verdict(self.ctx, "8"), "skip")
            self.assertFalse(M.run_green(self.ctx, "8", "success", "d" * 40), "略過 cargo test 的 success run 不算綠")
            self.assertEqual(r.call_count, 2, "run-verdict 永久快取，不重查")
            (self.ctx.pump_dir / "main-ci-state").unlink()
            j = State.runs(self, (8, "d", "completed", "success", "2026-12-20T08"))
            with mock.patch.object(L, "run_json", return_value=j):
                self.assertEqual(M.main_state(self.ctx)["status"], "unknown", "最近的 run 都略過 → 看不出狀態（不當綠）")
        self.assertTrue(M.run_green(self.ctx, "99", "success"), "沒給 sha、沒判過 → 照舊當綠")
        with mock.patch.dict(os.environ, {"CI_REPO": "me/r"}), mock.patch.object(L, "run", return_value=(0, "RUN 9 commit=e\nCI PASS 9\n", "")):
            self.assertTrue(M.run_green(self.ctx, "9", "success", "e" * 40), "有跑 cargo test 的 success run 算綠")
        self.assertEqual(M._verdict(self.ctx, "9"), "pass")
        with mock.patch.dict(os.environ, {"CI_REPO": "me/r"}), mock.patch.object(L, "run", return_value=(3, "CI ERROR gh", "")):
            self.assertTrue(M.run_green(self.ctx, "10", "success", "f" * 40), "查不到 → 照舊當綠、不快取")
        self.assertEqual(M._verdict(self.ctx, "10"), "")

    def test_skipped_docs_run_with_nonblocking_failure(self):
        """只改文件、只有 windows-build 失敗（conclusion failure、CI PASS＋SKIPPED）→ 也是略過，不記 pass。"""
        j = State.runs(self, (8, "d", "completed", "failure", "2026-12-20T08"), (1, "a", "completed", "failure", "2026-12-20T01"))
        out = lambda cmd, *a, **k: (0, self.SKIP, "") if "d" * 40 in cmd else (1, self.FAIL, "")   # noqa: E731
        with mock.patch.dict(os.environ, {"CI_REPO": "me/r"}), mock.patch.object(L, "run_json", return_value=j), \
                mock.patch.object(L, "run", side_effect=out):
            self.assertEqual(M.main_state(self.ctx)["sha"], "a" * 40)
        self.assertFalse(M.run_green(self.ctx, "8", "failure"))


class Resolved(unittest.TestCase):
    """2026-12-17：已修的 MAIN-CI-fail 單（PR 紀錄已歸檔／分支已合併／之後 main 綠過）不再派 swe；main 紅了卻沒有單 → triage 單。"""
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name) / "repo"
        (self.root / "handoff" / "archive").mkdir(parents=True)
        git(self.tmp.name, "init", "-q", "-b", "main", str(self.root))
        for k, v in (("user.name", "t"), ("user.email", "t@t")):
            git(self.root, "config", k, v)
        git(self.root, "commit", "-q", "--allow-empty", "-m", "green base")
        self.green = git(self.root, "rev-parse", "HEAD")
        git(self.root, "commit", "-q", "--allow-empty", "-m", "壞掉的 commit")
        self.bad = git(self.root, "rev-parse", "HEAD")
        self.tid = f"MAIN-CI-fail-{self.bad[:12]}"
        self.ctx = L.Ctx(self.root)

    def tearDown(self):
        self.tmp.cleanup()

    def ticket(self, tid, kind="verify-fail", age=600):
        p = self.root / "handoff" / f"{tid}-{kind}.md"
        p.write_text("**Task ID:** x\n")
        t = time.time() - age
        os.utime(p, (t, t))
        return p

    def dispatch(self, runs, st=None):
        with mock.patch.object(M, "main_state", return_value=st or dict(RED, sha="f" * 40)), mock.patch.object(M, "_repo", return_value="me/r"), \
                mock.patch.object(M, "main_runs", return_value=runs), \
                mock.patch.object(L, "run", side_effect=sh((0, "SWE-FIX STARTED swe-9 wD:p9\n", ""))) as r:
            return M.fix_dispatch(self.ctx), r

    def test_archived_record(self):
        """41b923d90cb2 重播：PR 紀錄已移到 archive/ → 已修、不派 swe。"""
        self.ticket(self.tid)
        (self.root / "handoff" / "archive" / f"{self.tid}-merge-platform.md").write_text("x")
        (self.ctx.pump_dir).mkdir(parents=True)
        (self.ctx.pump_dir / "main-red-check").touch()   # 只看已修判定（red_triage 節流中）
        out, r = self.dispatch([])
        self.assertEqual(out, f"MAINFIX SKIP {self.tid} 已修（PR 紀錄已歸檔 archive/{self.tid}-merge-platform.md）")
        self.assertEqual(nongit(r), [])

    def test_merged_branch_after_ticket(self):
        self.ticket(self.tid, age=3600)
        git(self.root, "checkout", "-q", "-b", f"{self.tid}-swe-3")
        git(self.root, "commit", "-q", "--allow-empty", "-m", "fix")
        git(self.root, "checkout", "-q", "main")
        git(self.root, "merge", "-q", "--no-ff", "-m", f"Merge pull request #236 from me/{self.tid}-swe-3", f"{self.tid}-swe-3")
        self.assertIn("已合併", M.resolved(self.ctx, self.tid, time.time() - 3600))
        self.assertEqual(M.resolved(self.ctx, self.tid, time.time() + 3600), "", "單在合併之後才更新（重新退回）→ 未修")
        self.assertEqual(M.resolved(self.ctx, "MAIN-CI-fail-0123456789ab", time.time() - 3600), "", "別的 ID 不算")

    def test_green_after(self):
        git(self.root, "commit", "-q", "--allow-empty", "-m", "修好")
        fixed = git(self.root, "rev-parse", "HEAD")
        self.ticket(self.tid)
        (self.root / "handoff" / f"{self.tid}-verify-fail.md").touch()
        self.assertEqual(M.green_after(self.ctx, self.tid, [("7", self.bad, "success")]), "", "M 本身綠不算")
        self.assertEqual(M.green_after(self.ctx, self.tid, [("6", self.green, "success")]), "", "M 之前的綠不算")
        self.assertEqual(M.green_after(self.ctx, self.tid, [("8", fixed, "failure")]), "")
        self.assertEqual(M.green_after(self.ctx, "MAIN-CI-fail-0123456789ab", [("8", fixed, "success")]), "", "本機查不到 M → 未修")
        (self.ctx.pump_dir).mkdir(parents=True)
        (self.ctx.pump_dir / "main-red-check").touch()
        out, r = self.dispatch([("9", "f" * 40, "failure"), ("8", fixed, "success")])
        self.assertEqual(out, f"MAINFIX SKIP {self.tid} 已修（main {fixed[:12]} 之後 CI 已綠，run 8）")
        self.assertEqual([c[-6:] for c in nongit(r)], [["--branch", "main", "--timeout", "0", "--require", ""]], "只查 run 8 是否略過 cargo test")
        (self.ctx.pump_dir / f"main-fix-try-{self.tid}").unlink()
        (self.ctx.pump_dir / "run-verdict-8").write_text("skip\n")
        out, r = self.dispatch([("9", "f" * 40, "failure"), ("8", fixed, "success")])
        self.assertEqual(out, "MAINFIX SWE-FIX STARTED swe-9 wD:p9", "之後只有略過 cargo test 的 run → 不算已修")
        (self.ctx.pump_dir / "run-verdict-8").unlink()
        out, r = self.dispatch([("9", "f" * 40, "failure")])
        self.assertIn("秒內已試過", out)
        (self.ctx.pump_dir / f"main-fix-try-{self.tid}").unlink()
        out, r = self.dispatch([("9", "f" * 40, "failure")])
        self.assertEqual(out, "MAINFIX SWE-FIX STARTED swe-9 wD:p9", "沒有綠過 → 照舊派")

    def test_red_without_ticket(self):
        """SA-083 重播：main 紅、沒有任何 MAIN-CI-fail 單 → triage 單（失敗行、上次綠之後的 commit），同一失敗 commit 一次。"""
        git(self.root, "commit", "-q", "--allow-empty", "-m", "qa 驗收腳本 SA-083")
        red = git(self.root, "rev-parse", "HEAD")
        st = dict(RED, sha=red, run="901")
        ci = "RUN 901 commit=x\nJOB build-test success\nJOB lint failure\nCI FAIL 901 job=lint\n"
        runs = [("901", red, "failure"), ("900", self.green, "success")]
        with mock.patch.object(M, "main_state", return_value=st), mock.patch.object(M, "_repo", return_value="me/r"), \
                mock.patch.object(M, "main_runs", return_value=runs) as mr, mock.patch.object(L, "run", side_effect=sh((1, ci, ""))) as r:
            out = M.fix_dispatch(self.ctx)
            tid = f"MAIN-CI-fail-{red[:12]}"
            t = self.root / "handoff" / f"{tid}-triage.md"
            self.assertEqual(out, f"MAINFIX TRIAGE {tid} {t}")
            body = t.read_text()
            for want in ("> JOB lint failure", "> CI FAIL 901 job=lint", "t：qa 驗收腳本 SA-083", "t：壞掉的 commit", "## Reply", "triage（"):
                self.assertIn(want, body)
            self.assertNotIn("green base", body, "上次綠之前的 commit 不列")
            self.assertNotIn("JOB build-test", body)
            self.assertEqual(len(nongit(r)), 2, "只跑 ci-result.sh（run 900 是否略過 cargo test＋失敗行），不派 swe")
            self.assertTrue(all(c[1].endswith("ci-result.sh") for c in nongit(r)))
            self.assertEqual(json.loads((self.ctx.pump_dir / f"main-red-sig-{red[:12]}").read_text()), ["tests", RED["tests"]])
            self.assertEqual(M.fix_dispatch(self.ctx), "MAINFIX NONE", "節流")
            (self.ctx.pump_dir / "main-red-check").unlink()
            t.unlink()
            self.assertEqual(M.fix_dispatch(self.ctx), "MAINFIX NONE", "同一失敗 commit 只寫一次（.pump 標記）")
            self.assertEqual(len(nongit(r)), 2)
            mr.assert_called()

    def test_red_with_open_ticket_or_pending_task(self):
        st = dict(RED, sha="f" * 40)
        self.ticket(self.tid, kind="triage")   # pr_pump 寫的、未修
        out, r = self.dispatch([("9", "f" * 40, "failure")], st)
        self.assertEqual(out, f"MAINFIX SKIP MAIN-CI-fail-{'f' * 12} main 紅，已有未結的 {self.tid}-triage.md")
        self.assertEqual(nongit(r), [])
        (self.ctx.pump_dir / "main-red-check").unlink()
        (self.ctx.pump_dir / "task-landed-5").write_text("f" * 40 + "\n")
        out, r = self.dispatch([], st)
        self.assertIn("task PR #5 的 merge commit，等 pr_pump 判定", out)
        (self.ctx.pump_dir / "main-red-check").unlink()
        with mock.patch.object(M, "main_state", return_value={"status": "pass", "sha": "f" * 40}), mock.patch.object(L, "run", side_effect=sh((0, "", ""))) as r:
            self.assertEqual(M.fix_dispatch(self.ctx), "MAINFIX NONE", "main 綠 → 不寫")
            self.assertEqual(nongit(r), [])


    D060 = ["cli::d060_a", "cli::d060_b"]

    def red_after_ticket(self, old_reply, tests, skip_runs=()):
        """72d19985fa82 重播：舊 triage 單（ci-result 行＋Reply）之後 main 有略過 cargo test 的 run，再一個 commit 跑 cargo test 失敗。"""
        p = self.ticket(self.tid, kind="triage")
        p.write_text("**Task ID:** x\n> JOB build-test failure\n" + "".join(f"> FAILED {k}\n" for k in self.D060)
                     + "> CI FAIL 1 tests=2 x\n## Reply\n" + old_reply + "\n")
        git(self.root, "commit", "-q", "--allow-empty", "-m", "docs only")
        docs = git(self.root, "rev-parse", "HEAD")
        git(self.root, "commit", "-q", "--allow-empty", "-m", "D-071 acceptance")
        red = git(self.root, "rev-parse", "HEAD")
        (self.ctx.pump_dir).mkdir(parents=True, exist_ok=True)
        (self.ctx.pump_dir / "run-verdict-905").write_text("skip\n")   # docs 的 run：略過 cargo test
        (self.ctx.pump_dir / "run-verdict-904").write_text("pass\n")   # green base：有跑 cargo test 的綠
        st = dict(RED, sha=red, run="906", tests=tests, jobs=["build-test"], aborts=[])
        ci = "RUN 906 commit=x\nJOB build-test failure\n" + "".join(f"FAILED {k}\n" for k in tests) + "CI FAIL 906 tests=2 x\n"
        with mock.patch.object(M, "main_state", return_value=st), mock.patch.object(M, "_repo", return_value="me/r"), \
                mock.patch.object(M, "main_runs", return_value=[("906", red, "failure"), ("905", docs, "success"), ("904", self.green, "success")]), \
                mock.patch.object(L, "run", side_effect=sh((1, ci, ""))) as r:
            return M.fix_dispatch(self.ctx), red, r

    def test_same_signature_after_nofix_no_new_ticket(self):
        out, red, r = self.red_after_ticket("**不需修：** 修正已由 PR #514 涵蓋", self.D060)
        self.assertEqual(out, f"MAINFIX SKIP MAIN-CI-fail-{red[:12]} 同一失敗已有 {self.tid}-triage.md")
        self.assertEqual(sorted(p.name for p in (self.root / "handoff").glob("MAIN-CI-fail-*")), [f"{self.tid}-triage.md"])
        self.assertEqual(nongit(r), [], "略過 cargo test 的 run 已判過，不查 GitHub、不跑 ci-result.sh")
        self.assertIn(self.tid, (self.ctx.pump_dir / f"main-red-dup-{red[:12]}").read_text())

    def test_different_signature_opens_new_ticket(self):
        out, red, r = self.red_after_ticket("**不需修：** 修正已由 PR #514 涵蓋", ["cli::other"])
        tid = f"MAIN-CI-fail-{red[:12]}"
        self.assertEqual(out, f"MAINFIX TRIAGE {tid} {self.root / 'handoff' / f'{tid}-triage.md'}")
        body = (self.root / "handoff" / f"{tid}-triage.md").read_text()
        self.assertIn("> FAILED cli::other", body)
        self.assertIn(f"上次綠 {self.green[:12]}", body, "略過 cargo test 的 run 不是上次綠")
        self.assertEqual(M.ticket_sig(self.ctx, self.tid), ["tests", self.D060], "舊單沒有 .pump 簽章 → 解析單內 FAILED 行")

    def test_nonblocking_main_no_triage(self):
        """8eead3b2be0d／866d75a65776 重播：main 最新 run 只有 windows-build 失敗（CI PASS）→ 不寫 MAIN-CI-fail triage 單；
        之前的 triage 單因後續 CI PASS 的 run 算綠而視為已修，不擋之後真的紅。"""
        git(self.root, "commit", "-q", "--allow-empty", "-m", "只改 windows 以外")
        head = git(self.root, "rev-parse", "HEAD")
        j = {"workflow_runs": [dict(id=902, head_sha=head, status="completed", conclusion="failure", created_at="2026-12-19T02",
                                    head_repository={"full_name": "me/r"})]}
        ci = "RUN 902 commit=x\nJOB build-test success\nJOB windows-build failure\nCI PASS 902\n"
        with mock.patch.dict(os.environ, {"CI_REPO": "me/r"}), mock.patch.object(L, "run_json", return_value=j), \
                mock.patch.object(L, "run", side_effect=sh((0, ci, ""))) as r:
            self.assertEqual(M.fix_dispatch(self.ctx), "MAINFIX NONE")
            self.assertEqual(list((self.root / "handoff").glob("MAIN-CI-fail-*")), [])
            self.assertEqual(len(nongit(r)), 1, "只跑一次 ci-result.sh 判 main 狀態")
        self.ticket(self.tid, kind="triage")   # bad 之後 902（head）CI PASS → 已修
        self.assertIn("run 902", M.resolved(self.ctx, self.tid, time.time() - 600, [("902", head, "failure")]))


if __name__ == "__main__":
    unittest.main()
