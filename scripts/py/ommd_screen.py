#!/usr/bin/env -S python3 -I
"""ommd 畫面判讀：固定底部區（v0.10.0-rc.3 起，SA-210／REQ-207 FR-207-11、14、15；REQ-308；REQ-315 FR-315-10）
與核准詢問（舊 `[y/n]`＋REQ-316 B 階段新選單並存，SA-355）。

用法（stdin＝`herdr pane read <pane> --source recent --lines 40` 的原始輸出，不要先刪空白列）：
  ommd_screen.py status    印 idle｜working｜blocked｜legacy（legacy＝不是固定底部區且不是核准詢問，呼叫端走舊版判斷）
  ommd_screen.py fixedbar  固定底部區 exit 0，否則 exit 1（不印；沒有底部區的核准詢問也是 1）
  ommd_screen.py draft     輸入列（上下分隔線之間）有未送出文字 exit 0，否則 exit 1（2026-12-24 SWE-OMMD-busy-task：
                           reload 送 /exit 前確認輸入列是空的；沒有固定底部區時回 1，legacy 版本不判草稿）

固定底部區由上到下（oh-my-moda-cli/src/bottom_bar/layout.rs compose）：
  [排隊區（D-198）]、進度列、上分隔線、輸入列（可多列）、下分隔線、狀態列（可多列）、模式列。
  layout.rs `fit()` 把進度列、狀態列、模式列截到「欄寬－1」，超出時以 `…` 結尾；分隔線＝整個欄寬（最窄 20 欄）。
判斷（呼叫端 lib-roles.sh ommd_status、ommd-agent-report.sh）：
  0. 先去除顏色碼（CSI／OSC）。
  1. 最後一個非空白列是模式列 → 固定底部區；否則 legacy，但最後的非空白列是詢問列 `Allow this action? [y/n]:`
     → blocked（REQ-316 FR-316-27：小於 20 欄或 10 列沒有底部區、退回文字詢問；欄寬未知，18 欄時終端折成
     `Allow this action?`＋` [y/n]:`，各列寬度相近且小於 25 欄時接回比對，`_legacy_ask`）。模式列（新舊格式並存，各版本執行檔同時在用）：
     舊（render.rs fixed_bottom_status，D-216 之前）：`⏵⏵ (shift+tab to cycle) esc to interrupt <N> agents`，
       有模式時 `<標籤> · (shift+tab to cycle) esc to interrupt <N> agents`（標籤 `⏵⏵ … on`／`⏸ plan mode on`）；
     新（D-216，REQ-315 FR-315-10）：開頭兩格縮排，`⏵⏵ <模式> on (shift+tab to cycle)`（plan／manual 用 `⏸`），
       工作中加 ` · esc to interrupt`，agent 大於 0 加 ` · N agents`（1 個為 `1 agent`）；
     兩者其後都可接 goal 狀態（兩格空白後接，可被截斷）。
     窄畫面（SA-210-ommd-screen-narrow）：模式列以 `…` 結尾時，去掉 `…`、數字視為 N，剩下的文字是任一完整模式列
     （MODE_LINES）的開頭、且至少 MIN_TRUNC 欄（底部區最窄 20 欄時剩 18 欄）也算模式列；截斷位置隨欄寬與模式改變，
     不只認某一種截法。截斷的新格式模式列含 `(shift+tab to cycle) · e`（其後只可能是 `esc to interrupt`）時
     視為含 `esc to interrupt`。
  2. 由下往上找下分隔線（整列 `─`，至少 20 欄），再往上找上分隔線：整列 `─`，或 D-195（FR-207-15）的
     `─…─ <名稱> ─`（名稱過長時左側沒有 `─`：` <截斷的名稱>… ─`）；兩者都須與下分隔線顯示寬度相同（中文字 2 欄），
     避免把多列輸入的內容誤認為分隔線。輸入列可多列，不用固定列數；找不到 → working（截斷的模式列也一樣）。
  3. 上分隔線上一列＝進度列。進度列正上方若是排隊區（D-198，REQ-308：最後一列 `  ⎿  Queued`，可接 ` · …`；
     其上為 `> `／`❯ ` 開頭的排隊訊息、兩格縮排的續列、`  … +N more queued`、佇列已滿提示）先整段略過；
     再往上最後一個非空白列是 `Allow this action? [y/n]:`（第 0 欄起，見 3c）→ blocked
     （權限詢問印在對話區，進度列仍停在 `✻ Thinking…`；已回答 `[y/n]: y` 不算）。詢問列 25 欄，
     approval_prompt.rs 不替它折行；欄寬（＝上分隔線寬度）小於 25 時終端折成兩列（20 欄：`Allow this action? [`＋
     `y/n]:`），上一列滿欄時接回再比對。
  3b. REQ-316 B 階段新選單（ommd_screen_menu.py 的文法；SA-355 lead 裁決「五點規格」）：選單畫在底部區、取代進度列
     （FR-316-08），最後一列按鍵提示緊貼上分隔線 → 上分隔線上一列本身須是按鍵提示（`esc to cancel`／
     `tab to amend · esc to cancel`，有草稿時 `Send or clear your message to answer`），往上是編號選項
     （` ❯ 1. 文字`／`   2. 文字`）、`↑ N more lines`、續列，再往上是 `Do you want to …?` → blocked。
     提示與上分隔線之間有空白列（＝空白進度列，閒置時一定有）就不算：模型逐字重現選單、回合已結束時不會誤判。
     排隊區畫在選單上方，不會在選單與分隔線之間。新舊詢問並存（新版 ommd 退回文字詢問時仍是舊樣式）。
  3c. 詢問列（含折行接回後）須從第 0 欄開始、整列就是詢問（approval_prompt.rs 的問題行在行首，D-180／D-181）。
     模型回覆第一列以 `● ` 開頭、後續列縮排 2 格，回覆中出現同一句（D-214 即時顯示，串流中停在底部區上方）
     不算詢問。進度列不能當反證：真正的詢問中進度列也停在 `✻ Thinking…`。
  4. 進度列有字，或新格式模式列含 `esc to interrupt` → working；否則 idle。
輸入列的內容（草稿、D-198 灰色提示 `Press up to edit queued messages`、D-195 起只有 `❯ `）不影響判斷。
herdr 的 pane.output_matched／wait-output 逐列比對（herdr 0.9.0 實測跨列 regex 不符合），所以工作中
改由 ommd-agent-report.sh 每 5 秒重讀畫面，不訂閱（固定底部區工作中也一直顯示輸入列 `❯`）。
"""
import functools
import re
import sys
import unicodedata
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import ommd_screen_menu as menu  # noqa: E402  REQ-316 B 階段核准選單（SA-355）

ANSI_RE = re.compile(r"\x1b\[[0-?]*[ -/]*[@-~]|\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)|\x1b[@-Z\\-_]")
_PRE = r"^ {0,2}(?:⏵⏵|⏸)(?: [^()]*)? \(shift\+tab to cycle\)"
OLD_MODE_RE = re.compile(_PRE + r" esc to interrupt \d+ agents(?:\s|$)")
NEW_MODE_RE = re.compile(
    _PRE
    + r"(?P<esc> · esc to interrupt)?(?: · \d+ agents?)?(?: · (?P<review>code-review \d+s|review \d+s))?(?:\s\s.*)?$"
)
ASK_RE = re.compile(r"^Allow this action\? \[y/n\]:$")   # 第 0 欄起、整列（D-214：回覆中的同一句不算）
ASK_W = len("Allow this action? [y/n]:")   # 25 欄；欄寬更窄時終端把詢問列折成兩列
ASK_SQUASHED = "Allowthisaction?[y/n]:"
ESC_CUT = "(shift+tab to cycle) · e"      # 新格式 `cycle) · ` 之後是 `e` 只可能是 `esc to interrupt`
QUEUED_RE = re.compile(r"^\s*⎿\s+Queued(?:\s.*|…)?$")
QUEUE_ROW_RE = re.compile(r"^(?:$|(?:>|❯) |  |Message queue is full)")
NAMED_DIV_RE = re.compile(r"^(?:─+ | )\S.* ─$")
DIVIDER_MIN = 20   # layout.rs MIN_COLS：底部區最窄 20 欄
MIN_TRUNC = 15     # 截斷模式列去掉 `…` 與前後空白後至少幾欄（20 欄時為 16～18）；擋 `⏵⏵ …` 這類短列

_LABELS_OLD = ("⏵⏵ bypass permissions on", "⏵⏵ accept edits on", "⏵⏵ auto mode on", "⏵⏵ don't ask on",
               "⏸ plan mode on")
_LABELS_NEW = _LABELS_OLD + ("⏸ manual mode on",)
# 完整模式列（數字以 N 表示；render.rs mode_indicator 的六種模式 × 新舊格式），截斷的模式列須是其中之一的開頭
MODE_LINES = (
    ["⏵⏵ (shift+tab to cycle) esc to interrupt N agents"]
    + [f"{lb} · (shift+tab to cycle) esc to interrupt N agents" for lb in _LABELS_OLD]
    + [f"  {lb} (shift+tab to cycle){esc} · N agents" for lb in _LABELS_NEW for esc in ("", " · esc to interrupt")]
)


@functools.lru_cache(maxsize=4096)
def _char_width(c):
    return 0 if unicodedata.combining(c) else 2 if unicodedata.east_asian_width(c) in "WF" else 1


def width(s):
    """終端顯示寬度：全形（W／F）2 欄、組合字元 0 欄，其餘（含 `─`、`…`）1 欄，與 console crate 相同。"""
    return len(s) if s.isascii() else sum(map(_char_width, s))


def mode_line(line):
    """模式列判讀 → (是否為模式列, 新格式且含 `esc to interrupt`, 背景審查執行中)。"""
    m = NEW_MODE_RE.match(line)
    if m:
        return True, bool(m.group("esc")), bool(m.group("review"))
    if OLD_MODE_RE.match(line):
        return True, False, False
    if line.endswith("…"):
        head = re.sub(r"\d+", "N", line[:-1]).rstrip()   # 截在空白處時 `…` 前面是空白
        if width(head.strip()) >= MIN_TRUNC and any(full.startswith(head) for full in MODE_LINES):
            return True, ESC_CUT in head, "code-review Ns" in head or "review Ns" in head
    return False, False, False


def _is_full_divider(line):
    return len(line) >= DIVIDER_MIN and set(line) == {"─"}


def _is_top_divider(line, cols):
    return (set(line) == {"─"} or bool(NAMED_DIV_RE.match(line))) and width(line) == cols


def _last_nonblank(lines, end=None):
    end = len(lines) if end is None else end
    return next((i for i in range(end - 1, -1, -1) if lines[i]), -1)


def _is_ask(lines, i, cols):
    """`i` 列（含上一列折行接回）以詢問結尾；已回答（`[y/n]: y`）不算。"""
    row = lines[i]
    if cols < ASK_W and i > 0 and width(lines[i - 1]) == cols:
        row = lines[i - 1] + row
    return bool(ASK_RE.match(row))


def _skip_queue(lines, i):
    """`i`＝進度列上一列；是排隊區（最後一列 `⎿  Queued`）時回傳排隊區上一列的索引，否則原樣回傳。"""
    if i < 0 or not QUEUED_RE.match(lines[i]):
        return i
    i -= 1
    while i >= 0 and QUEUE_ROW_RE.match(lines[i]):
        i -= 1
    return i


def _legacy_ask(lines):
    """沒有固定底部區（FR-316-27：小於 20 欄或 10 列等）時，最後的非空白列是（可能被終端折行的）詢問列。
    欄寬未知：接回的各列（不含最後一列）寬度相差不超過 1 欄（去尾端空白）且小於 25，第一列以 `Allow` 開頭。"""
    end = _last_nonblank(lines)
    if end < 0:
        return False
    if ASK_RE.match(lines[end]):
        return True
    for k in range(2, 6):
        rows = lines[end - k + 1:end + 1]
        if end - k + 1 < 0 or not all(rows):
            return False
        ws = [width(r) for r in rows[:-1]]
        if (rows[0].startswith("Allow") and max(ws) < ASK_W and max(ws) - min(ws) <= 1 and width(rows[-1]) <= max(ws)
                and "".join(rows).replace(" ", "") == ASK_SQUASHED):
            return True
    return False


def _menu_blocked(lines, top, cols):
    """REQ-316 新版核准選單（ommd_screen_menu.py）：選單取代進度列、按鍵提示緊貼上分隔線（SA-355 裁決 1、5）。
    中間有空白列（空白進度列）就不是詢問中；排隊區（D-198）畫在選單上方，由選單文法自然止於問題列。"""
    return top > 0 and menu.ends_at(lines, top - 1, cols, width)


def classify(text):
    """→ (是否為固定底部區, 狀態)。狀態：idle｜working｜blocked｜legacy。"""
    lines = [ANSI_RE.sub("", ln).rstrip() for ln in text.split("\n")]
    end = _last_nonblank(lines)
    is_mode, esc, review = mode_line(lines[end]) if end >= 0 else (False, False, False)
    if not is_mode:
        return False, "blocked" if _legacy_ask(lines) else "legacy"
    bottom = next((i for i in range(end - 1, -1, -1) if _is_full_divider(lines[i])), -1)
    if bottom < 0:
        return True, "working"
    cols = width(lines[bottom])
    top = next((i for i in range(bottom - 1, -1, -1) if _is_top_divider(lines[i], cols)), -1)
    if top < 0:
        return True, "working"
    progress = lines[top - 1] if top > 0 else ""
    ask = _last_nonblank(lines, _skip_queue(lines, top - 2) + 1)
    if ask >= 0 and _is_ask(lines, ask, cols):
        return True, "blocked"
    if _menu_blocked(lines, top, cols):
        return True, "blocked"
    return True, "working" if progress.strip() or esc else "idle"


def status(text):
    return classify(text)[1]


PROMPT_RE = re.compile(r"^(?:\[[^\]]*\] )?(?:>|❯) ?")


def draft(text):
    """固定底部區的輸入列（上下分隔線之間，可多列）有未送出文字 → True。空的輸入列（`[名稱] ❯`／`❯`）→ False。"""
    lines = [ANSI_RE.sub("", ln).rstrip() for ln in text.split("\n")]
    end = _last_nonblank(lines)
    if end < 0 or not mode_line(lines[end])[0]:
        return False
    bottom = next((i for i in range(end - 1, -1, -1) if _is_full_divider(lines[i])), -1)
    if bottom < 0:
        return False
    cols = width(lines[bottom])
    top = next((i for i in range(bottom - 1, -1, -1) if _is_top_divider(lines[i], cols)), -1)
    rows = lines[top + 1:bottom] if top >= 0 else []
    if not rows:
        return False
    return bool(PROMPT_RE.sub("", rows[0], count=1).strip()) or any(r.strip() for r in rows[1:])


def main(argv):
    if len(argv) != 2 or argv[1] not in ("status", "fixedbar", "draft"):
        print("用法：ommd_screen.py status|fixedbar|draft < 畫面", file=sys.stderr)
        return 2
    text = sys.stdin.read()
    if argv[1] == "draft":
        return 0 if draft(text) else 1
    fixed, st = classify(text)
    if argv[1] == "fixedbar":
        return 0 if fixed else 1
    print(st)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
