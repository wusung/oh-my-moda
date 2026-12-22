"""pr_merge.py 的 task／fix 流程單元測試（PR-PER-TASK 2026-12-10 修正：B1 PM 放行與依 head 的 Request changes、B4 沒有 PR 不開批次 PR、
B6 CI 以 run id 為鍵、C2 merge-guard 在合併前且用 merge-fail label、A4 合入與收尾只放行推進器背景程序（2026-12-12 另放行 platform）、使用者合併後的收尾）。
gh 以 Merge.gh 替換（不連網）；ci-result.sh、release.sh 是假 repo 內的 stub。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import contextlib
import io
import json
import os
import pathlib
import sys
import unittest
from unittest import mock

sys.path.append(str(pathlib.Path(__file__).resolve().parent))
from test_pr_per_task import Repo  # noqa: E402

import pr_lib as L  # noqa: E402
import pr_merge  # noqa: E402

ME = "me"


class TaskMerge(Repo):
    BR = "SA-60-swe-1"

    def setUp(self):
        super().setUp()
        os.environ["PR_GH_LOGIN"] = ME
        os.environ["PRLAND_REPO"] = "me/repo"
        self.fakebin("gh", "exit 1")   # 只供 shutil.which；實際呼叫走 Merge.gh 替身
        self.cilog = pathlib.Path(self.tmp.name) / "ci.log"
        self.write("scripts/ci-result.sh", f'echo "$*" >> {self.cilog}; cat {self.tmp.name}/ci.out; exit "$(cat {self.tmp.name}/ci.rc)"\n')
        self.write("scripts/release.sh", 'echo "RELEASE SKIP 測試"\n')
        self.commit("stubs")
        self.wt, self.h = self.branch(self.BR, {"oh-my-moda/crates/x/src/m.rs": "fn m() {}\n"})
        self.ci(0, f"RUN 77 commit={self.h}\nCI PASS\n")
        self.calls = []
        self.pr = {"number": 60, "state": "OPEN", "headRefOid": self.h, "headRefName": self.BR, "baseRefName": "main", "isCrossRepository": False,
                   "author": {"login": ME}, "mergeCommit": None, "reviewDecision": "", "labels": [], "url": "u", "mergeable": "MERGEABLE",
                   "body": "**Task ID:** SA-60\n", "reviews": []}
        self.merge_oid = ""
        rec = L.task_record(self.ctx, self.BR)
        rec.write_text(f"**Task ID:** {L.task_rid(self.BR)}\n**分支：** {self.BR}\n**Head：** {self.h}\n**標題：** t\n\n{L.BODY_MARK}\nb\n")
        self.age(rec, 50)

    def vf(self):
        return L.verify_fail_of(self.ctx, self.BR)

    def ci(self, rc, out):
        pathlib.Path(self.tmp.name, "ci.rc").write_text(str(rc))
        pathlib.Path(self.tmp.name, "ci.out").write_text(out)

    def fake_gh(self, *a, **k):
        self.calls.append(a)
        if a[:2] == ("pr", "list"):
            return 0, json.dumps([self.pr] if self.pr else []), ""
        if a[:2] == ("pr", "view") and "mergeCommit" in a:
            return 0, self.merge_oid + "\n", ""
        if a[:2] == ("pr", "view"):
            return 0, json.dumps({"reviews": [], "comments": []}), ""
        if a[:1] == ("api",):
            return 0, "[]", ""
        if a[:2] == ("pr", "merge"):
            self.merge_oid = self.gh_merge()
            return 0, "", ""
        return 0, "", ""

    def gh_merge(self):
        self.git("checkout", "-q", "-b", "ghmain", "main")
        self.git("merge", "-q", "--no-ff", "-m", f"Merge pull request #60 from me/{self.BR}", self.BR)
        m = self.git("rev-parse", "HEAD")
        self.git("checkout", "-q", "main")
        return m

    def run_merge(self, mode="run"):
        m = pr_merge.Merge(str(self.root), mode, self.BR)
        m.gh = self.fake_gh
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            try:
                m.main()
            except pr_merge.Exit:
                pass
        return buf.getvalue().strip().splitlines()[-1]

    def verdict(self, v, h=None):
        L.record_verdict(self.ctx, 60, h or self.h, v)

    def merged(self):
        return any(c[:2] == ("pr", "merge") for c in self.calls)

    # ── B4／A4 ──
    def test_no_pr_waits_not_batch(self):
        self.pr = None
        self.assertEqual(self.run_merge(), "PR WAIT 尚未開 task PR（作者在任務 worktree 以 task_pr.py open 開 PR；pr-merge.sh 不推、不開）")
        self.assertFalse(any(c[:2] == ("pr", "create") for c in self.calls))
        self.assertEqual(self.run_merge("check"), "PR NONE")

    def test_pass_merges_with_subject_and_lands(self):
        self.verdict("PASS")
        self.assertEqual(self.run_merge("check"), "PR APPROVED #60")
        self.assertFalse(self.merged())
        last = self.run_merge()
        self.assertTrue(last.startswith(f"PR MERGED #60 {self.merge_oid}"), last)
        mc = next(c for c in self.calls if c[:2] == ("pr", "merge"))
        self.assertEqual(mc, ("pr", "merge", "60", "--merge", "--match-head-commit", self.h, "--subject", f"Merge pull request #60 from me/{self.BR}"))
        self.assertTrue(self.git("merge-base", "--is-ancestor", self.merge_oid, "main") == "")   # 本機 main 已同步
        self.assertTrue((self.ctx.pump_dir / "task-landed-60").exists())
        self.assertTrue((self.ctx.handoff / "PR-60-done-platform.md").exists())
        self.assertIn(f"docs/qa/{L.task_rid(self.BR)}.md", (self.ctx.handoff / "PR-60-done-platform.md").read_text())
        self.assertIn(f"**已合入：** PR #60 {self.merge_oid}", L.task_record(self.ctx, self.BR).read_text())

    def test_agent_session_denied_merge_and_landing(self):
        """A4：platform 以外的 agent 工作階段（或 herdr pane 內）不得合併、也不得做合入後收尾。"""
        self.verdict("PASS")
        os.environ["HERDR_PANE_ID"] = "wD:p1"
        with mock.patch.object(L, "platform_pane", return_value=False):
            last = self.run_merge()
            self.assertIn("合併只由 platform 或推進器背景執行", last)
            self.assertFalse(self.merged())
            self.pr.update(state="MERGED", mergeCommit={"oid": self.gh_merge()})
            last = self.run_merge()
            self.assertIn("收尾只由 platform 或推進器背景執行", last)
        self.assertFalse((self.ctx.pump_dir / "task-landed-60").exists())

    def test_platform_pane_merges_and_lands(self):
        """2026-12-12：platform tab 的 pane（moda 工作階段）可合併並在同一次執行收尾。"""
        self.verdict("PASS")
        os.environ["HERDR_PANE_ID"] = "wD:pZ"
        os.environ["ANTHROPIC_BASE_URL"] = L.AGENT_URL
        with mock.patch.object(L, "platform_pane", return_value=True):
            last = self.run_merge()
        self.assertTrue(last.startswith("PR MERGED #60 "), last)
        self.assertTrue(self.merged())
        self.assertTrue((self.ctx.pump_dir / "task-landed-60").exists())

    def test_user_merged_on_github_wraps_up(self):
        """使用者在 GitHub 合併（user-merge）後，推進器重跑 pr-merge.sh：同步本機 main、寫收尾單、標記，冪等。"""
        M = self.gh_merge()
        self.pr.update(state="MERGED", mergeCommit={"oid": M})
        self.assertEqual(self.run_merge(), f"PR MERGED #60 {M}")
        self.assertEqual(self.git("rev-parse", "main"), M)
        self.assertTrue((self.ctx.handoff / "PR-60-done-platform.md").exists())
        self.assertEqual((self.ctx.pump_dir / "task-landed-60").read_text().strip(), M)
        self.assertEqual(self.run_merge(), f"PR MERGED #60 {M}")
        self.assertFalse(self.merged())

    # ── C2 merge-guard ──
    def test_merge_guard_before_merge_with_merge_fail_label(self):
        self.git("checkout", "-q", self.BR, cwd=self.wt)
        self.write("oh-my-moda/stray.rs", "fn x() {}\n", base=self.wt)
        self.h = self.commit("stray", cwd=self.wt)
        self.pr["headRefOid"] = self.h
        self.verdict("PASS")
        last = self.run_merge()
        self.assertTrue(last.startswith("PR REJECTED #60 merge-guard FAIL"), last)
        self.assertFalse(self.merged())
        self.assertIn(("pr", "edit", "60", "--add-label", "merge-fail"), self.calls)
        self.assertNotIn(("pr", "edit", "60", "--add-label", "review-fail"), self.calls)
        self.assertIn("crates/ 外的 .rs", self.vf().read_text())
        self.assertFalse(list(self.ctx.pump_dir.glob("task-guard-60-*")))

    def test_guard_pass_cached_by_head_and_body(self):
        self.verdict("PASS")
        self.run_merge("check")
        caches = list(self.ctx.pump_dir.glob(f"task-guard-60-{self.h[:12]}-*"))
        self.assertEqual(len(caches), 1)
        self.pr["body"] = "改過的說明"
        self.run_merge("check")
        self.assertEqual(len(list(self.ctx.pump_dir.glob(f"task-guard-60-{self.h[:12]}-*"))), 2, "說明改了就重新檢查")

    # ── B1 ──
    def test_changes_requested_only_on_current_head(self):
        """B1：Request changes 只看 commit＝目前 head 的審查；reviewDecision 跨 head 不清除，不採用。"""
        self.verdict("PASS")
        self.pr["reviewDecision"] = "CHANGES_REQUESTED"
        self.pr["reviews"] = [{"author": {"login": "u"}, "state": "CHANGES_REQUESTED", "commit": {"oid": "c" * 40}}]
        self.assertEqual(self.run_merge("check"), "PR APPROVED #60", "舊 head 的 Request changes 不擋新 head")
        self.pr["reviews"].append({"author": {"login": "u"}, "state": "CHANGES_REQUESTED", "commit": {"oid": self.h}})
        last = self.run_merge()
        self.assertTrue(last.startswith("PR REJECTED #60 Request changes"), last)
        self.assertTrue(last.endswith("PR-60-review-fail-pm.md"))
        self.assertFalse(self.merged())
        self.pr["reviews"].append({"author": {"login": "u"}, "state": "APPROVED", "commit": {"oid": self.h}})
        self.assertEqual(self.run_merge("check"), "PR APPROVED #60", "同一審查者在此 head 之後 Approve → 解除")

    def test_pm_override_per_head_and_ticket_appends(self):
        """B1：PM 在 Reply 寫「**放行：** <head>」→ 此 head 不再因 Request changes 退回；換 head 再退回 → PM 單追加一段、放行不沿用。"""
        self.verdict("PASS")
        self.pr["reviews"] = [{"author": {"login": "u"}, "state": "CHANGES_REQUESTED", "commit": {"oid": self.h}}]
        self.assertIn("Request changes", self.run_merge())
        pm = L.pm_ticket(self.ctx, 60)
        text = pm.read_text()
        self.assertEqual(text.count(f"## 退回（head {self.h}）"), 1)
        self.run_merge()
        self.assertEqual(pm.read_text(), text, "同一 head 不重寫")
        pm.write_text(text + f"\n**放行：** {self.h}\n")
        last = self.run_merge()
        self.assertTrue(last.startswith("PR MERGED #60"), last)

    def test_new_head_after_reject_appends_pm_section(self):
        self.verdict("PASS")
        self.pr["reviews"] = [{"author": {"login": "u"}, "state": "CHANGES_REQUESTED", "commit": {"oid": self.h}}]
        self.run_merge()
        old_h = self.h
        self.git("checkout", "-q", self.BR, cwd=self.wt)
        self.write("oh-my-moda/crates/x/src/m.rs", "fn m2() {}\n", base=self.wt)
        self.h = self.commit("v2", cwd=self.wt)
        self.pr["headRefOid"] = self.h
        self.pr["reviews"].append({"author": {"login": "u"}, "state": "CHANGES_REQUESTED", "commit": {"oid": self.h}})
        pm = L.pm_ticket(self.ctx, 60)
        pm.write_text(pm.read_text() + f"\n**放行：** {old_h}\n")
        self.verdict("PASS")
        self.assertIn("Request changes", self.run_merge())
        text = pm.read_text()
        self.assertIn(f"## 退回（head {old_h}）", text)
        self.assertIn(f"## 退回（head {self.h}）", text)
        self.assertLess(text.index(f"## 退回（head {self.h}）"), text.rindex("## Reply"), "新段落在 Reply 之前")

    def test_user_label_review_fail_and_override(self):
        self.verdict("PASS")
        self.pr["labels"] = [{"name": "review-fail"}]
        self.assertIn("label review-fail", self.run_merge("check"))
        L.pm_ticket(self.ctx, 60).write_text(f"x\n## Reply\n**放行：** {self.h}\n")
        self.assertEqual(self.run_merge("check"), "PR APPROVED #60")

    def test_review_failed_task(self):
        """review agent FAIL：清單可解析 → verify-fail（依分類）＋review-fail label；清單無法採用 → PM；PM 放行此 head → 視同 PASS。"""
        self.ctx.review_rec.write_text(f"60 {self.h} - 1 SA-60\n")
        self.age(self.ctx.review_rec, 100)
        self.ctx.review_file(60).write_text(f"# r\n## Reply\n**Head:** {self.h}\n**Review:** FAIL\n- SA-60 | 需求待釐清 | 規格不清\n")
        last = self.run_merge()
        self.assertTrue(last.startswith("PR REJECTED #60 review agent FAIL"), last)
        vf = self.vf().read_text()
        self.assertIn("**分類：** 需求待釐清", vf)
        self.assertIn(("pr", "edit", "60", "--add-label", "review-fail"), self.calls)
        self.ctx.review_file(60).write_text(f"# r\n## Reply\n**Head:** {self.h}\n**Review:** FAIL\n- 亂寫一行\n")
        self.ctx.pump_dir.joinpath(f"review-verdict-60-{self.h[:12]}").unlink(missing_ok=True)
        self.calls.clear()
        last = self.run_merge()
        self.assertIn("清單有 1 行無法解析", last)
        self.assertTrue(last.endswith("PR-60-review-fail-pm.md"))
        L.pm_ticket(self.ctx, 60).write_text(L.pm_ticket(self.ctx, 60).read_text() + f"\n**放行：** {self.h}\n")
        self.assertEqual(self.run_merge("check"), "PR APPROVED #60")

    def test_round_limit_first_auto_continues(self):
        """2026-12-16：同一張 PR 已退回 ROUND_MAX 個其他 head → 寫 lead 單（自動續做）但照常追加退回段（規則 10 開 swe-fix）；不合併。"""
        self.verdict("PASS")
        self.vf().write_text("**Task ID:** x\n" + "".join(f"## 重驗：PR #60 CI FAIL（run {i}）（head {c * 40}）\n" for i, c in enumerate("123")))
        self.ci(1, f"RUN 77 commit={self.h}\nCI FAIL test x\n")
        last = self.run_merge()
        self.assertTrue(last.startswith("PR REJECTED #60 CI FAIL（run 77）（退回："), last)
        self.assertIn(f"（head {self.h}）", self.vf().read_text(), "照常追加退回段")
        lead = next(self.vf().parent.glob("*-round-limit-lead.md"))
        self.assertIn("**自動續做：**", lead.read_text())
        self.assertFalse(self.merged())

    def test_round_limit_hands_to_lead(self):
        """同一張 PR 已退回 2×ROUND_MAX 個其他 head → 不追加退回段（不開 swe-fix），寫 lead 單；lead 寫綁本 head 的「**裁決：** <head> 續做」→ 同一 head 追加退回段一次（不帶 head 的續做不算）；不合併。"""
        self.verdict("PASS")
        self.vf().write_text("**Task ID:** x\n" + "".join(f"## 重驗：PR #60 CI FAIL（run {i}）（head {c * 40}）\n" for i, c in enumerate("123456")))
        before = self.vf().read_text()
        self.ci(1, f"RUN 77 commit={self.h}\nCI FAIL test x\n")
        last = self.run_merge()
        self.assertIn("輪數上限：交 lead", last)
        self.assertTrue(last.endswith("-round-limit-lead.md"), last)
        self.assertEqual(self.vf().read_text(), before)
        lead = pathlib.Path(last.rsplit(" ", 1)[-1])
        self.assertIn(f"（head {self.h}）", lead.read_text())
        self.assertIn("輪數上限：交 lead", self.run_merge(), "同一 head 再評估仍停下")
        self.assertEqual(self.vf().read_text(), before)
        lead.write_text(lead.read_text() + "**lead 裁決：** 續做（修到好），不作廢\n**裁決完成：** 2026-12-16\n")
        self.assertIn("輪數上限：交 lead", self.run_merge(), "不帶 head 的續做不算（2026-12-16 綁 head）")
        self.assertEqual(self.vf().read_text(), before)
        lead.write_text(lead.read_text() + f"**裁決：** {self.h} 續做 先併 main\n")
        last = self.run_merge()
        self.assertTrue(last.startswith("PR REJECTED #60 CI FAIL（run 77）（退回："), last)
        self.assertEqual(self.vf().read_text().count(f"（head {self.h}）\n**來源：**"), 1, "lead 續做 → 已停下的 head 追加退回段（一次）")
        self.run_merge()
        self.assertEqual(self.vf().read_text().count(f"（head {self.h}）\n**來源：**"), 1)
        self.assertFalse(self.merged())

    # ── B6 CI ──
    def test_ci_fail_keyed_by_run_and_recovers(self):
        self.verdict("PASS")
        self.ci(1, f"RUN 77 commit={self.h}\nCI FAIL test x\n")
        last = self.run_merge()
        self.assertTrue(last.startswith("PR REJECTED #60 CI FAIL（run 77）"), last)
        self.assertTrue((self.ctx.pump_dir / f"task-cifail-60-{self.h[:12]}-77").exists())
        self.assertFalse(self.merged())
        n = len(self.cilog.read_text().splitlines())
        self.run_merge()
        self.assertEqual(len(self.cilog.read_text().splitlines()), n + 1, "每輪重查 CI，不以快取短路")
        self.ci(1, f"RUN 79 commit={self.h}\nCI FAIL test y\n")
        self.assertIn("CI FAIL（run 79）", self.run_merge())
        self.assertIn("CI FAIL（run 79）", self.vf().read_text(), "不同 run 追加一段")
        self.ci(0, f"RUN 80 commit={self.h}\nCI PASS\n")   # 同一 head 重跑 CI 通過 → 恢復
        self.assertTrue(self.run_merge().startswith("PR MERGED #60"))

    def test_ci_fail_same_as_main_waits_then_rejects_with_hint(self):
        """2026-12-16：PR 的 CI 失敗與 main 自己的失敗相同 → WAIT（不寫 verify-fail）；main 修好後照舊退回並附「併最新 main 重推」提示。"""
        self.verdict("PASS")
        self.ci(1, f"RUN 78 commit={self.h}\nJOB lint failure\nCI FAIL 78 job=lint\n")
        red = {"status": "fail", "sha": "a" * 40, "run": "900", "jobs": ["lint"], "tests": [], "aborts": [], "build": False}
        with mock.patch("main_broken.main_state", return_value=red):
            last = self.run_merge("check")
        self.assertRegex(last, rf"^PR WAIT #60 \S+ {self.h} CI 失敗與 main 相同（main {'a' * 12} 壞了")
        self.assertFalse(self.vf().exists(), "main 壞了不是 PR 的錯：不寫 verify-fail")
        self.assertFalse(any(c[:2] == ("pr", "edit") or c[:2] == ("pr", "comment") for c in self.calls))
        with mock.patch("main_broken.main_state", return_value={"status": "pass", "sha": "b" * 40, "run": "901"}):
            last = self.run_merge("check")
        self.assertTrue(last.startswith("PR REJECTED #60 CI FAIL（run 78）"), last)
        self.assertIn("main 已修好", self.vf().read_text())
        self.assertIn("git merge origin/main", self.vf().read_text())

    def test_ci_fail_other_job_than_main_rejects(self):
        self.verdict("PASS")
        self.ci(1, f"RUN 78 commit={self.h}\nCI FAIL 78 job=scripts-e2e\n")
        red = {"status": "fail", "sha": "a" * 40, "run": "900", "jobs": ["lint"], "tests": [], "aborts": [], "build": False}
        with mock.patch("main_broken.main_state", return_value=red):
            last = self.run_merge("check")
        self.assertTrue(last.startswith("PR REJECTED #60 CI FAIL（run 78）"), last)
        self.assertNotIn("main 已修好", self.vf().read_text())

    def test_ci_commit_mismatch_and_pending_wait(self):
        self.verdict("PASS")
        self.ci(0, f"RUN 77 commit={'d' * 40}\nCI PASS\n")
        self.assertIn("不是 PR head", self.run_merge())
        self.ci(2, "CI PENDING\n")
        self.assertIn("CI 未完成", self.run_merge())
        self.assertFalse(self.merged())

    # ── 暫緩合併（2026-12-23 PR-HOLD）──
    def hold(self, on=True):
        rec = L.task_record(self.ctx, self.BR)
        t = rec.read_text()
        line = "**暫緩合併：** 等 v0.10.0 backport 備妥（PM 裁決）\n"
        rec.write_text(t + line if on else t.replace(line, ""))

    def test_hold_waits_after_review_and_ci_then_merges_when_removed(self):
        self.hold()
        self.assertEqual(self.run_merge("check"), f"PR WAIT #60 https://github.com/me/repo/pull/60 {self.h}", "無判定：照常等 review（純 WAIT，推進器開 review tab）")
        self.verdict("PASS")
        for mode in ("check", "status", "run"):
            last = self.run_merge(mode)
            self.assertTrue(last.startswith(f"PR WAIT #60 https://github.com/me/repo/pull/60 {self.h} 暫緩合併（等 v0.10.0 backport 備妥（PM 裁決）；"), last)
        self.assertFalse(self.merged())
        self.hold(False)
        self.assertEqual(self.run_merge("check"), "PR APPROVED #60")
        self.assertTrue(self.run_merge().startswith("PR MERGED #60 "))

    def test_hold_does_not_mask_ci_fail(self):
        self.hold()
        self.verdict("PASS")
        self.ci(1, f"RUN 78 commit={self.h}\nJOB lint failure\nCI FAIL 78 job=lint\n")
        with mock.patch("main_broken.main_state", return_value={"status": "pass", "sha": "b" * 40, "run": "901"}):
            last = self.run_merge("check")
        self.assertTrue(last.startswith("PR REJECTED #60 CI FAIL（run 78）"), last)

    def test_conflict_and_no_verdict_wait(self):
        self.assertEqual(self.run_merge(), f"PR WAIT #60 https://github.com/me/repo/pull/60 {self.h}")
        self.pr["mergeable"] = "CONFLICTING"
        self.assertIn(" conflict（與 main 衝突", self.run_merge())

    def test_no_verdict_ci_failed_rejects_before_review(self):
        """2026-12-18 #307：無 review 判定但此 head 的 CI 已跑完失敗（與 main 不同）→ 直接 CI FAIL 退回，不排 review tab。"""
        self.ci(1, f"RUN 78 commit={self.h}\nJOB lint failure\nCI FAIL 78 job=lint\n")
        with mock.patch("main_broken.main_state", return_value={"status": "pass", "sha": "b" * 40, "run": "901"}):
            last = self.run_merge("check")
        self.assertTrue(last.startswith("PR REJECTED #60 CI FAIL（run 78）（退回："), last)
        self.assertIn(f"PR #60 CI FAIL（run 78）（head {self.h}）", self.vf().read_text())
        self.assertIn(("pr", "edit", "60", "--add-label", "review-fail"), self.calls)
        self.assertFalse(self.merged())

    def test_ci_no_baseline_rejects_to_swe(self):
        """2026-12-23 PR #622：CI ERROR 無基準（merge-base 太舊）不是暫時性錯誤 → 退回 swe（verify-fail：合入最新 main 後 task_pr.py 重推），不每輪 WAIT；其他 CI ERROR 照舊 WAIT。"""
        self.ci(3, "CI ERROR gh 連續 3 次失敗（基準查詢 ci_baseline.py）\n")
        self.assertEqual(self.run_merge("check"), f"PR WAIT #60 https://github.com/me/repo/pull/60 {self.h}")
        self.assertFalse(self.vf().exists())
        self.ci(3, "CI ERROR 無基準：main 往回 10 頁的 push run 中沒有 abc 祖先且有 build／test 結果的 run（merge-base 太舊，不是暫時性錯誤）：請在 PR 分支合入最新 main 後重推\n")
        for mode in ("check", "check"):   # 同一 head 重跑：不重複寫
            last = self.run_merge(mode)
            self.assertTrue(last.startswith("PR REJECTED #60 CI 無基準（退回："), last)
        text = self.vf().read_text()
        self.assertEqual(text.count(f"PR #60 CI 無基準（head {self.h}）"), 1, text)
        self.assertIn("分支太舊，合入最新 main 後以 task_pr.py 重推", text)
        self.assertIn(("pr", "edit", "60", "--add-label", "review-fail"), self.calls)
        self.verdict("PASS")
        self.assertTrue(self.run_merge().startswith("PR REJECTED #60 CI 無基準"), "review PASS 後也不合併")
        self.assertFalse(self.merged())

    def test_no_verdict_ci_pending_mismatch_or_main_broken_waits(self):
        """無判定：CI 未完成、失敗的 run 不是此 head、失敗與 main 相同 → 照舊純 PR WAIT（推進器開 review tab），不寫 verify-fail。"""
        wait = f"PR WAIT #60 https://github.com/me/repo/pull/60 {self.h}"
        self.ci(2, "CI PENDING run 78 進行中\n")
        self.assertEqual(self.run_merge("check"), wait)
        self.ci(1, f"RUN 78 commit={'d' * 40}\nCI FAIL 78 job=lint\n")
        self.assertEqual(self.run_merge("check"), wait)
        self.ci(1, f"RUN 78 commit={self.h}\nJOB lint failure\nCI FAIL 78 job=lint\n")
        red = {"status": "fail", "sha": "a" * 40, "run": "900", "jobs": ["lint"], "tests": [], "aborts": [], "build": False}
        with mock.patch("main_broken.main_state", return_value=red):
            self.assertEqual(self.run_merge("check"), wait)
        self.assertFalse(self.vf().exists())
        self.assertFalse(any(c[:2] in (("pr", "edit"), ("pr", "comment")) for c in self.calls))

    def test_unknown_mergeable_local_conflict(self):
        self.pr["mergeable"] = "UNKNOWN"
        self.assertNotIn("conflict", self.run_merge(), "UNKNOWN 但本機可合併 → 不當衝突")
        self.write("oh-my-moda/crates/x/src/m.rs", "fn n() {}\n")   # main 改同一檔 → 本機 merge-tree 衝突
        self.commit("main 改同檔")
        self.assertIn(" conflict（與 main 衝突", self.run_merge(), "GitHub UNKNOWN 時以本機 merge-tree 判定")

    def test_unknown_mergeable_local_clean_approves(self):
        """GitHub UNKNOWN、本機 merge-tree 可合併、review PASS → PR APPROVED（2026-12-14 #129 卡在 UNKNOWN）。"""
        self.pr["mergeable"] = "UNKNOWN"
        self.verdict("PASS")
        self.assertEqual(self.run_merge("check"), "PR APPROVED #60")

    def test_user_merge_paths_not_merged(self):
        self.git("checkout", "-q", self.BR, cwd=self.wt)
        self.write("docs/releases/next.md", "x\n", base=self.wt)   # 2026-12-12：task／fix 的 user-merge 只剩策略面與出版文件
        self.h = self.commit("doc", cwd=self.wt)
        self.pr["headRefOid"] = self.h
        self.ci(0, f"RUN 77 commit={self.h}\nCI PASS\n")
        self.verdict("PASS")
        last = self.run_merge()
        self.assertIn("user-merge（敏感路徑：docs/releases/next.md）", last)
        self.assertFalse(self.merged())

    def test_user_merge_path_with_red_ci_rejected_not_user_merge(self):
        """CI 先於分級：碰敏感路徑但 CI 紅燈 → CI FAIL 退回，不交使用者合併（PR #34）。"""
        self.git("checkout", "-q", self.BR, cwd=self.wt)
        self.write("docs/releases/next.md", "x\n", base=self.wt)
        self.h = self.commit("doc", cwd=self.wt)
        self.pr["headRefOid"] = self.h
        self.ci(1, f"RUN 78 commit={self.h}\nCI FAIL lint\n")
        self.verdict("PASS")
        last = self.run_merge()
        self.assertTrue(last.startswith("PR REJECTED #60 CI FAIL（run 78）"), last)
        self.assertNotIn("user-merge", last)


class FixMerge(TaskMerge):
    """fix 分支（出版線修正）走同一流程；merge-guard 另加規則 4。"""
    BR = "RELEASE-v0.2.0-x"

    def test_fix_rule4_rejects_scripts(self):
        self.git("checkout", "-q", self.BR, cwd=self.wt)
        self.write("scripts/x.py", "print(1)\n", base=self.wt)
        self.h = self.commit("scripts", cwd=self.wt)
        self.pr["headRefOid"] = self.h
        self.verdict("PASS")
        last = self.run_merge()
        self.assertTrue(last.startswith("PR REJECTED #60 merge-guard FAIL"), last)
        self.assertIn("改到 .github/ 或 scripts/", self.vf().read_text())

    def test_review_failed_task(self):   # 清單以 Task ID 列項，fix 沿用同一函式，不重複
        pass

    def test_no_record_not_created_on_landing(self):
        """沒有 PR 紀錄（例：使用者自己開的 PR）→ 合入後不憑空建立 <分支>-merge-platform.md（避免被當成積存合併單）。"""
        L.task_record(self.ctx, self.BR).unlink()
        M = self.gh_merge()
        self.pr.update(state="MERGED", mergeCommit={"oid": M})
        self.assertEqual(self.run_merge(), f"PR MERGED #60 {M}")
        self.assertFalse(L.task_record(self.ctx, self.BR).exists())


if __name__ == "__main__":
    unittest.main()
