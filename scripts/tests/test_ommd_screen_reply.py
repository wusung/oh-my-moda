#!/usr/bin/env -S python3 -I
"""scripts/py/ommd_screen.py：模型回覆中的核准詢問字樣不判為 blocked（D-214，coordinator 單）。

D-214 起互動模式即時顯示回覆，串流中回覆停在底部區上方；回覆的第一列或最後一列剛好是
`Allow this action? [y/n]:` 時，舊判讀（以該句結尾就算）在串流中誤判 blocked。
分辨：approval_prompt.rs 的問題行在第 0 欄；回覆第一列以 `● ` 開頭、後續列縮排 2 格。
真正的詢問（新選單、舊 `[y/n]`、窄畫面折行、沒有底部區的退回格式）仍須判 blocked。
"""
import importlib.util
import unittest
from pathlib import Path

ME = Path(__file__).resolve().parents[1] / "py" / "ommd_screen.py"
FIX = Path(__file__).resolve().parent / "fixtures" / "ommd-screen"
_spec = importlib.util.spec_from_file_location("ommd_screen", ME)
S = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(S)

ASK = "Allow this action? [y/n]:"
OLD_MODE = "⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents"
NEW_IDLE = "  ⏸ manual mode on (shift+tab to cycle)"
NEW_BUSY = "  ⏸ manual mode on (shift+tab to cycle) · esc to interrupt"
REPLIES = {   # 回覆列（D-214 render：第一列 `● `、續列兩格縮排）
    "最後一列": ["● 舊版的核准詢問長這樣：", "  Allow this action? [y/n]:"],
    "第一列": ["● Allow this action? [y/n]:", "  是舊版的詢問列"],
    "整則只有這句": ["● Allow this action? [y/n]:"],
    "列尾": ["● 畫面會問", "  please answer Allow this action? [y/n]:"],
    "中間列": ["● 範例：", "  Allow this action? [y/n]:", "  回答 y 才會執行"],
}


def bar(cols, progress, mode, body, gap=True):
    """固定底部區畫面：對話區、（空白列）、進度列、上分隔線、輸入列、下分隔線、狀態列、模式列。"""
    div = "─" * cols
    return "\n".join(["> go", *body, *([""] if gap else []), progress, div, "❯", div, "~/w", mode]) + "\n"


def fx(name):
    return (FIX / name).read_text(encoding="utf-8")


class RealAsk(unittest.TestCase):
    """真正的詢問不得漏判。"""

    def test_fixtures_blocked(self):
        for name in ("rc3-blocked.txt", "d198-blocked-20.txt", "d198-blocked-queued-58.txt",
                     "req316-spec-narrow-18x8.txt", "req316-spec-bash-100.txt", "req316-spec-draft-queued-58.txt",
                     "req316-spec-overflow-40x10.txt"):
            with self.subTest(name=name):
                self.assertEqual(S.status(fx(name)), "blocked")

    def test_real_old_ask_starts_at_column_0(self):
        """實際擷取的舊格式詢問列都在第 0 欄（含 20 欄折行、18 欄退回格式的第一列）。"""
        for name, row in (("rc3-blocked.txt", ASK), ("d198-blocked-queued-58.txt", ASK),
                          ("d198-blocked-20.txt", "Allow this action? ["),
                          ("req316-spec-narrow-18x8.txt", "Allow this action?")):
            with self.subTest(name=name):
                self.assertIn(row, fx(name).split("\n"))

    def test_built_old_ask_blocked(self):
        ask = ["● Bash(touch x)", "", "Permission required for: Execute bash command: touch x", ASK]
        for prog, mode in (("✻ Thinking…", OLD_MODE), ("✻ Thinking…", NEW_BUSY), ("", NEW_BUSY)):
            with self.subTest(prog=prog, mode=mode):
                self.assertEqual(S.status(bar(80, prog, mode, ask)), "blocked")

    def test_wrapped_ask_blocked(self):
        for cols in range(20, 25):
            body = ["● Bash(touch x)", ASK[:cols], ASK[cols:]]
            with self.subTest(cols=cols):
                self.assertEqual(S.status(bar(cols, "✻ Thinking…", OLD_MODE[:cols - 2] + "…", body)), "blocked")

    def test_legacy_narrow_ask_blocked(self):
        for scr in ("● Bash(touch x)\nAllow this action?\n [y/n]:\n", "x\n" + ASK + "\n"):
            with self.subTest(scr=scr):
                self.assertEqual(S.status(scr), "blocked")


class ReplyQuotesAsk(unittest.TestCase):
    """回覆中出現詢問字樣：串流中 working、結束後 idle。"""

    def test_streaming_is_working(self):
        for label, body in REPLIES.items():
            for gap in (True, False):   # 有空白列，或暫時區緊接在進度列上方
                for prog, mode in (("✻ Thinking…", OLD_MODE), ("✻ Thinking…", NEW_BUSY), ("", NEW_BUSY)):
                    with self.subTest(label=label, gap=gap, mode=mode, prog=prog):
                        self.assertEqual(S.status(bar(80, prog, mode, body, gap)), "working")

    def test_finished_is_idle(self):
        for label, body in REPLIES.items():
            for mode in (OLD_MODE, NEW_IDLE):
                with self.subTest(label=label, mode=mode):
                    self.assertEqual(S.status(bar(80, "", mode, body)), "idle")

    def test_narrow_reply_wrapped_not_blocked(self):
        """20～24 欄：回覆列折行（上一列滿欄）接回後也不是從第 0 欄起的詢問。"""
        for cols in range(20, 25):
            for row in ("● " + ASK, "  " + ASK):
                body = [row[:cols], "  " + row[cols:]] if row.startswith("●") else [row[:cols], row[cols:]]
                with self.subTest(cols=cols, row=row):
                    self.assertEqual(S.status(bar(cols, "✻ Thinking…", OLD_MODE[:cols - 2] + "…", body)), "working")
                    self.assertEqual(S.status(bar(cols, "", OLD_MODE[:cols - 2] + "…", body)), "idle")

    def test_legacy_reply_not_blocked(self):
        """沒有底部區（小於 20 欄或逐行模式）時回覆最後一列是該句：legacy，不是 blocked。"""
        for body in REPLIES.values():
            with self.subTest(body=body):
                self.assertEqual(S.status("> go\n" + "\n".join(body) + "\n"), "legacy")


if __name__ == "__main__":
    unittest.main()
