"""promote_gate.py＋line_verdict.py：本線 PM 判定 PASS（RELEASE-backport-ids Scope 2；D-180 backlog In Progress、v0.10.0-rc.6 已判 PASS）。

暫存 repo／deployed.json 沿用 test_promote_gate.GateTest 的輔助方法（只借方法，不繼承，避免重跑那邊的測試）。
"""
import os
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.append(HERE)
sys.path.append(os.path.join(HERE, "..", "py"))
import line_verdict as lv  # noqa: E402
import promote_gate as pg  # noqa: E402
import test_promote_gate as tpg  # noqa: E402

RC = tpg.RC                 # v9.2.0-rc.1
T0 = tpg.T0
PM_PASS = f"## v9.2.0-rc.1（部署 abcdef12）\n\nqa 實測 PASS 3。\n\n## PM 判定（2026-12-23，{RC} abcdef12）\n\n**只適用 v9.2.0 線：PASS。**\n\nACCEPTANCE PASS\n"


class LineVerdictText(unittest.TestCase):
    def test_last_section_for_line_must_be_pm_pass(self):
        self.assertEqual(lv.line_pass(PM_PASS, "9.2.0"), ([RC], ["abcdef12"]))
        self.assertIsNone(lv.line_pass(PM_PASS, "9.1.0"))                       # 他線的判定不算
        self.assertIsNone(lv.line_pass(PM_PASS.replace("ACCEPTANCE PASS", "ACCEPTANCE FAIL"), "9.2.0"))
        self.assertIsNone(lv.line_pass(PM_PASS + "\n## 重驗（v9.2.0-rc.2）\n\nQA 實測：FAIL\n", "9.2.0"))   # 之後本線重驗未判定
        self.assertIsNone(lv.line_pass(PM_PASS + "\n## PM 撤回判定（v9.2.0-rc.1）\n\nACCEPTANCE WITHDRAWN\n", "9.2.0"))
        self.assertIsNone(lv.line_pass(PM_PASS.split("## PM 判定")[0], "9.2.0"))   # 只有 qa 段、PM 未判定
        self.assertEqual(lv.line_pass(PM_PASS + "\n## PM 判定（v9.3.0-rc.1）\n\nACCEPTANCE FAIL\n", "9.2.0")[0], [RC])   # 他線後來的判定不影響本線


class GateLineVerdict(unittest.TestCase):
    setUp = tpg.GateTest.setUp
    git = tpg.GateTest.git
    commit = tpg.GateTest.commit
    setst = tpg.GateTest.setst
    rc = tpg.GateTest.rc

    def acc(self, text):
        d = os.path.join(self.t, "acc")
        os.makedirs(d, exist_ok=True)
        if text is not None:
            with open(os.path.join(d, "SA-1.md"), "w", encoding="utf-8") as f:
                f.write(text)
        return d

    def check(self, acc, kind="mainline", hsh="abcdef12"):
        return pg.check(self.repo, "9.2.0", RC, hsh, self.stamp, kind, ["SA-1"], acc=acc)

    def test_in_progress_with_line_pm_pass_ok(self):
        self.setst(T0 - 500, "SA-1", "In Progress")
        self.rc(T0, T0)
        self.assertEqual(self.check(self.acc(PM_PASS)), f"OK {RC[1:]} abcdef12")

    def test_undecided_still_waits(self):
        self.setst(T0 - 500, "SA-1", "In Progress")
        self.rc(T0, T0)
        self.assertEqual(self.check(self.acc(None)), "WAIT v9.2.0 任務尚未驗收判定：SA-1")                  # 沒有驗收檔
        self.assertEqual(self.check(self.acc(PM_PASS.split("## PM 判定")[0])), "WAIT v9.2.0 任務尚未驗收判定：SA-1")   # qa PASS、PM 未判

    def test_wrong_commit_in_heading_waits(self):
        self.setst(T0 - 500, "SA-1", "In Progress")
        self.rc(T0, T0)
        self.assertTrue(self.check(self.acc(PM_PASS.replace(" abcdef12）", " 0123456789a）")), hsh="fedcba98").startswith("WAIT "))

    def test_pass_for_other_tree_rc_waits(self):
        self.setst(T0 - 500, "SA-1", "In Progress")
        self.git(T0 - 400, "tag", "-a", "v9.2.0-rc.0", "-m", "舊 rc")
        self.setst(T0 - 300, "SA-2", "Done")                    # tree 改變
        self.rc(T0, T0)
        old = PM_PASS.replace(RC, "v9.2.0-rc.0").replace(" abcdef12", "")
        self.assertTrue(self.check(self.acc(old)).startswith("WAIT v9.2.0 任務尚未驗收判定"))

    def test_hotfix_ignores_line_pass(self):
        self.setst(T0 - 500, "SA-1", "In Progress")
        self.rc(T0, T0)
        self.assertTrue(self.check(self.acc(PM_PASS), kind="hotfix").startswith("WAIT v9.2.0 任務尚未 Done"))

    def test_reads_committed_acceptance_from_ref(self):
        self.rows["SA-1"][2] = "In Progress"
        p = os.path.join(self.repo, "oh-my-moda", "docs", "acceptance")
        os.makedirs(p)
        with open(os.path.join(p, "SA-1.md"), "w", encoding="utf-8") as f:
            f.write(PM_PASS)
        self.commit(T0 - 500, "PM 判定")
        self.rc(T0, T0)
        self.assertEqual(self.check(None), f"OK {RC[1:]} abcdef12")


if __name__ == "__main__":
    unittest.main()
