#!/usr/bin/env -S python3 -I
"""scripts/py/ommd_screen.py＋ommd_screen_menu.py：REQ-316 B 階段新版核准選單（SA-355「部署前置」）。

目前沒有實際的新畫面可擷取（B1 尚未實作），畫面依規格合成：
  標題、問題、選項  REQ-316「B 階段 實測」畫面表與 FR-316-08、10（`Claude` 改 `the model`）、FR-316-11（只有 Yes／No）；
  內容、原因        REQ-307 縮排（approval_prompt.rs：4 格 `鍵: 值`、6 格值）；
  文字與縮排        lead 裁決「五點規格」第 2 點照 CC 2.1.357（sa-tmp/sa-355/r3.txt）：問題縮排 1、` ❯ 1. 文字`／`   2. 文字`、
                    沒有框線、提示縮排 1（B1 `esc to cancel`，B3 起 `tab to amend · esc to cancel`）；
  草稿              第 3 點：提示改 `Send or clear your message to answer`、沒有 `esc to cancel`、沒有游標（也測兩者並列）；
  高度不足          K13／FR-316-26：看得到問題、游標所在選項與按鍵提示，其餘以 `↑ N more lines`（另測 `↓`）表示；
  小於 20 欄        FR-316-27：沒有底部區，退回 `Allow this action? [y/n]:`。
對話區由終端依欄寬折行（中文 2 欄），底部區由產品截斷（test_ommd_screen_layouts.py 的 wrap／fit／top_divider）。
位置（第 1、5 點）：選單畫在底部區、取代進度列，提示緊貼上分隔線；排隊區在選單上方。
選單與分隔線之間有空白列（＝空白進度列）不算詢問：模型逐字重現選單、回合已結束時不判 blocked。
fixtures/ommd-screen/req316-spec-*.txt 由本檔 `write_fixtures()` 產生（規格範例，不是實際擷取），供 smoke-test S6。
B1 合入後以該建置在沙盒擷取實際畫面再核對（SA-355 交接單要求 4）。
"""
import importlib.util
import subprocess
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ME = HERE.parents[0] / "py" / "ommd_screen.py"
FIX = HERE / "fixtures" / "ommd-screen"


def _load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


S = _load("ommd_screen", ME)
L = _load("test_ommd_screen_layouts", HERE / "test_ommd_screen_layouts.py")
ASK = L.ASK
HINT = "tab to amend · esc to cancel"   # B3 起；B1 為 HINT_B1
HINT_B1 = "esc to cancel"
NOTICE = "Send or clear your message to answer"
NAME = "SA-355-swe-ommd"

# (標題, 內容與原因, 問題, 選項)
MENUS = {
    "bash": ("Bash command", ["    command: mytool x --flag v", "    Manual mode: per-call approval required"],
             "Do you want to proceed?",
             ["Yes", "Yes, and don't ask again for: mytool x *", "Yes, and switch to auto mode", "No"]),
    "write": ("Create file", ["    1 hello 中文內容"], "Do you want to create n.txt?",
              ["Yes", "Yes, and switch to accept edits for this session (shift+tab)", "No"]),
    "edit": ("Edit file", ["    3 - old", "    3 + new"], "Do you want to make this edit to src/deeply/nested/path/f.txt?",
             ["Yes", "Yes, and switch to accept edits for this session (shift+tab)", "No"]),
    "read": ("Read file", ["    file_path: /srv/outside/notes.txt"], "Do you want to proceed?",
             ["Yes", "Yes, allow reading from /srv/outside/ during this session", "No"]),
    "webfetch": ("Fetch", ["    url: https://example.com/a"], "Do you want to allow the model to fetch this content?",
                 ["Yes", "Yes, and don't ask again for example.com", "No"]),
    "mcp": ("Tool use", ["    box - put_item (MCP)", "    About: stores an item"], "Do you want to proceed?",
            ["Yes", "Yes, and don't ask again for this tool in this project", "No"]),
    "ask-rule": ("Bash command", ["    command: mytool y", "Rule Bash(mytool *) from user settings says to ask."],
                 "Do you want to proceed?", ["Yes", "No"]),
}


def options(labels, cursor=1, draft=False):
    return [f" {'❯' if i == cursor and not draft else ' '} {i}. {lb}" for i, lb in enumerate(labels, 1)]


def menu_rows(tool="bash", cursor=1, draft=False, hint=HINT, amend=None):
    """完整選單（由標題到按鍵提示，照 CC 縮排、沒有框線）。draft：有草稿（沒有游標、提示為草稿提示；
    hint 不為 None 時另接一列 `esc to cancel` 提示，腳本兩者都接受）；amend：(位置, 文字) 附加說明。"""
    title, body, question, labels = MENUS[tool]
    opts = options(labels, cursor, draft)
    if amend:
        where, text = amend
        if where == "inline":
            opts[cursor - 1] += f" › {text}"
        else:
            opts.insert(cursor, f"      › {text}")
        hint = "enter to submit · esc to cancel"
    tail = ([NOTICE] if draft else []) + ([hint] if hint else [])
    return [f" {title}", *body, f" {question}", *opts, *(f" {t}" for t in tail)]


def screen(cols, menu, queue=(), progress="", mode_line=None, height=None, talk=None, draft="", gap=2):
    """固定底部區畫面（layout.rs compose）。有 menu：排隊區、選單取代進度列，提示緊貼上分隔線（裁決 1）；
    沒有 menu：對話區、gap 列空白、排隊區、進度列（progress 空＝閒置的空白進度列）。"""
    mode_line = mode_line or L.new_mode("manual", True)
    pre = talk if talk is not None else ["● earlier answer", "", "● Bash(mytool x --flag v)"]
    rows = [p for r in pre for p in L.wrap(r, cols)]
    menu_w = [p for r in menu for p in L.wrap(r, cols)]
    q = [f"> {m}" for m in queue] + (["  ⎿  Queued"] if queue else [])
    if menu:
        rows += q + menu_w
    else:
        rows += [""] * gap + q + [L.fit(progress, cols) if progress else ""]
    rows += [L.top_divider(NAME, cols), "❯" + (f" {draft}" if draft else ""), "─" * cols,
             L.fit("~/work  moda  ctx 0%", cols), L.fit(mode_line, cols)]
    if height:
        rows = rows[-height:]
    return "\n".join(rows) + "\n"


def small_menu(cols, cursor=3, tool="bash", cut=False):
    """40x10 等高度不足：問題、`↑ N more lines`、游標所在選項、按鍵提示（FR-316-26、K13）。cut：選項截到欄寬（`…`）。"""
    _, _, question, labels = MENUS[tool]
    opt = f" ❯ {cursor}. {labels[cursor - 1]}"
    opt, hint = (L.fit(opt, cols), L.fit(f" {HINT}", cols)) if cut else (opt, f" {HINT}")
    if cursor == 1:
        return [f" {question}", opt, f"   ↓ {len(labels) - 1} more lines", hint]
    return [f" {question}", f"   ↑ {cursor - 1} more lines", opt, hint]


def legacy_narrow(cols, height=8, ask=ASK):
    """小於 20 欄（FR-316-27）：沒有底部區，文字詢問由終端折行。"""
    rows = ["● Bash(touch x)", "Permission required for: Execute bash command: touch x", ask]
    out = [p for r in rows for p in L.wrap(r, cols)]
    return "\n".join(out[-height:]) + "\n"


MODES = (L.new_mode("manual", True), L.new_mode("bypass", False), L.old_mode("manual"), L.old_mode("bypass", 2))


class Blocked(unittest.TestCase):
    """要求 1、2：新選單判 blocked。"""

    def _sweep(self, build, cols_range=range(20, 141)):
        bad = []
        for cols in cols_range:
            for args in build(cols):
                got = S.status(args[1])
                if got != "blocked":
                    bad.append((cols, args[0], got))
        self.assertEqual(bad[:5], [], f"判錯 {len(bad)} 筆")

    def test_full_menu_every_tool(self):
        """完整選單：七種工具 × B1／B3 兩種提示 × 新舊模式列，20～140 欄逐欄（選單緊貼上分隔線）。"""
        self._sweep(lambda c: [((t, h, m[:12]), screen(c, menu_rows(t, hint=h), mode_line=m))
                               for t in MENUS for h in (HINT_B1, HINT) for m in MODES])

    def test_cursor_anywhere(self):
        self._sweep(lambda c: [((cur,), screen(c, menu_rows("bash", cursor=cur))) for cur in (1, 2, 3, 4)],
                    range(20, 141, 3))

    def test_queued_messages(self):
        """D-198 排隊訊息畫在選單上方（裁決 1）；排隊訊息本身含選單文字也不影響。"""
        qs = ("hello world", "Do you want to proceed?", "❯ 1. Yes", HINT)
        self._sweep(lambda c: [(("queue",), screen(c, menu_rows("write"), queue=qs))])

    def test_draft(self):
        """FR-316-20／裁決 3：有草稿時沒有游標、提示為 `Send or clear your message to answer`（CC 不顯示
        esc to cancel；另接 `esc to cancel` 列也接受）。"""
        self._sweep(lambda c: [((h,), screen(c, menu_rows("bash", draft=True, hint=h), draft="abc"))
                               for h in (None, HINT_B1, HINT)])

    def test_amend(self):
        """FR-316-21：Yes／No 附加說明（同一列或下一列，長文字由終端折行）。"""
        long = "also run the unit tests afterwards and report 中文說明 " * 2
        self._sweep(lambda c: [((w, cur), screen(c, menu_rows("bash", cursor=cur, amend=(w, t))))
                               for w in ("inline", "below") for cur in (1, 4) for t in ("also z", long)])

    def test_overflow_40x10(self):
        """K13／FR-316-26：40x10 只看得到問題、`↑ N more lines`（或 `↓`）、游標所在選項與按鍵提示。"""
        for tool in ("bash", "write"):
            for cur in (1, 2, 3):
                scr = screen(40, small_menu(40, cur, tool, cut=True), height=10, talk=["● Bash(x)"] * 9)
                with self.subTest(tool=tool, cur=cur):
                    self.assertEqual(len(scr.rstrip("\n").split("\n")), 10)
                    self.assertIn(MENUS[tool][2], scr)
                    self.assertEqual(S.status(scr), "blocked")
        self._sweep(lambda c: [((cur,), screen(c, small_menu(c, cur), talk=[])) for cur in (1, 3)])

    def test_overflow_with_scrollback(self):
        """`herdr pane read --lines 40` 讀到捲動紀錄：選單上方還有先前的內容（含舊的完整選單文字）。"""
        talk = ["● earlier", *menu_rows("bash"), "● Bash(mytool y)"]
        self.assertEqual(S.status(screen(40, small_menu(40, 3), talk=talk)), "blocked")

    def test_old_prompt_still_blocked(self):
        """要求 1：舊 `[y/n]` 詢問維持 blocked（新舊並存）；新模式列、40x10 也一樣。"""
        for m in MODES:
            for cols in (20, 24, 40, 100):
                with self.subTest(m=m, cols=cols):
                    self.assertEqual(S.status(L.screen(cols, "blocked", m, NAME)), "blocked")
        self.assertEqual(S.status("\n".join(L.screen(40, "blocked", MODES[0], NAME).split("\n")[-11:])), "blocked")

    def test_ansi_colors(self):
        scr = screen(80, menu_rows("bash"))
        colored = scr.replace("❯ 1. Yes", "\x1b[36m❯ 1. Yes\x1b[0m").replace(HINT, "\x1b[2m" + HINT + "\x1b[0m")
        self.assertEqual(S.status(colored), "blocked")


class NarrowFallback(unittest.TestCase):
    """FR-316-27：18x8 等小於 20 欄沒有底部區，退回 `[y/n]`；終端把詢問列折行。"""

    def test_18x8(self):
        scr = legacy_narrow(18)
        self.assertIn("Allow this action?\n [y/n]:\n", scr)
        self.assertEqual(S.status(scr), "blocked")
        self.assertEqual(subprocess.run([sys.executable, "-I", str(ME), "fixedbar"], input=scr, text=True,
                                        capture_output=True, check=False).returncode, 1)

    def test_widths(self):
        bad = [(c, h) for c in range(6, 26) for h in (8, 3) if (h == 8 or c >= 9) and S.status(legacy_narrow(c, h)) != "blocked"]
        self.assertEqual(bad, [])

    def test_shrunk_mid_menu(self):
        """詢問中縮到放不下：先前選單的殘留在上方，最後是文字詢問。"""
        rows = [p for r in menu_rows("bash") + [ASK] for p in L.wrap(r, 18)]
        self.assertEqual(S.status("\n".join(rows[-8:])), "blocked")

    def test_answered_or_not_ask(self):
        for c in range(6, 26):
            for ask in (ASK + " y", ASK + " n"):
                with self.subTest(c=c, ask=ask):
                    self.assertEqual(S.status(legacy_narrow(c, ask=ask)), "legacy")
        for scr in ("Allow this\nx\n", "Allow this action?\nfoo [y/n]:\n", "xx\n[y/n]:\n", "Allow this action? [y/n]\n",
                    "Allow this action? [y/n]:\nmore output\n"):
            with self.subTest(scr=scr):
                self.assertEqual(S.status(scr), "legacy")


class Negative(unittest.TestCase):
    """要求 3：模型回覆或工具輸出含有與選單相同的文字時，不得判為 blocked。"""

    def _all(self, build, want, cols_range=range(20, 141)):
        bad = [(c, k, got) for c in cols_range for k, scr in build(c) if (got := S.status(scr)) != want]
        self.assertEqual(bad[:5], [], f"判錯 {len(bad)} 筆")

    def test_model_reply_then_more_text(self):
        """回覆引用整個選單，其後還有文字：最後一列不是按鍵提示。"""
        talk = ["● The dialog will look like this:", *menu_rows("bash"), "", "Pick option 1 when you see it."]
        idle = L.new_mode("manual", False)
        self._all(lambda c: [("idle", screen(c, [], talk=talk, mode_line=idle))], "idle")
        self._all(lambda c: [("work", screen(c, [], talk=talk, progress=L.PROGRESS))], "working")

    def test_model_reply_starting_with_question(self):
        """回覆第一列 `● Do you want to proceed?`：問題列不在行首或固定縮排（FR-316-09）。"""
        _, _, q, labels = MENUS["bash"]
        talk = [f"● {q}", *options(labels), f" {HINT}"]
        self._all(lambda c: [("idle", screen(c, [], talk=talk, mode_line=L.new_mode("manual", False)))], "idle")

    def test_model_reply_streaming(self):
        """回覆結尾正好是選單文字、模型仍在輸出：進度列有字（FR-316-08 詢問期間不顯示進度列）。"""
        talk = ["● Here it is:", *menu_rows("bash")]
        self._all(lambda c: [(m[:10], screen(c, [], talk=talk, progress=L.PROGRESS, mode_line=m)) for m in MODES],
                  "working")

    def test_model_reproduces_menu_verbatim(self):
        """裁決 5：模型逐字重現整個選單（行首、與真詢問相同縮排）、回合已結束：提示列與上分隔線之間有
        空白進度列 → 不是 blocked。也含重現草稿樣式、40x10 樣式、其下還有排隊區。"""
        idle = L.new_mode("manual", False)
        menus = [menu_rows(t, hint=h) for t in MENUS for h in (HINT_B1, HINT)]
        menus += [menu_rows("bash", draft=True, hint=None), small_menu(40, 3)]
        for m in MODES[1:2] + (idle,):
            self._all(lambda c: [(i, screen(c, [], talk=rows, gap=0, mode_line=m)) for i, rows in enumerate(menus)],
                      "idle")
        self._all(lambda c: [("queue", screen(c, [], talk=menus[0], gap=0, queue=("hi",), mode_line=idle))], "idle")
        self._all(lambda c: [("work", screen(c, [], talk=menus[0], gap=0, progress=L.PROGRESS))], "working",
                  range(20, 141, 5))

    def test_queue_between_menu_and_divider(self):
        """裁決 1：排隊區不會插在選單與分隔線之間；出現時提示列沒有緊貼分隔線 → 不是 blocked。"""
        scr = screen(80, menu_rows("bash") + ["> later", "  ⎿  Queued"], mode_line=L.new_mode("manual", False))
        self.assertNotEqual(S.status(scr), "blocked")

    def test_tool_output(self):
        """工具結果 `  ⎿  ` 與 5 格縮排（REQ-315 FR-315-09）含選單文字。"""
        res = ["  ⎿  " + menu_rows("bash")[3]] + ["     " + r for r in menu_rows("bash")[4:] if r]
        talk = ["● Bash(cat menu.txt)", *res]
        self._all(lambda c: [("idle", screen(c, [], talk=talk, mode_line=L.new_mode("manual", False)))], "idle")
        self._all(lambda c: [("work", screen(c, [], talk=talk, progress=L.PROGRESS))], "working")
        ascii_res = [r.replace("⎿", "|") for r in res]
        self.assertEqual(S.status(screen(80, [], talk=["* Bash(x)", *ascii_res], mode_line=MODES[1])), "idle")

    def test_answered(self):
        """回答後選項從畫面移除（FR-316-08）；進度列恢復。"""
        talk = ["● Bash(mytool x --flag v)", "  ⎿  ok"]
        self._all(lambda c: [("work", screen(c, [], talk=talk, progress=L.PROGRESS))], "working", range(20, 141, 5))

    def test_draft_and_queue_text_ignored(self):
        """輸入列草稿與排隊訊息含選單文字：不在判讀範圍。"""
        idle = L.new_mode("manual", False)
        self.assertEqual(S.status(screen(80, [], mode_line=idle, draft=f"Do you want to proceed? ❯ 1. Yes {HINT}")), "idle")
        q = ("Do you want to proceed?", "❯ 1. Yes", "  2. No", HINT)
        self.assertEqual(S.status(screen(80, [], queue=q, mode_line=idle)), "idle")
        self.assertEqual(S.status(screen(80, [], queue=q, progress=L.PROGRESS)), "working")

    def test_malformed_menus(self):
        """缺任一要素都不算：沒有游標也沒有草稿提示、兩個游標、編號跳號、從 2 起但沒有 `↑`、沒有問題、沒有選項、
        問題不是 `?` 結尾、選項縮排 5 格、提示後還有文字。"""
        q, h = " Do you want to proceed?", f" {HINT}"
        cases = {
            "沒有游標": [q, "   1. Yes", "   2. No", h],
            "兩個游標": [q, " ❯ 1. Yes", " ❯ 2. No", h],
            "跳號": [q, " ❯ 1. Yes", "   3. No", h],
            "從 2 起沒有 ↑": [q, " ❯ 2. Yes", "   3. No", h],
            "沒有問題": [" Pick one:", " ❯ 1. Yes", "   2. No", h],
            "沒有選項": [q, "", h],
            "問題不是 ? 結尾": [" Do you want to proceed", " ❯ 1. Yes", "   2. No", h],
            "選項縮排 5 格": [q, "     ❯ 1. Yes", "       2. No", h],
            "提示不是一整段": [q, " ❯ 1. Yes", "   2. No", " press esc to cancel"],
            "提示後還有文字": [q, " ❯ 1. Yes", "   2. No", h, " done."],
            "提示後有空白列": [q, " ❯ 1. Yes", "   2. No", h, ""],
            "空白列過多": [q, " ❯ 1. Yes", "", "", "", "   2. No", h],
        }
        idle = L.new_mode("manual", False)
        for name, rows in cases.items():
            with self.subTest(name=name):
                self.assertNotEqual(S.status(screen(60, rows, mode_line=idle, talk=["● x"])), "blocked")


def write_fixtures():
    """產生 smoke-test S6 用的規格範例畫面（`python3 -I test_ommd_screen_menu.py --write-fixtures`）。"""
    idle = L.new_mode("manual", False)
    talk = ["● The dialog will look like this:", *menu_rows("bash"), "", "Pick option 1 when you see it."]
    out = {
        "req316-spec-bash-100.txt": screen(100, menu_rows("bash")),
        "req316-spec-overflow-40x10.txt": screen(40, small_menu(40, 3), height=10, talk=["● Bash(x)"] * 9),
        "req316-spec-draft-queued-58.txt": screen(58, menu_rows("write", draft=True, hint=None), queue=("queued note",),
                                                  draft="abc"),
        "req316-spec-narrow-18x8.txt": legacy_narrow(18),
        "req316-spec-reply-quotes-menu.txt": screen(100, [], talk=talk, mode_line=idle),
        "req316-spec-reply-verbatim-menu.txt": screen(100, [], talk=["● x", *menu_rows("bash")], gap=0, mode_line=idle),
    }
    for name, text in out.items():
        (FIX / name).write_text(text, encoding="utf-8")


class Fixtures(unittest.TestCase):
    WANT = {"req316-spec-bash-100.txt": "blocked", "req316-spec-overflow-40x10.txt": "blocked",
            "req316-spec-draft-queued-58.txt": "blocked", "req316-spec-narrow-18x8.txt": "blocked",
            "req316-spec-reply-quotes-menu.txt": "idle", "req316-spec-reply-verbatim-menu.txt": "idle"}

    def test_fixtures(self):
        for name, want in self.WANT.items():
            with self.subTest(name=name):
                self.assertEqual(S.status((FIX / name).read_text(encoding="utf-8")), want)


if __name__ == "__main__":
    if sys.argv[1:] == ["--write-fixtures"]:
        write_fixtures()
    else:
        unittest.main()
