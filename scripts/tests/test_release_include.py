"""release_include.py：release-plan.sh --include 的 sha 納入生效檢查（2026-12-20 RELEASE-sha-include-silent）。"""
import os
import shutil
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.append(os.path.join(HERE, "..", "py"))
import release_include as RI  # noqa: E402

SHA = "79276fb91d328a652281b848d44a754ecdaea1de"
PICKS = """PLAN-SOURCE /tmp/x/next.md
PLAN-PICKS v0.8.0-rc.9 基底=v0.8.0-rc.8@00525cb 切點=main@710ece3（merge-base v0.8.0-rc.8 main） release/v0.8.0@9849181（＝基底）
  本線任務：D-055
  PICK   3bdbe3c D-055｜Merge pull request #467 from wusung/D-055-swe-20261926
  MERGE  D-062-backport-v0.8.0@d4a9843 D-062｜backport，取代 481b607 b95407b
  SKIP   79276fb MAIN-CI-fail-cd682be20296｜計畫略過｜Merge pull request #460
  SKIP   cd3a314 D-059｜不屬本線（開放線）｜Merge pull request #478
PLAN-PICKS v0.8.0 picks=2 reverts=0 skipped=2
PLAN-PICKS v0.9.0-rc.1 開放線（切分支；切下去即凍結，寫切點紀錄）基底=main@e938ab6 切點=main@e938ab6
  任務：SA-122
PLAN-PICKS v0.9.0 picks=0 reverts=0 skipped=0（開放線 rc.1 從 main 切；計畫略過不適用）
PLAN-PICKS v0.6.1-rc.1 hotfix 基底=v0.6.0@1234567 切點=main@1234567（每個 rc 從 v0.6.0 重建）
  任務：SA-1
PLAN-PICKS v0.6.1 picks=1 reverts=0 skipped=0
"""


class T(unittest.TestCase):
    def setUp(self):
        self.secs = RI.sections(PICKS)
        self.tags = {"0.6.0", "0.5.0"}

    def test_sections(self):
        self.assertEqual(sorted(self.secs), ["0.6.1", "0.8.0", "0.9.0"])
        self.assertEqual(self.secs["0.8.0"][0], "pending")
        self.assertEqual(self.secs["0.9.0"][0], "open")
        self.assertEqual(self.secs["0.6.1"][0], "hotfix")
        self.assertIn("PICK   3bdbe3c D-055｜Merge pull request #467 from wusung/D-055-swe-20261926", self.secs["0.8.0"][1])

    def test_pick_ok(self):
        self.assertEqual(RI.judge("3bdbe3c0000", "0.8.0", self.secs, self.tags), (True, "v0.8.0 下一個 rc 挑此合併"))

    def test_backport_cover_ok(self):
        ok, why = RI.judge("b95407b98b51", "0.8.0", self.secs, self.tags)
        self.assertTrue(ok)
        self.assertIn("D-062-backport-v0.8.0@d4a9843", why)

    def test_still_skipped_fails_with_reason(self):
        self.assertEqual(RI.judge(SHA[:12], "0.8.0", self.secs, self.tags), (False, "v0.8.0 仍不挑此合併（計畫略過）"))

    def test_not_listed_means_in_base(self):
        self.assertEqual(RI.judge("aaaaaaa00000", "0.8.0", self.secs, self.tags), (True, "已在 v0.8.0 基底"))

    def test_open_and_future_ok(self):
        self.assertTrue(RI.judge(SHA[:12], "0.9.0", self.secs, self.tags)[0])
        self.assertTrue(RI.judge(SHA[:12], "0.10.0", self.secs, self.tags)[0])

    def test_hotfix_final_abandoned_fail(self):
        self.assertFalse(RI.judge(SHA[:12], "0.6.1", self.secs, self.tags)[0])
        self.assertEqual(RI.judge(SHA[:12], "0.6.0", self.secs, self.tags)[0], False)
        ok, why = RI.judge(SHA[:12], "0.7.0", self.secs, self.tags)   # 放棄的線：--plan-picks 沒有此線
        self.assertFalse(ok)
        self.assertIn("不是待正式線", why)

    def test_plan_with_replaces_include_field(self):
        d = tempfile.mkdtemp(prefix="relinc-")
        try:
            p = os.path.join(d, "next.md")
            with open(p, "w", encoding="utf-8") as fh:
                fh.write("# 計畫\n\n**版號：** 0.9.0\n**納入：** D-035@0.8.0\n**略過：** 62b367211db6\n")
            got = RI.plan_with(p, ["D-035@0.8.0", SHA[:12] + "@0.8.0"])
            self.assertEqual(got.count("**納入：**"), 1)
            self.assertIn(f"**納入：** D-035@0.8.0 {SHA[:12]}@0.8.0", got)
            self.assertIn("**略過：** 62b367211db6", got)
            self.assertNotIn("納入", RI.plan_with(p, []))
            self.assertIn("**納入：** X-1", RI.plan_with(os.path.join(d, "none.md"), ["X-1"]))
        finally:
            shutil.rmtree(d, ignore_errors=True)

    def test_main_duplicate_sha_fails_before_git(self):
        import io
        from contextlib import redirect_stdout
        buf = io.StringIO()
        with redirect_stdout(buf):
            rc = RI.main(["--root", "/nonexistent", "--plan", "/nonexistent", f"{SHA[:12]}@0.8.0", f"{SHA[:12]}@0.9.0"])
        self.assertEqual(rc, 1)
        self.assertIn("同一合併同時納入 v0.8.0 與 v0.9.0", buf.getvalue())

    def test_main_no_sha_tokens_noop(self):
        self.assertEqual(RI.main(["--root", "/nonexistent", "--plan", "/nonexistent", "D-035@0.8.0"]), 0)


class PlanPicksFailClosed(unittest.TestCase):
    """release.sh --plan-picks 失敗、逾時、輸出不完整 → PlanPicksError（review PR-496：不可靜默 PLAN OK）。"""

    def _run(self, fake):
        import subprocess
        from unittest import mock
        with mock.patch.object(RI.subprocess, "run", side_effect=fake):
            return RI.run_plan_picks("/nonexistent", "plan\n")

    def test_nonzero_exit(self):
        import subprocess
        fake = lambda *a, **k: subprocess.CompletedProcess(a, 1, "PLAN-SOURCE x\n", "boom")
        with self.assertRaises(RI.PlanPicksError):
            self._run(fake)

    def test_missing_plan_source(self):
        import subprocess
        fake = lambda *a, **k: subprocess.CompletedProcess(a, 0, "PLAN-PICKS v0.9.0 picks=0\n", "")
        with self.assertRaises(RI.PlanPicksError):
            self._run(fake)

    def test_timeout(self):
        import subprocess
        def fake(*a, **k):
            raise subprocess.TimeoutExpired("release.sh", 900)
        with self.assertRaises(RI.PlanPicksError):
            self._run(fake)

    def test_ok(self):
        import subprocess
        fake = lambda *a, **k: subprocess.CompletedProcess(a, 0, "PLAN-SOURCE x\nPLAN-PICKS v0.8.0 picks=1\n", "")
        self.assertIn("PLAN-PICKS", self._run(fake))

    def test_main_reports_plan_fail(self):
        import io
        from contextlib import redirect_stdout
        from unittest import mock
        buf = io.StringIO()
        with mock.patch.object(RI.MM, "merges", return_value=[(SHA, "", "task")]), \
             mock.patch.object(RI.L, "Ctx", return_value=None), \
             mock.patch.object(RI, "plan_with", return_value="plan\n"), \
             mock.patch.object(RI, "run_plan_picks", side_effect=RI.PlanPicksError("exit 1")), \
             redirect_stdout(buf):
            rc = RI.main(["--root", "/nonexistent", "--plan", "/nonexistent", f"{SHA[:12]}@0.8.0"])
        self.assertEqual(rc, 1)
        last = buf.getvalue().strip().splitlines()[-1]
        self.assertTrue(last.startswith("PLAN FAIL"), last)
        self.assertIn("release.sh --plan-picks 失敗", last)

if __name__ == "__main__":
    unittest.main()
