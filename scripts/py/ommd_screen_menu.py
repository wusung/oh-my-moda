"""ommd 新版核准選單的畫面文法（REQ-316 B 階段，SA-355「部署前置」；由 ommd_screen.py 呼叫，不單獨執行）。

規格（REQ-316）：
  FR-316-08  詢問由標題、內容、原因、問題、選項、按鍵提示組成；詢問期間不顯示進度列；回答後選項從畫面移除。
  FR-316-09  標題、問題與選項是程式自己的文字，從行首或固定縮排開始；內容不得冒充它們。
  FR-316-10  選項編號連續（`No` 一律在最後）。
  FR-316-20  有草稿時選項不顯示游標，顯示 `Send or clear your message to answer`。
  FR-316-21  `tab to amend`：附加說明接在 `Yes`／`No` 之後。
  FR-316-26  高度不足時仍看得到問題、游標所在選項與按鍵提示；看不到的部分以 `↑ N more lines` 表示（K13）。
  部署前置表  `Do you want to …?` 之後有編號選項，且其後有 `esc to cancel`；有草稿時編號選項之後有
             `Send or clear your message to answer`，仍算等待核准。
  lead 裁決（SA-355「五點規格」，照 CC 2.1.357）：問題縮排 1 格；游標選項 ` ❯ 1. 文字`、其他 `   2. 文字`；沒有框線；
             提示縮排 1 格，B1 `esc to cancel`、B3 起 `tab to amend · esc to cancel`；有草稿時提示為
             `Send or clear your message to answer`、不顯示 `esc to cancel`、選項沒有游標（兩者都接受）。
             選單畫在底部區、取代進度列，提示緊貼上分隔線：呼叫端只以上分隔線上一列為 `end` 呼叫本模組。

文法（由下往上讀 `ends_at(lines, end, cols)` 的 `end` 列；每個「邏輯列」可由終端依欄寬折成多列，
上一列滿欄（去尾端空白後顯示寬度 ≥ cols－2：折行處的空白被去掉、全形字放不下移到下一列）才接回；取最少列數能歸類的那種）：
  提示   最後一個邏輯列：以 `·` 分段，其中一段是 `esc to cancel` 或 `Send or clear your message to answer`
         （不分大小寫、不計空白；其後可被截斷成 `…`）。
  本體   選項 `[❯ ]N. 文字`（行首縮排 0～4 格；游標 `❯`）、`↑／↓ N more lines`、草稿提示、
         附加說明或程式折行的續列（縮排 ≥ 2 格、不是工具結果的 `⎿`）、空白列（連續最多 2 列）。
  問題   `Do you want to …?`（行首縮排 0～4 格；到第一個選項之前的折行、續列接起來以 `?` 結尾）；找到即停。
  檢查   至少一個選項；編號由上而下連續；第一個看得到的不是 1 時要有 `↑ N more lines`；
         游標正好一個，或沒有游標但有草稿提示。
縮排容許 0～4 格（CC 實際為 1／3 格），判斷主要靠位置。
反例（不判等待核准）：模型回覆第一列有 `● `、工具結果有 `⎿`／5 格縮排，問題列都不符合；
選單文字之後還有其他輸出時最後一列不是提示；模型逐字重現選單時其下有空白進度列，由呼叫端排除。
"""
import re

QUESTION_RE = re.compile(r"^ {0,4}Do you want to \S")
OPTION_RE = re.compile(r"^ {0,4}(?:(?P<cur>❯) +)?(?P<n>[1-9]\d?)\. +\S")
MORE_RE = re.compile(r"^ *[↑↓] \d+ more lines?\b")
EXTRA_RE = re.compile(r"^ {2,}(?![ ⎿|])")   # 縮排 ≥ 2 格的續列；工具結果 `  ⎿  `（非 UTF-8 為 `  |  `）不算
NOTICE = "sendorclearyourmessagetoanswer"
HINT_RE = re.compile(r"(?:[^·]+·)*(?:esctocancel|" + NOTICE + r")(?:·[^·]*)*…?")
MAX_ROWS = 80      # 選單本體最多幾列（含折行）
MAX_WRAP = 12      # 一個邏輯列最多折成幾列（附加說明可能很長）
MAX_BLANKS = 2


def _squash(s):
    return re.sub(r"\s+", "", s).lower()


def _kind(rows, at_end):
    """一個邏輯列（第一列＋折行）的種類；不認得回 None。"""
    first, joined = rows[0], _squash("".join(rows))
    if at_end:
        return "hint" if HINT_RE.fullmatch(joined) else None
    if QUESTION_RE.match(first):
        return "question"
    if OPTION_RE.match(first):
        return "option"
    if MORE_RE.match(first):
        return "more"
    if NOTICE in joined:
        return "notice"
    if EXTRA_RE.match(first):
        return "extra"
    return None


def _logical(lines, i, cols, width, at_end):
    """以 `i` 列結尾的邏輯列 → (起始列, 種類)；上一列滿欄才接回，取最少列數能歸類者。"""
    s = i
    while True:
        kind = _kind(lines[s:i + 1], at_end)
        if kind:
            return s, kind
        if i - s + 1 >= MAX_WRAP or s == 0 or not lines[s - 1] or width(lines[s - 1]) < cols - 2:
            return s, None
        s -= 1


def ends_at(lines, end, cols, width):
    """`end` 列是核准選單的按鍵提示（或草稿提示），且其上依文法是選項與問題 → True。"""
    if end < 0 or not lines[end]:
        return False
    i, kind = _logical(lines, end, cols, width, at_end=True)
    if kind != "hint":
        return False
    notice = NOTICE in _squash("".join(lines[i:end + 1]))
    options, more, blanks, stop, top_opt = [], False, 0, max(-1, i - MAX_ROWS), i
    i -= 1
    while i > stop:
        if not lines[i]:
            blanks += 1
            if blanks > MAX_BLANKS:
                return False
            i -= 1
            continue
        blanks = 0
        s, kind = _logical(lines, i, cols, width, at_end=False)
        if kind is None:
            return False
        if kind == "question":   # 問題（含折行與程式折出的續列）以 `?` 結尾
            asked = "".join(r for r in lines[s:top_opt] if r and not MORE_RE.match(r)).rstrip().endswith("?")
            return asked and _valid(options, more, notice)
        if kind == "option":
            m = OPTION_RE.match(lines[s])
            options.append((int(m.group("n")), bool(m.group("cur"))))
            top_opt = s
        more |= kind == "more"
        notice |= kind == "notice"
        i = s - 1
    return False


def _valid(options, more, notice):
    if not options:
        return False
    nums = [n for n, _ in reversed(options)]   # 由上而下
    if any(b != a + 1 for a, b in zip(nums, nums[1:])):
        return False
    if nums[0] != 1 and not more:
        return False
    cursors = sum(cur for _, cur in options)
    return cursors == 1 or (cursors == 0 and notice)
