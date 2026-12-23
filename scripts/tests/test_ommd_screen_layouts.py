#!/usr/bin/env -S python3 -I
"""scripts/py/ommd_screen.py：窄畫面截斷（SA-210-ommd-screen-narrow）、名稱在上分隔線（D-195）、排隊區（D-198）、新模式列（D-216）。

合成畫面依產品原始碼排版（唯讀參考）：bottom_bar/layout.rs compose／fit（截到欄寬－1、以 … 結尾）、
bottom_bar/divider.rs top（`─…─ <名稱> ─`，名稱過長截斷）、render.rs mode_indicator／fixed_bottom_status（舊模式列）、
REQ-315 FR-315-10（新模式列）、D-198 分支 bottom_bar/queue.rs（排隊區，最後一列 `  ⎿  Queued`）。
實際擷取（fixtures/ommd-screen）：
  rc6-swe-ommd-idle-55col.txt＝2026-12-23 20:26 `herdr pane read wD:pDM --source recent --lines 40`（swe-ommd 閒置，
    ommd 0.10.0-rc.6，55 欄，模式列 `… esc t…`）；
  d198-*.txt＝D-198 分支建置（ommd-sandbox/d198-final，含 D-195）沙盒 tmux（暫存 HOME、OMMD_TMPDIR=/dev/null、
    127.0.0.1 模型 stub、`--name`）`tmux capture-pane -p`；寬度見檔名（無標示＝100 欄）。
    d198-blocked-20.txt／d198-answered-20.txt＝2026-12-23 21:14 同一建置、同一沙盒作法（ommd-sandbox/coord-screen/run3，
    `--model moda`、manual 模式、stub 回 bash tool_use）20 欄：詢問列折成 `Allow this action? [`＋`y/n]:`；回答 y 後。
"""
import importlib.util
import unittest
from pathlib import Path

ME = Path(__file__).resolve().parents[1] / "py" / "ommd_screen.py"
FIX = Path(__file__).resolve().parent / "fixtures" / "ommd-screen"
_spec = importlib.util.spec_from_file_location("ommd_screen", ME)
S = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(S)

LABELS = {"manual": None, "plan": "⏸ plan mode on", "accept": "⏵⏵ accept edits on", "auto": "⏵⏵ auto mode on",
          "dontask": "⏵⏵ don't ask on", "bypass": "⏵⏵ bypass permissions on"}
NAMES = (None, "D-154-swe-ommd", "中文會話名稱-SA-210-ommd-screen-narrow-with-a-very-long-suffix")
PROGRESS = "✻ Thinking… (7s · ↓ 0.0k tokens)"
ASK = "Allow this action? [y/n]:"
GOAL = "  goal: finish SA-210 (3 turns)"


def fit(s, cols):
    """layout.rs fit：console::truncate_str(s, cols-1, "…")。"""
    if S.width(s) <= cols - 1:
        return s
    out, used = "", 0
    for c in s:
        used += S.width(c)
        if used > cols - 2:
            break
        out += c
    return out + "…"


def wrap(row, cols):
    """終端自動折行：依顯示寬度（中文 2 欄）每 cols 欄折一列；全形字放不下時移到下一列。"""
    out, cur, used = [], "", 0
    for c in row:
        w = S.width(c)
        if used + w > cols:
            out.append(cur)
            cur, used = "", 0
        cur += c
        used += w
    return out + [cur]


def top_divider(name, cols):
    """divider.rs top。"""
    if not name:
        return "─" * cols
    room = cols - 3
    if S.width(name) > room:
        while name and S.width(name) + 1 > room:
            name = name[:-1]
        name += "…"
    return "─" * (cols - S.width(name) - 3) + f" {name} ─"


def old_mode(mode, agents=0):
    base = f"(shift+tab to cycle) esc to interrupt {agents} agents"
    return f"{LABELS[mode]} · {base}" if LABELS[mode] else f"⏵⏵ {base}"


def new_mode(mode, working, agents=0):
    label = LABELS[mode] or "⏸ manual mode on"
    line = f"  {label} (shift+tab to cycle)" + (" · esc to interrupt" if working else "")
    return line + (f" · {agents} agent{'' if agents == 1 else 's'}" if agents else "")


def screen(cols, state, mode_line, name=None, name_on_divider=True, queue=(), status_rows=("~/work  moda  ctx 0%",),
           ask=ASK):
    """state：idle｜working｜blocked。name_on_divider=False＝D-195 之前（名稱在輸入列 `[名稱] ❯`）。
    對話區（含 25 欄的詢問列）由終端依欄寬折行；底部區各列由產品截斷（fit），不折行。"""
    talk = ["● earlier answer", "", "● Bash(touch x)", "Permission required for: bash 中文 touch x", ask] \
        if state == "blocked" else ["● earlier answer", ""]
    rows = [part for row in talk for part in wrap(row, cols)] + [""] * 3
    if queue:
        rows += [f"> {q}" for q in queue] + ["  ⎿  Queued"]
    rows.append(fit(PROGRESS, cols) if state != "idle" else "")
    rows.append(top_divider(name if name_on_divider else None, cols))
    rows.append("❯" if name_on_divider or not name else f"[{name}] ❯")
    rows.append("─" * cols)
    rows += [fit(r, cols) for r in status_rows]
    rows.append(fit(mode_line, cols))
    return "\n".join(rows) + "\n"


def fx(name):
    return (FIX / name).read_text(encoding="utf-8")


class WidthSweep(unittest.TestCase):
    """SA-210-ommd-screen-narrow 驗收：20～140 欄逐欄，各模式的閒置／工作中／等待核准，新舊格式。"""

    def _sweep(self, line_of, layouts):
        bad = []
        for cols in range(20, 141):
            for mode in LABELS:
                for state in ("idle", "working", "blocked"):
                    for name, on_div in layouts:
                        got = S.status(screen(cols, state, line_of(mode, state), name, on_div))
                        if got != state:
                            bad.append((cols, mode, state, name, on_div, got))
        self.assertEqual(bad[:5], [], f"判錯 {len(bad)} 筆")

    def test_old_format_name_in_prompt(self):   # v0.10.x（D-195 之前）
        self._sweep(lambda m, s: old_mode(m), [(None, False), ("D-110-swe-ommd", False)])

    def test_old_format_name_on_divider(self):  # D-195 合入、D-216 之前
        self._sweep(lambda m, s: old_mode(m, 2), [(n, True) for n in NAMES])

    def test_new_format(self):                  # D-216
        self._sweep(lambda m, s: new_mode(m, s != "idle"), [(n, True) for n in NAMES])

    def test_new_format_agents_and_goal(self):
        self._sweep(lambda m, s: new_mode(m, s != "idle", 1) + GOAL, [(NAMES[1], True)])
        self._sweep(lambda m, s: new_mode(m, s != "idle", 2), [(NAMES[2], True)])
        self._sweep(lambda m, s: old_mode(m, 3) + GOAL, [(NAMES[1], True)])

    def test_with_queue(self):                  # D-198：排隊區在進度列正上方
        bad = []
        for cols in range(20, 141, 7):
            for state in ("working", "blocked"):
                for line in (old_mode("bypass"), new_mode("bypass", True)):
                    scr = screen(cols, state, line, NAMES[1], queue=("hell world", "second msg"))
                    if S.status(scr) != state:
                        bad.append((cols, state, line))
        self.assertEqual(bad, [])

    def test_narrow_ask_is_really_wrapped(self):
        """掃描確實涵蓋折行：20～24 欄時詢問列折成兩列，最後一列不是完整詢問。"""
        for cols in range(20, 25):
            rows = screen(cols, "blocked", new_mode("manual", True)).split("\n")
            self.assertNotIn(ASK, rows)
            self.assertIn(ASK[:cols], rows)
            self.assertIn(ASK[cols:], rows)
        self.assertIn(ASK, screen(25, "blocked", new_mode("manual", True)).split("\n"))

    def test_narrow_answered_ask_not_blocked(self):
        bad = [(cols, ans) for cols in range(20, 41) for ans in (" y", " n")
               if S.status(screen(cols, "blocked", new_mode("manual", True), ask=ASK + ans)) != "working"]
        self.assertEqual(bad, [])

    def test_narrow_ask_needs_full_previous_row(self):
        """上一列沒滿欄（不是折行）就不接回。"""
        for prev in ("Allow this action? ", "Allow this [", "x" * 19):
            scr = "\n".join(["out", prev, ASK[20:], "", "─" * 20, "❯", "─" * 20, "~/w", fit(old_mode("manual"), 20)])
            with self.subTest(prev=prev):
                self.assertEqual(S.status(scr), "idle")

    def test_narrow_mode_line_is_really_truncated(self):
        """掃描確實涵蓋截斷：20 欄時每種模式列都以 … 結尾，現行（截斷前）的 MODE 比對無法辨識。"""
        for mode in LABELS:
            for line in (old_mode(mode), new_mode(mode, False), new_mode(mode, True)):
                cut = fit(line, 20)
                self.assertTrue(cut.endswith("…"), cut)
                self.assertFalse(S.OLD_MODE_RE.match(cut) or S.NEW_MODE_RE.match(cut), cut)
                self.assertEqual(S.mode_line(cut)[0], True, cut)


class NewModeLine(unittest.TestCase):
    """D-216 交接單的表：每一列的閒置、工作中、等待核准；新格式的 esc to interrupt 也代表工作中。"""

    TABLE = [
        ("  ⏵⏵ bypass permissions on (shift+tab to cycle)", "idle"),
        ("  ⏵⏵ bypass permissions on (shift+tab to cycle) · esc to interrupt", "working"),
        ("  ⏵⏵ bypass permissions on (shift+tab to cycle) · esc to interrupt · 2 agents", "working"),
        ("  ⏵⏵ bypass permissions on (shift+tab to cycle) · esc to interrupt · 1 agent", "working"),
        ("  ⏸ manual mode on (shift+tab to cycle)", "idle"),
        ("  ⏸ plan mode on (shift+tab to cycle)", "idle"),
        ("  ⏸ plan mode on (shift+tab to cycle) · 1 agent" + GOAL, "idle"),
    ]

    def test_table(self):
        for line, want in self.TABLE:
            with self.subTest(line=line):
                self.assertEqual(S.status(screen(100, "idle", line, "x")), want)
                self.assertEqual(S.status(screen(100, "working", line, "x")), "working")
                self.assertEqual(S.status(screen(100, "blocked", line, "x")), "blocked")

    def test_truncated_esc_blank_progress(self):
        """截斷的新格式模式列看得到 `· e…` 起的 esc to interrupt 時，進度列空白也判 working（與寬畫面一致）。"""
        for line in ("  ⏵⏵ bypass permissions on (shift+tab to cycle) · esc to interrupt · 2 ag…",
                     "  ⏵⏵ bypass permissions on (shift+tab to cycle) · esc t…",
                     "  ⏸ manual mode on (shift+tab to cycle) · e…"):
            with self.subTest(line=line):
                self.assertEqual(S.mode_line(line), (True, True))
                self.assertEqual(S.status(screen(100, "idle", line, "x")), "working")
        for line in ("  ⏵⏵ bypass permissions on (shift+tab to cycle) · 2 ag…", "  ⏵⏵ bypass permissions on (shift+tab to cy…",
                     "⏵⏵ bypass permissions on · (shift+tab to cycle) esc t…"):   # 沒有 esc、看不到 esc、舊格式
            with self.subTest(line=line):
                self.assertEqual(S.mode_line(line), (True, False))
                self.assertEqual(S.status(screen(100, "idle", line, "x")), "idle")

    def test_truncated_esc_sweep(self):
        """20～140 欄：工作中（esc）而進度列空白，截斷後看得到 `cycle) · e` → working，否則 idle；舊格式一律 idle。"""
        bad = []
        for cols in range(20, 141):
            for mode in LABELS:
                for agents in (0, 1, 2):
                    for line, esc in ((new_mode(mode, True, agents), True), (old_mode(mode, agents), False)):
                        cut = fit(line, cols)
                        want = "working" if esc and ("(shift+tab to cycle) · e" in cut) else "idle"
                        got = S.status(screen(cols, "idle", line, NAMES[1]))
                        if got != want:
                            bad.append((cols, mode, agents, cut, got))
        self.assertEqual(bad[:5], [], f"判錯 {len(bad)} 筆")

    def test_old_table_unchanged(self):
        for line in ("⏵⏵ bypass permissions on · (shift+tab to cycle) esc to interrupt 0 agents",
                     "⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents", "⏸ plan mode on · (shift+tab to cycle) esc to interrupt 2 agents"):
            with self.subTest(line=line):
                self.assertEqual(S.status(screen(100, "idle", line, "x")), "idle")

    def test_ansi_colors_stripped(self):
        line = "  \x1b[38;5;211m⏵⏵ bypass permissions on\x1b[0m \x1b[2m(shift+tab to cycle)\x1b[0m"
        scr = screen(80, "idle", line, "x").replace("❯", "\x1b[90m❯\x1b[0m").replace("─" * 80, "\x1b[2m" + "─" * 80 + "\x1b[0m")
        self.assertEqual(S.status(scr), "idle")
        self.assertEqual(S.status(screen(80, "blocked", line, "x").replace(ASK, "\x1b[1m" + ASK + "\x1b[0m")), "blocked")


class Negative(unittest.TestCase):
    """SA-210-ommd-screen-narrow：以 … 結尾的一般文字、`⏵⏵ foo…`、回到 shell 都不判 idle。"""

    def _bar(self, last, cols=60):
        return "\n".join(["out", "", "─" * cols, "❯", "─" * cols, "~/w", last])

    def test_not_mode_lines(self):
        for last in ("我們接下來要看的是這段很長的對話內容…", "Thinking about the remaining work in this repo…",
                     "⏵⏵ foo…", "⏵⏵ …", "⏵⏵ bypass…", "  ⏸ manual mode on (shift+tab to cycle) extra words",
                     "⏵⏵ bypass permissions on · (shift+tab to cycle) esc to interrupt agents…",
                     "x ⏵⏵ bypass permissions on · (shift+tab to cycle) esc t…"):
            with self.subTest(last=last):
                self.assertEqual(S.status(self._bar(last)), "legacy")

    def test_back_to_shell(self):
        self.assertEqual(S.status(fx("rc3-shell.txt")), "legacy")
        self.assertEqual(S.status(self._bar("⏵⏵ bypass permissions on · (shift+tab to cycle) esc t…") + "\nSH> "), "legacy")

    def test_truncated_mode_line_needs_two_dividers(self):
        cut = fit(old_mode("bypass"), 40)
        self.assertEqual(S.status("\n".join(["out", "─" * 40, "~/w", cut])), "working")
        self.assertEqual(S.status("\n".join(["out", "─" * 60, "❯", "─" * 40, "~/w", cut])), "working")   # 寬度不同

    def test_input_rows_are_not_top_divider(self):
        cols = 40
        for row in ("  " + "x" * (cols - 4) + " ─", "❯ " + "x" * (cols - 4) + " ─", "─" * 10 + " name ─"):
            with self.subTest(row=row):
                self.assertFalse(S._is_top_divider(row, cols))
        self.assertTrue(S._is_top_divider(top_divider(NAMES[2], cols), cols))
        self.assertTrue(S._is_top_divider(top_divider("中文", cols), cols))

    def test_answered_ask_above_queue(self):
        scr = screen(80, "blocked", old_mode("manual"), "x", queue=("a",)).replace(ASK, ASK + " y")
        self.assertEqual(S.status(scr), "working")


class Captured(unittest.TestCase):
    """實際擷取畫面。"""

    CASES = {
        "rc6-swe-ommd-idle-55col.txt": "idle",          # SA-210 現場：55 欄 `… esc t…`，舊版判 legacy → working
        "d198-idle.txt": "idle",                         # D-195：名稱在上分隔線
        "d198-idle-58.txt": "idle",
        "d198-idle-20.txt": "idle",                      # 20 欄：模式列 `⏵⏵ (shift+tab to c…`
        "d198-working-20.txt": "working",
        "d198-idle-40-longname.txt": "idle",             # 中文長名稱：上分隔線 ` 中文…narr… ─`
        "d198-working-40-longname.txt": "working",
        "d198-working-queued.txt": "working",            # D-198：排隊區＋輸入列灰色提示
        "d198-blocked-queued-58.txt": "blocked",         # D-198：權限詢問在排隊區上方
        "d198-blocked-20.txt": "blocked",                # 20 欄：詢問列由終端折成兩列
        "d198-answered-20.txt": "idle",                  # 20 欄：已回答 `y/n]: y` 不算
    }

    def test_captured(self):
        for name, want in self.CASES.items():
            with self.subTest(name=name):
                self.assertEqual(S.status(fx(name)), want)

    def test_fixtures_show_the_new_layouts(self):
        self.assertTrue(fx("rc6-swe-ommd-idle-55col.txt").rstrip().endswith("esc t…"))
        self.assertIn("─ D-198-swe-ommd ─", fx("d198-idle.txt"))
        self.assertIn("narr… ─", fx("d198-idle-40-longname.txt"))
        self.assertIn("  ⎿  Queued", fx("d198-blocked-queued-58.txt"))
        self.assertIn("Allow this action? [\ny/n]:\n", fx("d198-blocked-20.txt"))
        self.assertIn("Allow this action? [\ny/n]: y\n", fx("d198-answered-20.txt"))
        self.assertIn("❯ Press up to edit queued messages", fx("d198-working-queued.txt"))


if __name__ == "__main__":
    unittest.main()
