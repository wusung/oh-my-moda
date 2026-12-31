"""review 判定的「備註」解析（PROC-review-bar-model 第 1 節）與 review 分頁模型（第 2 節）的 unittest。
備註：Reply 內「**備註**」起至 Reply 結尾，不參與判定（Head／Review）、不列 FAIL 清單、不算附帶條件（review_reuse）。
模型：review_start.review_model／launch_cmd；預設 nim/nemotron-3.5-super-120b，環境變數 OMMD_REVIEW_MODEL 覆寫。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_review_note.py'
"""
import os
import pathlib
import re
import sys
import tempfile
import unittest
from unittest import mock

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import pr_lib as L  # noqa: E402
import review_start as RS  # noqa: E402


def setUpModule():
    """不讀本機的 agent-model 旗標檔（測試的預期值是沒有旗標時的預設模型）。"""
    p = mock.patch.object(RS, "agent_model_flag", return_value="")
    p.start()
    unittest.addModuleCleanup(p.stop)

H1 = "a" * 40
ITEM_RE = re.compile(r"^\s*[-*]\s*([^|]+?)\s*\|\s*(實作缺陷|需求待釐清)\s*\|\s*(.*\S.*)$")   # 同 pr_merge.review_failed_task


class NoteParse(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.ctx = L.Ctx(self.tmp.name)
        self.ctx.coord.mkdir(parents=True)
        self.ctx.handoff.mkdir(parents=True)

    def tearDown(self):
        self.tmp.cleanup()

    def review(self, body):
        self.ctx.review_file(7).write_text(f"# PR\n\n## Reply（review 判定寫在此行之後）\n{body}", encoding="utf-8")

    def items(self):
        return [m.groups() for x in L.review_lines(self.ctx, 7) if re.match(r"^\s*[-*]\s", x) for m in [ITEM_RE.match(x)] if m]

    def test_note_items_are_not_fail_items(self):
        """PASS＋備註內有 FAIL 格式的行 → 判定 PASS、清單為空（不解析成 FAIL）。"""
        self.review(f"**Head：** {H1}\n**Review：** PASS\n\n**備註：**\n- SA-1｜實作缺陷｜文件小錯\n- docs/x.md|需求待釐清|設計取捨\n")
        self.assertEqual(L.ticket_head_verdict(self.ctx, 7), (H1, "PASS"))
        self.assertEqual(self.items(), [])
        self.assertFalse(any(re.match(r"^\s*[-*]\s", x) for x in L.review_lines(self.ctx, 7)), "備註的 bullet 不進比對行，不會被算成「無法解析」")

    def test_note_does_not_hide_real_fail_items(self):
        """FAIL 清單仍照常解析；備註行不混入清單。"""
        self.review(f"**Head：** {H1}\n**Review：** FAIL\n- SA-1｜實作缺陷｜真的錯\n\n**備註：**\n- SA-2｜實作缺陷｜備註裡的，不算\n")
        self.assertEqual(L.ticket_head_verdict(self.ctx, 7), (H1, "FAIL"))
        self.assertEqual(self.items(), [("SA-1", "實作缺陷", "真的錯")])

    def test_review_line_inside_note_does_not_count(self):
        """備註內寫 **Review：** FAIL 不改變判定。"""
        self.review(f"**Head：** {H1}\n**Review：** PASS\n\n**備註：**\n**Review：** FAIL\n")
        self.assertEqual(L.ticket_head_verdict(self.ctx, 7), (H1, "PASS"))

    def test_note_before_head_fails_closed(self):
        """備註寫在 Head／Review 之前 → 判定行被截掉 → 判定不成立（fail closed，不會誤判 PASS）。"""
        self.review(f"**備註：**\n- x\n**Head：** {H1}\n**Review：** PASS\n")
        self.assertEqual(L.ticket_head_verdict(self.ctx, 7), ("", ""))

    def test_fenced_note_marker_is_not_a_note(self):
        """fence 內的「**備註」不是備註區；其後的判定仍計。"""
        self.review(f"```\n**備註：**\n```\n**Head：** {H1}\n**Review：** FAIL\n- SA-1｜實作缺陷｜x\n")
        self.assertEqual(L.ticket_head_verdict(self.ctx, 7), (H1, "FAIL"))
        self.assertEqual(self.items(), [("SA-1", "實作缺陷", "x")])

    def test_review_body_drops_note_keeps_rest(self):
        self.review(f"**Head：** {H1}\n**Review：** PASS\n**備註：**\n須處理的字樣只在備註\n")
        body = L.review_body(self.ctx, 7)
        self.assertIn("**Review：** PASS", body)
        self.assertNotIn("須處理", body)

    def test_fmt_states_standard_and_note_section(self):
        """review 分頁的判定格式含判定標準與備註寫法（batch／pr 同）；REVIEW_FMT（lib-roles.sh 同步）一致。"""
        for kind in ("batch", "task", "pr"):
            f = L.review_fmt(kind)
            self.assertIn("判定標準", f)
            self.assertIn("「**備註：**」", f)
            self.assertIn("Grep 查證", f)
        self.assertEqual(L.REVIEW_FMT, L.review_fmt("batch"))


class ReviewModel(unittest.TestCase):
    def test_default_is_nim(self):
        with mock.patch.dict(os.environ, {}, clear=False):
            os.environ.pop("OMMD_REVIEW_MODEL", None)
            self.assertEqual(RS.review_model(), "nim/nemotron-3.5-super-120b")

    def test_env_override_and_blank_falls_back(self):
        with mock.patch.dict(os.environ, {"OMMD_REVIEW_MODEL": "claude-opus-4-1"}):
            self.assertEqual(RS.review_model(), "claude-opus-4-1")
        with mock.patch.dict(os.environ, {"OMMD_REVIEW_MODEL": "  "}):
            self.assertEqual(RS.review_model(), RS.REVIEW_MODEL_DEFAULT)

    def test_invalid_override_raises(self):
        with mock.patch.dict(os.environ, {"OMMD_REVIEW_MODEL": "x; rm -rf ~"}):
            with self.assertRaises(ValueError):
                RS.review_model()

    def test_launch_cmd_carries_explicit_model_before_disallowed(self):
        with mock.patch.dict(os.environ, {}):
            os.environ.pop("OMMD_REVIEW_MODEL", None)
            cmd = RS.launch_cmd("/r/x/review-settings.json")
        self.assertIn("--settings '/r/x/review-settings.json' --model nim/nemotron-3.5-super-120b --disallowedTools '", cmd)
        self.assertTrue(cmd.startswith("env OMMD_AGENT_ROLE=review CLAUDE_MODA_MODEL=nim/nemotron-3.5-super-120b moda "), cmd)
        with mock.patch.dict(os.environ, {"OMMD_REVIEW_MODEL": "claude-haiku-5-5"}):
            cmd = RS.launch_cmd("/r/x/s.json")
        self.assertIn("--model claude-haiku-5-5 ", cmd)
        self.assertNotIn("CLAUDE_MODA_MODEL", cmd)


if __name__ == "__main__":
    unittest.main()
