#!/usr/bin/env -S python3 -I
"""推進器規則 3e：出版阻斷修正單是否已有 swe 在做（lib-roles.sh blocker_idle_scan 一行呼叫；2026-12-21 D-060-backport 事件）。

背景：handoff/D-060-backport-v0.8.0-swe-20262062.md（Task ID D-060-backport-v0.8.0、分支／worktree D-060-backport-v0.8.0）的
swe-20262062 tab 已關；swe-fix-start.sh 以 verify-fail 修正開 swe-20262091，派工單 D-060-swe-20262091.md 的 Task ID 是 D-060、
「**分支／worktree（沿用，不另開）：** D-060-backport-v0.8.0 ／ …-wt/D-060-backport-v0.8.0」，pane cwd 也在該 worktree。
blocker_idle_scan 只比對 Task ID（swe_busy_ids）與 To 欄的 swe label，認不出同分支、不同 Task ID 的 swe，
催 lead／triage 3 次並【上報使用者】「仍沒有 swe 在做」。

用法：
  blocker_worked.py --root <repo> worked <出版阻斷修正單>   （stdin：lib-roles.sh swe_slots 輸出，第 1 欄 label、第 8 欄最新派工單）
      任一活著的 swe tab 符合其一 → 印理由、exit 0（有 swe 在做）；否則 exit 1：
      ① 派工單的分支／worktree 欄（swe_facts.TICKET_FIELD_RE 欄位行、「（分支 X」、**Branch:**）有一項等於本單的分支或 worktree；
      ② 派工單的 Task ID（blocker_taskpr.task_id，同 lib-roles.sh blk_tid）等於本單的 Task ID；
      ③ 該 tab 的 pane cwd／foreground_cwd 在本單的 worktree 內。
      本單的分支：blocker_taskpr.ticket_refs（**分支：**／**Branch:**／「（分支 X」／**Worktree:** 目錄名／檔名主幹）、
        blocker_backport.branches_of（<TaskID>-backport-v<X.Y.Z>）、Task ID；worktree：**Worktree:** 欄＋上述分支在 git worktree list 的路徑
        與 <root>-wt/<分支>（存在者）。
      pane cwd：環境變數 BLK_TABS_JSON／BLK_PANES_JSON（herdr tab list／pane list JSON）；空 → 自行呼叫 herdr（失敗略過 ③）。
  blocker_worked.py --root <repo> relq <出版阻斷修正單>   （stdin 同上；環境變數 REL_ON 同 lib-roles.sh，空＝rel-* 臨時 tab 停用）
      出版線修正單（全文符合 REL_FIX_RE，同 lib-roles.sh）且活著的 rel-swe-* tab ≥ REL_CAP → 印給 rel-triage 的排隊提醒、exit 0；否則 exit 1。
      規則 3e 據此不判閒置計時、不上報、不催 lead，只提醒 rel-triage 名額釋出即開 tab（roles.md：rel-swe 與功能 swe 名額互不計入、互不搶佔；
      2026-12-21 SA-111-backport-v0.8.0-rel-swe-20262150：rel-swe 2/2 依設計排隊，仍被【上報使用者】「為何未搶佔 swe 名額」）。
  work_audit.py 以 import 呼叫 worker(root, 單, slots, herdr)（→ (label, 理由)｜None）：swe／rel-swe 單的 tab 已關，但另有活著的 swe 依同一判定在做
      → 歸該 swe、不判 ORPHAN（2026-12-21 D-060-backport-v0.8.0-swe-20262062 被報 ORPHAN，實際 swe-20262091 在做）。
"""
import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import blocker_backport as BB  # noqa: E402
import blocker_taskpr as BT  # noqa: E402
import pr_lib as L  # noqa: E402
import swe_facts as SF  # noqa: E402

REL_FIX_RE = re.compile(r"RELEASE-fail-|RELEASE-v[0-9]|REGRESS-|-backport-v[0-9]|rel-triage|rel-swe-")   # 同 lib-roles.sh REL_FIX_RE（測試核對）
SHARED = {"main", "master", "develop", "HEAD"}
SPLIT_RE = re.compile(r"[\s／，、；（）()]+")


def blocker_refs(root, path, text):
    """→ (Task ID, 分支集合, worktree 路徑集合)"""
    tid = BT.task_id(path, text)
    brs, wt = BT.ticket_refs(path, text)
    brs |= set(BB.branches_of(path))
    if tid:
        brs.add(tid)
    brs = {b for b in brs if b not in SHARED and not b.startswith("release/")}   # 共用分支不算本單分支（「從 main 開」）
    wts = {wt} if wt else set()
    listed = L.worktree_list(L.Ctx(root))
    for b in brs:
        w = L.worktree_of(None, b, listed)
        if w:
            wts.add(BT.norm_wt(w))
        cand = f"{root}-wt/{b}"
        if os.path.isdir(cand):
            wts.add(cand)
    return tid, brs, wts


def ticket_tokens(text):
    """派工單分支／worktree 欄的每一項（路徑去掉結尾 /oh-my-moda）。"""
    toks = [t for m in SF.TICKET_FIELD_RE.finditer(text) for t in SPLIT_RE.split(m.group(1)) if t]
    toks += SF.TICKET_PAREN_RE.findall(text) + BT.BR_FIELD_RE.findall(text)
    return {BT.norm_wt(t.strip("`*")) for t in toks if t.strip("`*")}


def herdr_json(env, *args):
    s = os.environ.get(env, "")
    if not s.strip():
        try:
            s = subprocess.run(["herdr", *args, "--workspace", os.environ.get("WS", "wD")], stdin=subprocess.DEVNULL,
                               capture_output=True, text=True, timeout=15).stdout
        except (OSError, subprocess.SubprocessError):
            return {}
    try:
        j = json.loads(s)
    except ValueError:
        return {}
    return j.get("result", {}) if isinstance(j, dict) else {}


def pane_cwds(labels, herdr=None):
    """label → [cwd, foreground_cwd…]（只查 labels 內的 tab）。herdr＝(tab list result, pane list result)：呼叫端已取得時傳入，不再呼叫 herdr。"""
    tr, pr = herdr if herdr else (herdr_json("BLK_TABS_JSON", "tab", "list"), herdr_json("BLK_PANES_JSON", "pane", "list"))
    tabs = (tr or {}).get("tabs") or []
    tid2l = {t.get("tab_id"): t.get("label") for t in tabs if isinstance(t, dict) and t.get("label") in labels}
    if not tid2l:
        return {}
    out = {}
    for p in (pr or {}).get("panes") or []:
        if isinstance(p, dict) and p.get("tab_id") in tid2l:
            out.setdefault(tid2l[p["tab_id"]], []).extend(c for c in (p.get("cwd"), p.get("foreground_cwd")) if c)
    return out


def inside(c, w):
    c = c.rstrip("/")
    return c == w or c.startswith(w + "/")


def worker(root, path, slots, herdr=None):
    """→ (label, 理由)｜None；work_audit.py 以 import 呼叫（swe 單的 tab 已關但另有 swe 在做 → 不判 ORPHAN）。"""
    text = SF.read(path)
    if not text:
        return None
    tid, brs, wts = blocker_refs(str(root).rstrip("/"), path, text)
    rows = [ln.split("\t") for ln in slots.splitlines() if ln.strip()]
    rows = [(r[0], r[7] if len(r) > 7 else "-") for r in rows if r[0]]
    for lbl, h in rows:
        if h in ("", "-") or not os.path.isfile(h):
            continue
        ht = SF.read(h)
        hit = sorted(ticket_tokens(ht) & (brs | wts))
        if hit:
            return lbl, f"{lbl} 的派工單 {h} 分支／worktree 欄＝本單 {hit[0]}"
        if tid and BT.task_id(h, ht) == tid:
            return lbl, f"{lbl} 的派工單 {h} Task ID＝本單 {tid}"
    if wts:
        for lbl, cs in sorted(pane_cwds({lb for lb, _ in rows}, herdr).items()):
            w = next((w for c in cs for w in sorted(wts) if inside(c, w)), "")
            if w:
                return lbl, f"{lbl} 的 pane cwd 在本單 worktree {w} 內"
    return None


def worked(root, path, slots, herdr=None):
    r = worker(root, path, slots, herdr)
    return r[1] if r else None


def rel_live(slots):
    """swe_slots 輸出中活著的 rel-swe-* tab label。"""
    return [ln.split("\t")[0] for ln in slots.splitlines() if ln.startswith("rel-swe-")]


def rel_queued(path, slots, rel_on):
    """→ 給 rel-triage 的排隊提醒｜None：rel-* tab 啟用、出版線修正單、rel-swe 名額已滿（REL_CAP）。"""
    text = SF.read(path)
    if not rel_on or not text or not REL_FIX_RE.search(text):
        return None
    live = rel_live(slots)
    if len(live) < L.REL_CAP:
        return None
    tid = L.safe_text(BT.task_id(path, text) or "?", 120)
    return (f"推進器【出版線修正單排隊】（事實核對）：{L.safe_text(str(path), 120)}（Task ID {tid}）尚無 rel-swe 在做；"
            f"rel-swe 名額 {len(live)}/{L.REL_CAP}（{'、'.join(L.safe_text(x, 40) for x in live)}）已滿，依 roles.md rel-swe 名額與功能 swe 互不計入、"
            f"互不搶佔，維持排隊（不搶佔功能 swe、不上報）。名額一釋出（rel-swe tab 關閉）立即以單上已取的號開 tab 派本單。")


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", default=".")
    sub = ap.add_subparsers(dest="cmd", required=True)
    w = sub.add_parser("worked")
    w.add_argument("ticket")
    q = sub.add_parser("relq")
    q.add_argument("ticket")
    a = ap.parse_args(argv)
    if a.cmd == "relq":
        msg = rel_queued(a.ticket, sys.stdin.read(), bool(os.environ.get("REL_ON", "").strip()))
        if msg:
            print(msg)
        return 0 if msg else 1
    why = worked(a.root, a.ticket, sys.stdin.read())
    if why:
        print(why)
        return 0
    return 1


if __name__ == "__main__":
    sys.exit(main())
