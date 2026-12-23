#!/usr/bin/env -S python3 -I
"""只由回移分支帶入的任務（2026-12-23 RELEASE-backport-ids Scope 1，handoff/RELEASE-backport-ids-coordinator.md）。

起因：v0.10.0-rc.6 只含 D-180 的回移（D-180-backport-v0.10.0），D-180 的 main 合併以 sha 歸 v0.11.0，
  所以報告「- 任務：」（release.sh 由本線任務 IDS 算出）沒有它；promote_check 只把「任務」交給 promote_gate.py，D-180 未判定也不擋。
做法：
  - 報告：release.sh 在「- 任務：」下一行另列「- 回移任務：<ID…>（…）」＝本 rc 採用的 backport 分支（PICKS 的 branch 項）中，
    鍵是 Task ID（不是 sha12）且不在「任務」「含前版任務」的任務。**不併入「- 任務：」**：release.sh `own`／`OWNER` 以各 rc 的
    「- 任務：」歸線，併入會讓 D-180 歸 v0.10.0、main 那份（v0.11.0）變成「含前版任務」而不再受 v0.11.0 門檻檢查（兩線分開驗收）。
  - 門檻：`gate` 印「本 rc 的任務」＋「本線 rc.1～本 rc 的報告中只由回移帶入的任務」（不在本 rc「任務」「含前版任務」）。
    回移任務取自各報告的「- 回移任務：」與「- cherry-pick：<分支>（backport）」（舊報告沒有前者；分支名 <鍵>-backport-v<X.Y.Z>，
    鍵經 task_ids.backport_branch 驗證，sha12 鍵是單一 main 合併、其任務已由該合併歸線，不另列）。累積整條線：rc.N+1 不會再挑
    同一個 backport（已在基底），只看本 rc 會漏掉。報告讀工作目錄 <root>/docs/releases（同 release.sh rc_field）。

用法：
  backport_ids.py --root R --backlog B gate <vX.Y.Z-rc.N>        印門檻 --ids（空白分隔，一行）
  backport_ids.py --backlog B picks [--minus "<ID…>"]            stdin＝release.sh PICKS；印本 rc 回移任務（空白分隔；沒有 → 不印）
"""
import argparse
import os
import re
import sys

sys.path.append(os.path.dirname(os.path.abspath(__file__)))   # -I 不含腳本目錄
import task_ids  # noqa: E402

RC_RE = re.compile(r"^v(\d+\.\d+\.\d+)-rc\.(\d+)$")
TASK_RE = re.compile(r"[A-Z]+-[0-9]+[a-z]?")   # 同 lib-roles.sh TASK_RE


def field(text, name):
    """報告欄位「- <name>：…」→ ID 清單（全形括號起的說明去掉、只取 TASK_RE，同 release.sh rc_field 的 uniq_ids；「無」→ []）。"""
    m = re.search(rf"^- {re.escape(name)}：(.*)$", text, re.M)
    if not m:
        return []
    out = []
    for tok in re.sub(r"（.*$", "", m.group(1)).split():   # 合格 Task ID（task_ids.RE_ID，含長 ID）照收；其餘只取 TASK_RE（「無」→ 不收）
        out += [tok] if task_ids.RE_ID.match(tok) else TASK_RE.findall(tok)
    return list(dict.fromkeys(out))


def branch_task(br, ids):
    """backport 分支名 → Task ID；sha12 鍵或不合格 → ""。"""
    r = task_ids.backport_branch(br, ids)
    return "" if not r or task_ids.RE_SHA12.match(r[0]) else r[0]


def report_backports(text, ids):
    """報告中由 backport 帶入的 Task ID（「- 回移任務：」＋「- cherry-pick：」的「<分支>（backport）」項）。"""
    out = [t for t in field(text, "回移任務") if t in ids or task_ids.RE_LEGACY.match(t)]
    m = re.search(r"^- cherry-pick：(.*)$", text, re.M)
    for ent in (m.group(1).split("，") if m else []):
        ent = ent.strip()
        if ent.endswith("（backport）"):
            t = branch_task(ent[:-len("（backport）")].strip(), ids)
            if t:
                out.append(t)
    return out


def _read(path):
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            return f.read()
    except OSError:
        return ""


def gate_ids(root, rc, ids):
    """→ 門檻 --ids：本 rc「任務」＋本線 rc.1～本 rc 只由回移帶入的任務（依出現順序）。"""
    m = RC_RE.match(rc)
    rel = os.path.join(root, "docs", "releases")
    cur = _read(os.path.join(rel, f"{rc}.md"))
    own = field(cur, "任務")
    if not m:
        return own
    line, n = m.group(1), int(m.group(2))
    skip = set(own) | set(field(cur, "含前版任務"))
    extra = []
    for k in range(1, n + 1):
        for t in report_backports(_read(os.path.join(rel, f"v{line}-rc.{k}.md")), ids):
            if t not in skip and t not in extra:
                extra.append(t)
    return own + extra


def picks_ids(lines, ids, minus=()):
    """release.sh PICKS（「branch <分支> <鍵> <head> …」）→ 鍵是 Task ID 的回移任務（扣除 minus）。"""
    out = []
    for ln in lines:
        p = ln.split()
        if len(p) >= 3 and p[0] == "branch" and not task_ids.RE_SHA12.match(p[2]) and task_ids.is_key(p[2], ids):
            if p[2] not in minus and p[2] not in out:
                out.append(p[2])
    return out


def main(argv):
    ap = argparse.ArgumentParser(prog="backport_ids.py")
    ap.add_argument("--root", default=".")
    ap.add_argument("--backlog", required=True)
    sub = ap.add_subparsers(dest="cmd", required=True)
    g = sub.add_parser("gate")
    g.add_argument("rc")
    p = sub.add_parser("picks")
    p.add_argument("--minus", default="")
    a = ap.parse_args(argv)
    ids = task_ids.backlog_ids(a.backlog)
    if a.cmd == "gate":
        print(" ".join(gate_ids(a.root, a.rc, ids)))
    else:
        out = picks_ids(sys.stdin.read().splitlines(), ids, set(a.minus.split()))
        if out:
            print(" ".join(out))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
