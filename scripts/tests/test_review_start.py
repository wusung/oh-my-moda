"""scripts/py/review_start.py 的 unittest（step4 CI 先查規則、已判定 Skip）。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import os
import pathlib
import sys
import tempfile
import time
import unittest
from unittest import mock

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import review_start as RS  # noqa: E402
import pr_lib as L  # noqa: E402

H1 = "a" * 40
CI_RULE = "以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。"


class Base(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.ctx = L.Ctx(self.tmp.name)
        self.ctx.coord.mkdir(parents=True)
        self.ctx.handoff.mkdir(parents=True)
        self.ctx.pump_dir.mkdir(parents=True)

    def tearDown(self):
        self.tmp.cleanup()


class Step4CiRule(Base):
    """step4 必須包含 CI 先查規則（batch / task / pr 三種 kind）。"""

    def _ticket_text(self, kind):
        if kind == "batch":
            B = "20261209-1200"
            rows = []
            return RS.ticket(self.ctx, kind, B, "7", H1, self.ctx.coord / ".review" / "PR-7", rows)
        if kind == "task":
            B = "SA-1-swe-1"
            rows = [f"| {B} | {self.ctx.handoff}/{B}-merge-platform.md | PR.diff | 10／5 |"]
            return RS.ticket(self.ctx, kind, B, "7", H1, self.ctx.coord / ".review" / "PR-7", rows)
        B = "pr/quick-test"
        rows = ["| —（pr/* 沒有任務） | — | PR.diff | 10／5 |"]
        return RS.ticket(self.ctx, kind, B, "7", H1, self.ctx.coord / ".review" / "PR-7", rows)

    def test_batch_step4_has_ci_rule(self):
        f = self._ticket_text("batch")
        text = f.read_text(encoding="utf-8")
        self.assertIn(CI_RULE, text)

    def test_task_step4_has_ci_rule(self):
        f = self._ticket_text("task")
        text = f.read_text(encoding="utf-8")
        self.assertIn(CI_RULE, text)

    def test_pr_step4_has_ci_rule(self):
        f = self._ticket_text("pr")
        text = f.read_text(encoding="utf-8")
        self.assertIn(CI_RULE, text)


class StartSkip(Base):
    """start() 在同一 head 已有判定時須 Skip（不開 review tab）。"""

    def test_start_skips_when_verdict_exists(self):
        # 建立已有判定的狀態檔
        (self.ctx.pump_dir / f"review-verdict-7-{H1[:12]}").write_text(f"PASS {H1}\n", encoding="utf-8")
        with mock.patch.object(L, "ensure_commit", return_value=True):
            with self.assertRaises(RS.Skip) as cm:
                RS.start(self.ctx, "pr/quick-test", "7", H1, reserved=False, tok="")
        self.assertIn("已有判定", str(cm.exception))
        self.assertEqual(cm.exception.code, 0)


class ReviewModel(unittest.TestCase):
    """模型順序：OMMD_REVIEW_MODEL → agent-model 旗標檔的 claude-* → 預設。"""

    def _model(self, flag, env=None):
        with tempfile.TemporaryDirectory() as home:
            if flag is not None:
                d = pathlib.Path(home, ".local/state/oh-my-moda")
                d.mkdir(parents=True)
                (d / "agent-model").write_text(flag, encoding="utf-8")
            with mock.patch.dict(os.environ, {"HOME": home, "OMMD_REVIEW_MODEL": env or ""}):
                return RS.review_model()

    def test_order(self):
        self.assertEqual(self._model("claude-sonnet-5-6\n"), "claude-sonnet-5-6")
        self.assertEqual(self._model("claude-sonnet-5-6", "claude-haiku-5-5"), "claude-haiku-5-5")
        self.assertEqual(self._model(None), RS.REVIEW_MODEL_DEFAULT)
        self.assertEqual(self._model("nim/other"), RS.REVIEW_MODEL_DEFAULT)


if __name__ == "__main__":
    unittest.main()
