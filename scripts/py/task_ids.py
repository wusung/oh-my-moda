#!/usr/bin/env -S python3 -I
"""Task ID 文法正本（出版流程：lib-release.sh TASK_RE／backlog_ids、release.sh in_backlog、release-plan.sh、backport-register.sh、
blocker_backport.py 共用；2026-12-20 RELEASE-sha-include-silent）。

背景：舊 TASK_RE `[A-Z]+-[0-9]+[a-z]?` 只認 <大寫>-<數字>；backlog 實際還有 MAIN-CI-fail-cd682be20296（自動開單）、
OMMD-UTF8-ERROR、REBRAND-oh-my-jet-1、SA-060-swe-ommd-verify-fail 等。release.sh --plan-picks 把這些任務合併列成
「不屬本線（不在 backlog）」，--include <ID>@<版號> 也被 release-plan.sh 拒收，backport-register.sh 拒收分支名。

文法：
  GRAMMAR  [A-Z][A-Z0-9]*(-[A-Za-z0-9]+(.[A-Za-z0-9]+)*)+   形狀合格（backlog 第一欄的 ID 都符合；表頭「ID」不符）。
  LEGACY   [A-Z]+-[0-9]+[a-z]?                                  舊格式（不在 backlog 也照舊抽出，相容舊報告與計畫）。
抽取（從文字找 Task ID）：不放寬成 GRAMMAR（會把分支名 SA-089-swe-20261928、RELEASE-fail-v0.8.0-rc.1 整段當 ID），
  一律取「backlog 中最長的、作為前綴的 ID」：SA-060-swe-ommd-verify-fail-swe-20261851 → SA-060-swe-ommd-verify-fail、
  SA-089-swe-20261928 → SA-089（backlog 沒有更長的）；沒有 backlog 前綴時退回 LEGACY；都不符 → 不抽。
  bash 端以 `pcre` 產生同義的 PCRE（backlog ID 依長度遞減的交替＋LEGACY，前後界同舊 `\\b…\\b`），grep -oP "$TASK_RE" 直接用；
  Python 端 extract() 用同一個樣式（同一個產生函式，兩邊一致）。

用法（<backlog>＝backlog.md 路徑；讀不到 → 只有 LEGACY）：
  task_ids.py pcre <backlog>                 印 TASK_RE（PCRE／Python re 皆可）
  task_ids.py backlog <backlog>              印 backlog 第一欄的 ID（排序、去重；lib-release.sh backlog_ids）
  task_ids.py member <backlog>               stdin 每行一個 token，只印在 backlog 的（release.sh in_backlog，同舊 grep -xF）
  task_ids.py check <backlog> <ID…>          release-plan.sh：全部合格 exit 0；否則印「PLAN FAIL TaskID 格式不符：x」或「PLAN FAIL x 不在 backlog」、exit 1
  task_ids.py key <backlog> <鍵>             backport-register.sh 鍵：backlog ID 或 LEGACY 形狀 → exit 0；否則 exit 1
  task_ids.py backport-branch <backlog> <分支>  <鍵|sha12>-backport-v<X.Y.Z> → 印「<鍵> <X.Y.Z>」exit 0；否則 exit 1
"""
import re
import sys

GRAMMAR = r"[A-Z][A-Z0-9]*(?:-[A-Za-z0-9]+(?:\.[A-Za-z0-9]+)*)+"
LEGACY = r"[A-Z]+-[0-9]+[a-z]?"
LEGACY_PCRE = r"\b" + LEGACY + r"\b"
RE_ID = re.compile(rf"^{GRAMMAR}$")
RE_LEGACY = re.compile(rf"^{LEGACY}$")
RE_ROW = re.compile(r"^\|\s*([^|]*?)\s*\|")
RE_BP = re.compile(r"^(.+)-backport-v([0-9]+\.[0-9]+\.[0-9]+)$")
RE_SHA12 = re.compile(r"^[0-9a-f]{12}$")


def backlog_ids(path):
    """backlog 表格第一欄、形狀合格的 ID（集合）。讀不到 → 空集合。"""
    try:
        with open(path, encoding="utf-8", errors="replace") as fh:
            text = fh.read()
    except OSError:
        return set()
    ids = set()
    for line in text.splitlines():
        m = RE_ROW.match(line)
        if m and RE_ID.match(m.group(1)):
            ids.add(m.group(1))
    return ids


def _esc(s):
    return "".join(c if c.isalnum() else "\\" + c for c in s)


def pattern(ids):
    """TASK_RE：backlog ID（長→短，同長依字母）交替，最後是 LEGACY；尾端不得接 [A-Za-z0-9_]（同舊 \\b）。
    交替依序嘗試、尾界不符時回溯到下一個 → 取得「最長的 backlog 前綴」。"""
    alts = [_esc(i) for i in sorted(ids, key=lambda x: (-len(x), x))]
    return r"\b(?:" + "|".join(alts + [LEGACY]) + r")(?![A-Za-z0-9_])"


def extract(text, ids):
    """文字中的 Task ID（依出現順序，可重複）。"""
    return re.findall(pattern(ids), text)


def resolve(token, ids):
    """單一 token（例：分支名去掉 swe 尾段）→ 最長的 backlog 前綴 ID；沒有 → LEGACY 前綴；都沒有 → ""。"""
    best = ""
    for i in ids:
        if (token == i or token.startswith(i + "-")) and len(i) > len(best):
            best = i
    if best:
        return best
    m = re.match(rf"^({LEGACY})(?![A-Za-z0-9_])", token)
    return m.group(1) if m else ""


def is_key(key, ids):
    """backport／納入的 TaskID 鍵：backlog ID，或 LEGACY 形狀（舊行為：只驗形狀）。"""
    return key in ids or bool(RE_LEGACY.match(key))


def check(xs, ids):
    """release-plan.sh 的 TaskID 檢查 → 第一個錯誤訊息或 ""。"""
    for x in xs:
        if not RE_ID.match(x):
            return f"PLAN FAIL TaskID 格式不符：{x}"
        if x not in ids:
            return f"PLAN FAIL {x} 不在 backlog"
    return ""


def backport_branch(br, ids):
    """<鍵|sha12>-backport-v<X.Y.Z> → (鍵, 版號)；不合格 → None。"""
    m = RE_BP.match(br or "")
    if not m:
        return None
    key, ver = m.group(1), m.group(2)
    return (key, ver) if RE_SHA12.match(key) or is_key(key, ids) else None


def main(argv):
    if len(argv) < 2:
        print(__doc__.split("用法")[1], file=sys.stderr)
        return 2
    cmd, ids = argv[0], backlog_ids(argv[1])
    rest = argv[2:]
    if cmd == "pcre":
        print(pattern(ids) if ids else LEGACY_PCRE)
        return 0
    if cmd == "backlog":
        print("\n".join(sorted(ids)))
        return 0
    if cmd == "member":
        for line in sys.stdin:
            t = line.strip()
            if t in ids:
                print(t)
        return 0
    if cmd == "check":
        err = check(rest, ids)
        if err:
            print(err)
            return 1
        return 0
    if cmd == "key":
        return 0 if len(rest) == 1 and is_key(rest[0], ids) else 1
    if cmd == "backport-branch":
        r = backport_branch(rest[0] if rest else "", ids)
        if not r:
            return 1
        print(*r)
        return 0
    print(f"未知子命令：{cmd}", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
