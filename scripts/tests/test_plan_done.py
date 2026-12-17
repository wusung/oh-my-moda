"""scripts/py/plan_done.py：規劃完成標記判定（lib-release.sh plan_review_done）。"""
import pathlib
import sys
import unittest

sys.path.append(str(pathlib.Path(__file__).resolve().parents[1] / "py"))
import plan_done  # noqa: E402


class PlanDone(unittest.TestCase):
    def test_marks(self):
        self.assertTrue(plan_done.done("x\n## Reply\n**規劃完成：** v0.7.0\n"))
        self.assertTrue(plan_done.done("## Reply\n- **規劃完成：2026-12-17**\n"), "日期寫在粗體內")
        self.assertTrue(plan_done.done("## Reply\n**規劃完成:** ok\n"))
        self.assertTrue(plan_done.done("## Reply\n**規劃完成：2026-12-17 09:30**\n"))
        self.assertFalse(plan_done.done("## Reply\n**規劃完成：尚未，待補測試**\n"), "PR #257 review：粗體內非日期文字不算")
        self.assertFalse(plan_done.done("## Reply\n**規劃完成：\n"), "沒有結尾 **")
        self.assertFalse(plan_done.done("**規劃完成：** 在 Reply 之前\n## Reply\n尚未\n"))
        self.assertFalse(plan_done.done("## Reply\n> **規劃完成：** 引用\n"))
        self.assertFalse(plan_done.done("## Reply\n```\n**規劃完成：** 範例\n```\n"))
        self.assertFalse(plan_done.done("## Reply\n**規劃完成：** 舊\n## Reply\n新一輪\n"), "只看最後一個 Reply 區")


if __name__ == "__main__":
    unittest.main()
