"""merge_check.py（合併結果編譯檢查）：經 pr_merge.py 的 task 流程跑；git 用真的假 repo＋本機 bare origin，gh、CI run 建立時間、main CI 狀態以替身代替。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import json
import pathlib
import sys
import time
import unittest
from unittest import mock

sys.path.append(str(pathlib.Path(__file__).resolve().parent))
import test_task_merge as TM  # noqa: E402  整個模組匯入：不讓 TaskMerge 的測試在本檔重跑

import main_broken  # noqa: E402
import merge_check  # noqa: E402
import shared_recheck  # noqa: E402

COMPILE_LOG = ("merge-check\t編譯\t2026-12-31T00:00:00.0000000Z error[E0425]: cannot find value `x`\n"
               "merge-check\t編譯\t2026-12-31T00:00:00.0000000Z    --> crates/x/src/m.rs:1:1\n")


class MergeCheck(TM.TaskMerge):
    def setUp(self):
        super().setUp()
        bare = pathlib.Path(self.tmp.name) / "origin.git"
        self.git("init", "-q", "--bare", str(bare))
        self.git("remote", "add", "origin", str(bare))
        self.git("push", "-q", "origin", "main")
        self.verdict("PASS")
        self.ci_created = time.time() + 100   # 預設：CI 建立於 main 目前所有 commit 之後
        self.dispatched = []
        self.run_state = ("in_progress", None, "")   # status, conclusion, 失敗步驟
        self.log = ""
        self.dispatch_rc = 0
        self.main_ci = None   # None＝main CI 通過且測到最新 origin/main
        for target, name, fn in ((shared_recheck, "run_created", lambda *a, **k: self.ci_created),
                                 (main_broken, "main_state", self.fake_main_state)):
            p = mock.patch.object(target, name, fn)
            p.start()
            self.addCleanup(p.stop)

    def fake_main_state(self, ctx, now=None, write=True):
        return self.main_ci or {"status": "pass", "sha": self.git("rev-parse", "origin/main"), "run": "9", "build": False}

    def fake_gh(self, *a, **k):
        if a[:2] == ("workflow", "run"):
            if self.dispatch_rc == 0:
                self.dispatched.append(dict(x.split("=", 1) for x in a if "=" in x))
            return self.dispatch_rc, "", "boom" if self.dispatch_rc else ""
        if a[:2] == ("run", "list"):
            return 0, json.dumps([{"databaseId": 500 + i, "displayTitle": f"merge-check {d['nonce']}"} for i, d in enumerate(self.dispatched)]), ""
        if a[:2] == ("run", "view") and "--log-failed" in a:
            return 0, self.log, ""
        if a[:2] == ("run", "view"):
            status, concl, step = self.run_state
            jobs = [{"steps": [{"name": step, "conclusion": "failure"}]}] if step else []
            return 0, json.dumps({"databaseId": int(a[2]), "status": status, "conclusion": concl, "url": "https://run", "jobs": jobs}), ""
        return super().fake_gh(*a, **k)

    def main_merges(self, rel, when=200, push=True):
        """main 前進一個 commit；committer 時間＝現在＋when 秒（晚於 CI 建立時間＝self.ci_created）。"""
        import os
        self.write(rel, f"// {time.time_ns()}\n")
        os.environ["GIT_COMMITTER_DATE"] = f"@{int(time.time() + when)} +0000"
        try:
            sha = self.commit(f"main: {rel}")
        finally:
            os.environ.pop("GIT_COMMITTER_DATE")
        if push:
            self.git("push", "-q", "origin", "main")
        return sha

    def rust_after_ci(self, name="other.rs", when=200):
        return self.main_merges(f"oh-my-moda/crates/x/src/{name}", when=when)

    def records(self):
        return list(self.ctx.pump_dir.glob("merge-check-60-*"))

    def completed(self, concl, step="", log=""):
        self.run_state, self.log = ("completed", concl, step), log

    # ── 觸發條件 ──
    def test_no_rust_in_pr_no_check(self):
        self.git("checkout", "-q", self.BR, cwd=self.wt)
        self.git("reset", "-q", "--hard", "main", cwd=self.wt)
        self.write("oh-my-moda/docs/a.md", "a\n", base=self.wt)
        self.h = self.commit("docs only", cwd=self.wt)
        self.pr.update(headRefOid=self.h, body="**Task ID:** SA-60\n**純文件：** 是\n")
        self.ci(0, f"RUN 77 commit={self.h}\nCI PASS\n")
        self.verdict("PASS")
        self.rust_after_ci()
        self.assertEqual(self.run_merge("check"), "PR APPROVED #60")
        self.assertEqual(self.dispatched, [])

    def test_no_rust_merged_after_ci_no_check(self):
        self.rust_after_ci(when=10)          # CI 建立前合入的 Rust：CI 已涵蓋
        self.main_merges("docs/b.md")        # CI 建立後只合入文件
        self.assertEqual(self.run_merge("check"), "PR APPROVED #60")
        self.assertEqual(self.dispatched, [])

    def test_cargo_toml_on_main_triggers(self):
        self.main_merges("oh-my-moda/crates/x/Cargo.toml")
        self.assertIn("合併結果編譯檢查已觸發", self.run_merge("check"))
        self.assertEqual(len(self.dispatched), 1)

    # ── 檢查名額 ──
    def _other(self, result="pending", age=0):
        self.ctx.pump_dir.mkdir(parents=True, exist_ok=True)
        rec = {"head": "c" * 40, "main": "d" * 40, "result": result, "at": time.time() - age}
        (self.ctx.pump_dir / f"merge-check-61-{'c' * 12}-{'d' * 12}").write_text(json.dumps(rec), encoding="utf-8")

    def test_waits_while_another_pr_holds_the_slot(self):
        self._other()
        self.assertIn("等 PR #61 的檢查完成", self.run_merge("check"))
        self.assertEqual(self.dispatched, [])

    def test_finished_or_stale_holder_does_not_block(self):
        for result, age in (("pass", 0), ("pending", merge_check.HOLD + 1)):
            with self.subTest(result=result, age=age):
                self._other(result, age)
                self.assertEqual(self.run_merge("check"), "PR APPROVED #60")

    # ── 觸發與通過 ──
    def test_first_waits_and_dispatches_once_then_pass(self):
        M = self.rust_after_ci()
        last = self.run_merge("check")
        self.assertTrue(last.startswith(f"PR WAIT #60 https://github.com/me/repo/pull/60 {self.h} 合併結果編譯檢查已觸發"), last)
        self.assertEqual((self.dispatched[0]["main"], self.dispatched[0]["head"]), (M, self.h))
        self.assertIn("進行中", self.run_merge())
        self.assertIn("進行中", self.run_merge("check"))
        self.assertEqual(len(self.dispatched), 1)
        self.assertFalse(self.merged())
        self.assertEqual([p.name for p in self.records()], [f"merge-check-60-{self.h[:12]}-{M[:12]}"])
        self.completed("success")
        self.assertEqual(self.run_merge("check"), "PR APPROVED #60")
        self.main_merges("docs/c.md")
        self.assertEqual(self.run_merge("check"), "PR APPROVED #60", "之後只合入文件：沿用結果")
        self.assertEqual(len(self.dispatched), 1)
        self.assertTrue(self.run_merge().startswith("PR MERGED #60 "))
        self.assertEqual(self.records(), [], "合入後清除狀態檔")

    def test_new_rust_after_pass_rechecks(self):
        self.rust_after_ci()
        self.run_merge("check")
        self.completed("success")
        self.assertEqual(self.run_merge("check"), "PR APPROVED #60")
        M2 = self.rust_after_ci("third.rs", when=300)
        self.run_state = ("in_progress", None, "")
        self.assertIn("已觸發", self.run_merge("check"))
        self.assertEqual([d["main"] for d in self.dispatched][1:], [M2])

    def test_status_is_read_only(self):
        self.rust_after_ci()
        self.assertIn("尚未觸發", self.run_merge("status"))
        self.assertEqual(self.dispatched, [])
        self.assertEqual(self.records(), [])
        self.run_merge("check")
        before = self.records()[0].read_text()
        self.completed("failure", "編譯", COMPILE_LOG)
        self.assertTrue(self.run_merge("status").startswith("PR REJECTED #60 合併結果編譯 FAIL"))
        self.assertEqual(self.records()[0].read_text(), before)
        self.assertFalse(self.vf().exists())

    # ── 失敗 ──
    def test_compile_error_rejects(self):
        self.rust_after_ci()
        self.run_merge("check")
        self.completed("failure", "編譯", COMPILE_LOG)
        last = self.run_merge()
        self.assertTrue(last.startswith("PR REJECTED #60 合併結果編譯 FAIL"), last)
        vf = self.vf().read_text()
        for x in ("error[E0425]", "--> crates/x/src/m.rs:1:1", "併入最新 main", "task_pr.py"):
            self.assertIn(x, vf)
        self.run_merge()
        self.assertEqual(self.vf().read_text(), vf, "同一 head 只退回一次")
        self.assertEqual(len(self.dispatched), 1)
        self.assertFalse(self.merged())

    def test_conflict_rejects(self):
        self.rust_after_ci()
        self.run_merge("check")
        self.completed("failure", "合併", "merge-check\t合併\t2026-12-31T00:00:00Z CONFLICT (content): Merge conflict in a.rs\n")
        self.assertTrue(self.run_merge().startswith("PR REJECTED #60 合併結果編譯 FAIL"))
        self.assertIn("CONFLICT (content)", self.vf().read_text())

    def test_main_broken_waits(self):
        self.rust_after_ci()
        self.run_merge("check")
        self.completed("failure", "編譯", COMPILE_LOG)
        self.main_ci = {"status": "fail", "sha": self.git("rev-parse", "origin/main"), "run": "9", "build": True}
        last = self.run_merge()
        self.assertIn("main 本身編譯失敗", last)
        self.assertTrue(last.startswith("PR WAIT #60"), last)
        self.main_ci = {"status": "pass", "sha": self.git("rev-parse", "origin/main~1"), "run": "8", "build": False}
        self.assertIn("main CI 尚未測到", self.run_merge())
        self.assertFalse(self.vf().exists())
        self.main_ci = None
        self.assertTrue(self.run_merge().startswith("PR REJECTED #60"))

    def test_infra_failure_retries_twice_then_triage(self):
        self.rust_after_ci()
        self.run_merge("check")
        for concl, step, log in (("cancelled", "", ""), ("failure", "下載依賴", "error: failed to download\n"), ("failure", "編譯", "runner lost\n")):
            self.completed(concl, step, log)
            last = self.run_merge()
            self.assertTrue(last.startswith("PR WAIT #60"), last)
        self.assertEqual(len(self.dispatched), 3, "首次＋重試 2 次")
        self.assertIn("已交 triage", last)
        t = self.ctx.handoff / f"PR-60-merge-check-{self.h[:12]}-triage.md"
        self.assertTrue(t.exists())
        self.assertIn("已交 triage", self.run_merge())
        self.assertEqual(len(self.dispatched), 3)
        self.assertFalse(self.vf().exists())
        self.assertFalse(self.merged())

    def test_dispatch_failure_and_missing_run_are_infra(self):
        self.rust_after_ci()
        self.dispatch_rc = 1
        self.assertTrue(self.run_merge("check").startswith("PR WAIT #60"))
        self.dispatch_rc = 0
        self.assertIn("觸發失敗", self.run_merge("check"))
        self.assertEqual(len(self.dispatched), 1)
        self.dispatched[0]["nonce"] = "gone"
        self.assertIn("尚查不到 run", self.run_merge("check"))
        with mock.patch.object(merge_check.time, "time", return_value=time.time() + merge_check.FIND_LIMIT + 60):
            self.assertIn("找不到 run", self.run_merge("check"))
        self.assertEqual(len(self.dispatched), 2)
        self.assertFalse(self.vf().exists())

    def test_unknown_ci_time_waits(self):
        self.rust_after_ci()
        self.ci_created = None
        self.assertIn("查不到 CI run 77 的建立時間", self.run_merge())
        self.assertFalse(self.merged())

    # ── D-447：檢查通過後名額保留到併入 ──
    def _other_pass(self, n="61", head=None, main=None, result="pass", age=0):
        """為另一支 PR (n) 寫入 merge-check 紀錄；head/main 預設為偽 sha 與目前 origin/main。"""
        self.ctx.pump_dir.mkdir(parents=True, exist_ok=True)
        if head is None:
            head = "e" * 40
        if main is None:
            main = self.git("rev-parse", "origin/main")
        rec = {"head": head, "main": main, "result": result, "at": time.time() - age}
        (self.ctx.pump_dir / f"merge-check-{n}-{head[:12]}-{main[:12]}").write_text(json.dumps(rec), encoding="utf-8")

    def test_pass_holder_blocks_other_pr(self):
        """A (#61) 檢查通過但尚未併入 → 持有名額；B (#60) 觸發檢查應等 A。"""
        self._other_pass(n="61", head="e" * 40, result="pass")
        last = self.run_merge("check")
        self.assertIn("等 PR #61 的檢查完成", last)
        self.assertEqual(self.dispatched, [])

    def test_pass_holder_released_after_merge(self):
        """對照：A (#61) 的 head 已併入 main → 釋放名額，B (#60) 取得名額並觸發自己的檢查。"""
        base_main = self.git("rev-parse", "origin/main")
        a_head = self.rust_after_ci()   # main 前進，a_head 為新 main commit，已推 origin
        self._other_pass(n="61", head=a_head, main=base_main, result="pass", age=0)
        last = self.run_merge("check")
        self.assertNotIn("等 PR #61", last)
        self.assertIn("已觸發", last)
        self.assertEqual(len(self.dispatched), 1)

    def test_fail_result_does_not_hold(self):
        """CI 失敗（result="fail"）→ A 不持有名額，B 立即取得。"""
        self._other_pass(n="61", head="e" * 40, result="fail")
        self.rust_after_ci()
        self.git("push", "-q", "origin", "main")
        last = self.run_merge("check")
        self.assertIn("已觸發", last)
        self.assertEqual(len(self.dispatched), 1)

    def test_stale_pass_holder_released(self):
        """超過 HOLD → A 的 pass 紀錄失效，B 取得名額。"""
        self._other_pass(n="61", head="e" * 40, result="pass", age=merge_check.HOLD + 1)
        self.rust_after_ci()
        self.git("push", "-q", "origin", "main")
        last = self.run_merge("check")
        self.assertIn("已觸發", last)
        self.assertEqual(len(self.dispatched), 1)

    def test_non_reusable_pass_holder_released(self):
        """main 之後又合入 Rust 改動 → A 的結果不可沿用，B 立即取得名額。"""
        base_main = self.git("rev-parse", "origin/main")
        self._other_pass(n="61", head="e" * 40, main=base_main, result="pass", age=0)
        self.rust_after_ci()
        self.git("push", "-q", "origin", "main")
        last = self.run_merge("check")
        self.assertNotIn("等 PR #61", last)
        self.assertIn("已觸發", last)
        self.assertEqual(len(self.dispatched), 1)

    def test_record_removed_no_holder(self):
        """紀錄被移除（PR 已關閉）→ 不持有名額，B 取得。"""
        base_main = self.git("rev-parse", "origin/main")
        head = "e" * 40
        self._other_pass(n="61", head=head, main=base_main, result="pass")
        (self.ctx.pump_dir / f"merge-check-61-{head[:12]}-{base_main[:12]}").unlink()
        self.rust_after_ci()
        self.git("push", "-q", "origin", "main")
        last = self.run_merge("check")
        self.assertIn("已觸發", last)
        self.assertEqual(len(self.dispatched), 1)

    def test_status_read_only_with_pass_holder(self):
        """--status 與 pass holder 共存時：唯讀，不新增/改寫任何狀態檔，不觸發。"""
        self._other_pass(n="61", head="e" * 40, result="pass")
        before = {p.name: p.read_text(encoding="utf-8") for p in self.records()}
        last = self.run_merge("status")
        self.assertIn("等 PR #61 的檢查完成", last)
        self.assertEqual(self.dispatched, [])
        after = {p.name: p.read_text(encoding="utf-8") for p in self.records()}
        self.assertEqual(before, after, "--status 不得改寫狀態檔")
        self.assertFalse(self.vf().exists())

    # ── D-447-handoff-gap：passed_at 與名額釋放 ──
    def _set_rec(self, n, head, main, **fields):
        p = self.ctx.pump_dir / f"merge-check-{n}-{head[:12]}-{main[:12]}"
        rec = json.loads(p.read_text(encoding="utf-8"))
        rec.update(fields)
        p.write_text(json.dumps(rec), encoding="utf-8")

    def test_passed_at_holds_past_at_expiry(self):
        """修法 2：pass 紀錄的 at 已過 HOLD，但 passed_at 尚未過期 → 仍持有名額。"""
        base_main = self.git("rev-parse", "origin/main")
        self._other_pass(n="61", head="e" * 40, main=base_main, result="pass", age=0)
        self._set_rec("61", "e" * 40, base_main,
                      at=time.time() - (merge_check.HOLD + 60), passed_at=time.time())
        holder = merge_check._holder(self.ctx, base_main)
        self.assertEqual(holder, "61", f"期待 61 持有名額，實際：{holder!r}")

    def test_passed_at_expires_after_passed_at(self):
        """修法 2：pass 紀錄的 at 尚新，但 passed_at 已過 HOLD → 釋放名額。"""
        base_main = self.git("rev-parse", "origin/main")
        self._other_pass(n="61", head="e" * 40, main=base_main, result="pass", age=0)
        self._set_rec("61", "e" * 40, base_main,
                      at=time.time(), passed_at=time.time() - (merge_check.HOLD + 60))
        holder = merge_check._holder(self.ctx, base_main)
        self.assertEqual(holder, "", f"期待無持有者，實際：{holder!r}")

    def test_release_slot_releases_holder(self):
        """修法 3：release_slot 移除持有者紀錄 → 名額立即釋放，不等 HOLD。"""
        base_main = self.git("rev-parse", "origin/main")
        self._other_pass(n="61", head="e" * 40, main=base_main, result="pass", age=0)
        self.assertEqual(merge_check._holder(self.ctx, base_main), "61")
        merge_check.release_slot(self.ctx, 61, "e" * 40)
        self.assertEqual(merge_check._holder(self.ctx, base_main), "")
        self.assertEqual(list(self.ctx.pump_dir.glob("merge-check-61-*")), [])


for _name in [x for x in dir(TM.TaskMerge) if x.startswith("test_") and x not in vars(MergeCheck)]:
    setattr(MergeCheck, _name, None)   # 只沿用 setUp 與替身，不重跑 TaskMerge 的測試

if __name__ == "__main__":
    unittest.main()
