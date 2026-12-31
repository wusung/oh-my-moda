#!/usr/bin/env -S python3 -I
"""scripts/py/ommd_screen.py：固定底部區判讀（SA-210-ommd-status-fixedbar 驗收表＋plan／多列輸入／權限詢問／回到 shell）。

畫面資料 fixtures/ommd-screen/rc3-*.txt 是 v0.10.0-rc.3（~/.cargo/bin/ommd，210630c58）實際擷取：
rc3-swe-ommd-idle.txt＝`herdr pane read wD:pDM --source recent --lines 40`（2026-12-23 swe-ommd 閒置）；
其他＝沙盒 tmux 120x40（暫存 HOME、OMMD_TMPDIR=/dev/null、127.0.0.1 模型 stub、`--name D-119-swe-ommd`）`tmux capture-pane -p`。
"""
import importlib.util
import subprocess
import sys
import unittest
from pathlib import Path

ME = Path(__file__).resolve().parents[1] / "py" / "ommd_screen.py"
FIX = Path(__file__).resolve().parent / "fixtures" / "ommd-screen"
_spec = importlib.util.spec_from_file_location("ommd_screen", ME)
S = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(S)

DIV = "─" * 120
MODE = "⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents"


def fx(name):
    return (FIX / name).read_text(encoding="utf-8")


def cli(*args, stdin=""):
    return subprocess.run([sys.executable, "-I", str(ME), *args], input=stdin, capture_output=True, text=True,
                          timeout=30, check=False)


class Table(unittest.TestCase):
    """交接單「結論」表五列。"""

    def test_1_swe_ommd_current_idle(self):
        self.assertEqual(S.status(fx("rc3-swe-ommd-idle.txt")), "idle")

    def test_2_new_idle(self):
        self.assertEqual(S.status(fx("rc3-idle.txt")), "idle")

    def test_3_new_working_thinking(self):
        self.assertIn("✻ Thinking…", fx("rc3-working.txt"))
        self.assertEqual(S.status(fx("rc3-working.txt")), "working")

    def test_4_new_idle_with_draft(self):
        self.assertIn("[D-119-swe-ommd] ❯ draft text", fx("rc3-idle-draft.txt"))
        self.assertEqual(S.status(fx("rc3-idle-draft.txt")), "idle")

    def test_5_old_idle_is_legacy(self):
        for scr in ("xx\n[D-119-swe-ommd] ❯ \n", "xx\n[x] > \n",
                    "xx\n[x] ❯ ⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents\n",
                    "xx\n❯ ⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents\n"):
            with self.subTest(scr=scr):
                self.assertEqual(S.status(scr), "legacy")


class Extra(unittest.TestCase):
    def test_plan_mode_line(self):
        self.assertTrue(fx("rc3-idle-plan.txt").rstrip().endswith("⏸ plan mode on · (shift+tab to cycle) esc to interrupt 0 agents"))
        self.assertEqual(S.status(fx("rc3-idle-plan.txt")), "idle")
        self.assertEqual(S.status(fx("rc3-working-plan.txt")), "working")

    def test_multiline_input(self):
        self.assertEqual(S.status(fx("rc3-idle-multiline.txt")), "idle")
        self.assertEqual(S.status(fx("rc3-working-multiline.txt")), "working")
        self.assertEqual(S.status(fx("rc3-working-draft.txt")), "working")

    def test_permission_prompt(self):
        self.assertEqual(S.status(fx("rc3-blocked.txt")), "blocked")
        answered = fx("rc3-blocked.txt").replace("Allow this action? [y/n]:", "Allow this action? [y/n]: y")
        self.assertEqual(S.status(answered), "working")   # 已回答、進度列仍有字

    def test_back_to_shell_is_legacy(self):
        self.assertEqual(S.status(fx("rc3-shell.txt")), "legacy")

    def test_synthetic_layouts(self):
        cases = {
            "idle, 多列狀態列、goal 後綴": (["out", "", DIV, "[x] ❯", DIV, "~/w", "ctx 3%", MODE + "  goal: x"], "idle"),
            "working, 多列輸入": (["out", "✻ Thinking… (1s · ↓ 2.1k tokens)", DIV, "[x] ❯ a", "      b", "      c", DIV, "~/w", MODE], "working"),
            "只剩一條分隔線（畫面太短）": ([DIV, "~/w", MODE], "working"),
            "底部區在畫面最上方": ([DIV, "[x] ❯", DIV, "~/w", MODE], "idle"),
            "尾端空白列": (["", "", DIV, "[x] ❯", DIV, "~/w", MODE, "", "  "], "idle"),
            "權限詢問中間隔空白列": (["Allow this action? [y/n]:", "", "✻ Thinking…", DIV, "[x] ❯", DIV, "~/w", MODE], "blocked"),
            "輸入列中短的 ─ 不算分隔線": (["", DIV, "[x] ❯ a", "──", DIV, "~/w", MODE], "idle"),
        }
        for name, (lines, want) in cases.items():
            with self.subTest(name=name):
                self.assertEqual(S.status("\n".join(lines)), want)

    def test_mode_line_must_be_last_nonblank(self):
        self.assertEqual(S.status("\n".join(["", DIV, "[x] ❯", DIV, MODE, "SH> "])), "legacy")
        self.assertEqual(S.status(""), "legacy")

    def test_code_review_mode_line_is_idle(self):
        """D-139：` · code-review 40s` / ` · review 40s` 審查執行中，提示列仍可輸入、背景 agent 仍 idle → 判 idle。

        Lead 裁決：review 獨立存在不得導致 working（與背景 agent idle 不一致）；只有 progress 列有字或 esc to interrupt 才為 working。
        """
        MODE_REVIEW = "⏵⏵ (shift+tab to cycle) · 0 agents · code-review 40s"
        MODE_REVIEW_SHORT = "⏵⏵ (shift+tab to cycle) · 0 agents · review 40s"
        cases = {
            "code-review 40s，無進度列、無 esc": (["", DIV, "[x] ❯", DIV, "~/w", MODE_REVIEW], "idle"),
            "review 40s，無進度列、無 esc": (["", DIV, "[x] ❯", DIV, "~/w", MODE_REVIEW_SHORT], "idle"),
            "code-review 40s + 進度列（working 來自進度列，非 review）": (["out", "✻ Thinking…", DIV, "[x] ❯", DIV, "~/w", MODE_REVIEW], "working"),
        }
        cases["截斷在審查後綴中間"] = (["", DIV, "[x] ❯", DIV, "~/w", "  ⏵⏵ accept edits on (shift+tab to cycle) · code-rev…"], "idle")
        for name, (lines, want) in cases.items():
            with self.subTest(name=name):
                self.assertEqual(S.status("\n".join(lines)), want)


class Cli(unittest.TestCase):
    def test_status(self):
        r = cli("status", stdin=fx("rc3-working.txt"))
        self.assertEqual((r.returncode, r.stdout), (0, "working\n"))
        self.assertEqual(cli("status", stdin="[x] > \n").stdout, "legacy\n")

    def test_fixedbar(self):
        self.assertEqual(cli("fixedbar", stdin=fx("rc3-working.txt")).returncode, 0)
        self.assertEqual(cli("fixedbar", stdin=fx("rc3-shell.txt")).returncode, 1)
        self.assertEqual(cli("fixedbar", stdin="[x] ❯ \n").returncode, 1)

    def test_usage(self):
        self.assertEqual(cli().returncode, 2)
        self.assertEqual(cli("bogus").returncode, 2)


if __name__ == "__main__":
    unittest.main()
