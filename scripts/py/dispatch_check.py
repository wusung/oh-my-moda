#!/usr/bin/env -S python3 -I
"""派工單 Task ID／REQ 核對（派工前檢查；2026-12-20 handoff/TASKID-REQID-mismatch-coordinator.md）。

起因：handoff/SA-121-swe-20261825.md、SA-122-swe-20261826.md 把 REQ 編號當 Task ID——實作 REQ-121（屬 SA-130）、
REQ-122（屬 SA-131），PR #388／#389 被 release.sh 標成 SA-121／SA-122；SA-130／131 長期顯示 Pending，
真正的 SA-121（/tasks）、SA-122（PreSkillShellCommand）未實作卻有同名 PR 紀錄。

規則（派給 swe-N／rel-swe-N／swe-ommd 的交接單）：
  1. Task ID（`**Task ID:**` 行第一個 token；`<ID>-swe-<n>`／`<ID>-swe-ommd` 取 <ID>）須是 backlog 第一欄的 ID。
  2. 交接單（`## Reply` 之前）引用的 REQ（`REQ-121`、`REQ-121-<slug>.md`）至少一個須屬 backlog 該列記載的 REQ；
     該列的 REQ＝Item 欄的 `REQ-<n>`＋Item／Notes 欄的 REQ 檔名 `REQ-<n>-<slug>.md`（Notes 的裸 `REQ-<n>` 多為相依或更正
     說明，不算）。編號相同、兩邊都有 slug 時 slug 也須相同（sa/ 有同號不同檔）。
  擋（BLOCK）：REQ 明確不符（附「REQ-121 屬 SA-130」提示）；Task ID 不在 backlog 且非豁免。
  豁免（不擋，印 WARN／OK）：`<backlog ID>-…`（修正、backport、defect 子單）、出版線與自動 ID
    （RELEASE-*、REGRESS-*、DEVELOP-REGRESS-*、MAIN-CI-fail-*、TASKPR-*、INTEGRATE-*、*-backport-*）；交接單沒引用 REQ、或 backlog 該列沒記 REQ。
  Task ID：`**Task ID:**`／`- Task ID：` 行第一個 token；沒有則取檔名 <ID>-(rel-)swe-<n|ommd>.md 的 <ID>。
  文法：backlog 文法同 PR #496 task_ids.py（GRAMMAR／LEGACY）；本檔自帶最小 parser，task_ids.py 合入後可改用。

用法：
  dispatch_check.py --root <repo 根> check [--warn-only] <交接單…>   核對（--warn-only：BLOCK 降為 WARN、exit 0；swe-fix-start.sh 用）
  dispatch_check.py --root <repo 根> req-file <TaskID>    印 backlog 該列記載的 REQ 檔絕對路徑（swe-redo-start.sh；找不到印空行）
  dispatch_check.py --root <repo 根> hook                   stdin＝Bash 指令（herdr-prompt-guard.sh）：
      `herdr agent prompt`／`herdr pane send-text`（swe-ommd）帶的絕對路徑交接單中，To 為 swe-<n>／rel-swe-<n>／swe-ommd 或檔名 <ID>-(rel-)swe-<n|ommd>.md 者逐張核對
  dispatch_check.py --root <repo 根> scan [<交接單>…]     唯讀歷史掃描（預設 handoff/SA-1[0-9][0-9]-swe-*.md 與 handoff/archive/ 同名）
輸出／結束碼：
  check／hook：每張一行 `DISPATCH-CHECK OK|WARN|BLOCK <ID> <檔> <說明>`；有 BLOCK → 最後一行 `已攔截：…`（hook 取來當擋下理由）、exit 1，否則 exit 0；
    不是派工單或指令沒有交接單 → 不印、exit 0；backlog 讀不到 → WARN、exit 0。
  scan：只印不符的單 `MISMATCH <檔> <ID> ticket=<REQ…> row=<REQ…> → <正確 ID…>`、`UNKNOWN <檔> <ID>`，
    最後一行 `DISPATCH-SCAN <掃描數> mismatch=<n> unknown=<n>`，exit 0。
"""
import argparse
import glob
import os
import re
import sys

GRAMMAR = r"[A-Z][A-Z0-9]*(?:-[A-Za-z0-9]+(?:\.[A-Za-z0-9]+)*)+"
RE_ID = re.compile(rf"^{GRAMMAR}$")
RE_ROW = re.compile(r"^\|\s*([^|]*?)\s*\|")
RE_TASKID = re.compile(r"^[ \t>*-]*Task ID\**[ \t]*[:：][ \t*]*([^\s（(，,*`]+)", re.M)
RE_TO = re.compile(r"^\*\*To[:：]\*\*(.*)$", re.M)
RE_SWE_SUFFIX = re.compile(r"-(?:rel-)?swe-(?:\d+|ommd)$")
RE_DISPATCH_NAME = re.compile(r"^(.+?)-(?:rel-)?swe-(?:\d+|ommd)\.md$")
RE_TO_SWE = re.compile(r"(?<![\w-])(?:rel-)?swe-(?:\d+|ommd)(?![\w-])")
RE_REQ = re.compile(r"(?<![\w-])REQ-0*(\d+)(?:-([a-z0-9][a-z0-9-]*[a-z0-9]|[a-z0-9]))?(\.md)?(?![\w])", re.I)
RE_PROMPT = re.compile(r"herdr\s+(?:agent\s+prompt|pane\s+send-text)\b")
RE_PATH = re.compile(r"/[^\s\"'`，。）]*handoff/[^\s\"'`，。）]+\.md")
EXEMPT = re.compile(r"^(?:RELEASE-|REGRESS-|DEVELOP-REGRESS-|MAIN-CI-fail-|TASKPR-|INTEGRATE-)|-backport-")


def backlog_path(root):
    for p in (os.path.join(root, "oh-my-moda", "docs", "requirements", "backlog.md"),
              os.path.join(root, "docs", "requirements", "backlog.md")):
        if os.path.isfile(p):
            return p
    return None


def req_keys(text, bare=True):
    """{(編號, slug 或 None)}；bare=False 只收 REQ 檔名（`REQ-<n>-<slug>.md`）。"""
    keys = set()
    for m in RE_REQ.finditer(text):
        n, slug, md = int(m.group(1)), m.group(2), m.group(3)
        if md and slug:
            keys.add((n, slug.lower()))
        elif bare:
            keys.add((n, None))
    return keys


def parse_backlog(path, texts=None):
    """{ID: REQ 鍵集合}（texts 給 dict 時另存 ID → (Item 欄, 其餘欄)）；表格列可被換行拆成多行（續行不以 `|` 開頭）。同 ID 多列取第一列（殘列不覆蓋）。"""
    with open(path, encoding="utf-8", errors="replace") as fh:
        lines = fh.read().splitlines()
    rows, cur = [], None
    for line in lines:
        m = RE_ROW.match(line)
        if m and RE_ID.match(m.group(1)):
            cur = [m.group(1), line]
            rows.append(cur)
        elif cur is not None and line and not line.startswith("|") and not line.startswith("#"):
            cur[1] += "\n" + line
        else:
            cur = None
    out = {}
    for rid, text in rows:
        if rid in out:
            continue
        cols = text.split("|")
        item = cols[3] if len(cols) > 3 else ""
        rest = "|".join(cols[4:])
        out[rid] = req_keys(item) | req_keys(rest, bare=False)
        if texts is not None:
            texts[rid] = (item, rest)
    return out


def match(a, b):
    return any(x[0] == y[0] and (x[1] is None or y[1] is None or x[1] == y[1]) for x in a for y in b)


def fmt(keys):
    return ",".join(sorted({f"REQ-{n:03d}" + (f"-{s}" if s else "") for n, s in keys})) or "-"


def owners(backlog, keys):
    return sorted(rid for rid, rk in backlog.items() if match(rk, keys))


def ticket_info(path):
    with open(path, encoding="utf-8", errors="replace") as fh:
        text = fh.read()
    body = text.split("\n## Reply", 1)[0]
    m = RE_TASKID.search(body)
    to = RE_TO.search(body) or re.search(r"^[ \t-]*To[:：](.*)$", body, re.M)
    tid = m.group(1) if m else None
    if not tid:   # 舊式交接單沒有 `**Task ID:**` 行：取檔名 <ID>-(rel-)swe-<n|ommd>.md 的 <ID>
        n = RE_DISPATCH_NAME.match(os.path.basename(path))
        tid = n.group(1) if n else None
    return tid, (to.group(1) if to else ""), req_keys(body)


def is_dispatch(path, to):
    return bool(RE_DISPATCH_NAME.search(os.path.basename(path)) or RE_TO_SWE.search(to))


def base_id(tid, backlog):
    """回傳 (核對用 ID, 是否豁免子單)。"""
    if tid in backlog:
        return tid, False
    b = RE_SWE_SUFFIX.sub("", tid)
    if b != tid and b in backlog:
        return b, False
    if EXEMPT.search(tid):
        return tid, True
    pre = [r for r in backlog if tid.startswith(r + "-")]
    if pre:
        return max(pre, key=len), True
    return tid, False


def check(path, backlog):
    """回傳 (等級, ID, 說明)；等級 OK／WARN／BLOCK。"""
    tid, _, tkeys = ticket_info(path)
    if not tid:
        return "BLOCK", "-", "交接單沒有 `**Task ID:**` 行（handoff.md 範本第一行），檔名也不是 <TaskID>-swe-<n>.md"
    bid, sub = base_id(tid, backlog)
    if bid not in backlog:
        if sub:
            return "WARN", tid, "出版線／自動 ID 或 <TaskID>-… 子單，不核對 backlog"
        return "BLOCK", tid, (f"Task ID {tid} 不在 backlog 第一欄。Task ID 一律用 backlog 的 ID（不是 REQ 編號）"
                              + hint(backlog, tkeys) + "；新工作先請 PM 登錄 backlog，修正／backport 子單用 `<TaskID>-…`")
    rkeys = backlog[bid]
    if not tkeys:
        return "OK", tid, "交接單未引用 REQ"
    if not rkeys:
        return "WARN", tid, f"backlog {bid} 列未記載 REQ，無法核對交接單引用的 {fmt(tkeys)}"
    if match(rkeys, tkeys):
        return "OK", tid, f"{fmt(rkeys)}"
    lvl = "WARN" if sub else "BLOCK"
    return lvl, tid, (f"交接單引用 {fmt(tkeys)}，但 backlog {bid} 列記載的是 {fmt(rkeys)}（Task ID 須是 backlog ID，不得用 REQ 編號；同號 REQ 以檔名區分）"
                      + hint(backlog, tkeys))


def hint(backlog, tkeys):
    if not tkeys:
        return ""
    own = owners(backlog, tkeys)
    return f"；{fmt(tkeys)} 在 backlog 屬 {'、'.join(own)}，Task ID 應為該 ID" if own else f"；{fmt(tkeys)} 不在 backlog 任何列"


def load(root):
    p = backlog_path(root)
    return parse_backlog(p) if p else None


def cmd_check(root, paths, warn_only=False):
    backlog = load(root)
    if backlog is None:
        print("DISPATCH-CHECK WARN - - 找不到 backlog.md，略過核對")
        return 0
    bad = []
    for p in paths:
        lvl, tid, msg = check(p, backlog)
        if lvl == "BLOCK" and warn_only:
            lvl = "WARN"
        print(f"DISPATCH-CHECK {lvl} {tid} {p} {msg}")
        if lvl == "BLOCK":
            bad.append(f"{p}：{msg}")
    if bad:
        print("已攔截：派工單 Task ID／REQ 與 backlog 不符——" + "；".join(bad)
              + "。改好交接單（或請 PM 更正 backlog）再派（skill reference/handoff.md「派工單 Task ID 核對」）。")
    return 1 if bad else 0


def cmd_hook(root, cmd):
    if not RE_PROMPT.search(cmd):
        return 0
    paths = []
    for p in sorted(set(RE_PATH.findall(cmd))):
        if not os.path.isfile(p):
            continue
        _, to, _ = ticket_info(p)
        if is_dispatch(p, to):
            paths.append(p)
    return cmd_check(root, paths) if paths else 0


def req_file(root, tid):
    """backlog 該列記載的 REQ 檔絕對路徑（swe-redo-start.sh 用；取代 `ls REQ-<n>-*.md | head -1`——sa/ 有同號不同檔，
    例：REQ-013-model-selection.md／REQ-013-tool-allowlist.md，舊寫法把 SA-013 Redo 派成 SA-071 的 REQ）。
    順序：Item 欄、再其餘欄的 `REQ-<n>-<slug>.md` 檔名（存在者）；否則 Item 欄的 `REQ-<n>` 且 sa/ 只有一個同號檔。找不到 → 空字串。"""
    p = backlog_path(root)
    if not p:
        return ""
    texts = {}
    parse_backlog(p, texts)
    if tid not in texts:
        return ""
    d = os.path.join(os.path.dirname(p), "sa")
    item, rest = texts[tid]
    for t in (item, rest):
        for m in RE_REQ.finditer(t):
            if m.group(2) and m.group(3):
                f = os.path.join(d, f"REQ-{int(m.group(1)):03d}-{m.group(2)}.md")
                if os.path.isfile(f):
                    return f
    for m in RE_REQ.finditer(item):
        fs = glob.glob(os.path.join(d, f"REQ-{int(m.group(1)):03d}-*.md"))
        if len(fs) == 1:
            return fs[0]
    return ""


def cmd_scan(root, paths):
    backlog = load(root)
    if backlog is None:
        print("DISPATCH-SCAN ERROR 找不到 backlog.md")
        return 2
    if not paths:
        h = os.path.join(root, "handoff")
        paths = sorted(glob.glob(os.path.join(h, "SA-1[0-9][0-9]-swe-*.md"))
                       + glob.glob(os.path.join(h, "archive", "**", "SA-1[0-9][0-9]-swe-*.md"), recursive=True))
    mis = unk = 0
    for p in paths:
        tid, _, tkeys = ticket_info(p)
        if not tid:
            continue
        bid, sub = base_id(tid, backlog)
        if bid not in backlog:
            if not sub:
                unk += 1
                print(f"UNKNOWN {p} {tid}")
            continue
        rkeys = backlog[bid]
        if tkeys and rkeys and not match(rkeys, tkeys):
            mis += 1
            print(f"MISMATCH {p} {tid} ticket={fmt(tkeys)} row={fmt(rkeys)} → {'、'.join(owners(backlog, tkeys)) or '（無列）'}")
    print(f"DISPATCH-SCAN {len(paths)} mismatch={mis} unknown={unk}")
    return 0


def main(argv=None):
    ap = argparse.ArgumentParser(description="派工單 Task ID／REQ 核對")
    ap.add_argument("--root", default="/home/ubuntu/Workspace/oh-my-moda")
    sub = ap.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("check")
    c.add_argument("--warn-only", action="store_true", help="BLOCK 降為 WARN、exit 0（swe-fix-start.sh）")
    c.add_argument("paths", nargs="+")
    r = sub.add_parser("req-file")
    r.add_argument("id")
    sub.add_parser("hook")
    s = sub.add_parser("scan")
    s.add_argument("paths", nargs="*")
    a = ap.parse_args(argv)
    if a.cmd == "check":
        return cmd_check(a.root, a.paths, a.warn_only)
    if a.cmd == "req-file":
        print(req_file(a.root, a.id))
        return 0
    if a.cmd == "hook":
        return cmd_hook(a.root, sys.stdin.read())
    return cmd_scan(a.root, a.paths)


if __name__ == "__main__":
    sys.exit(main())
