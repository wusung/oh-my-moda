#!/usr/bin/env -S python3 -I
"""qa tab 閘門：殘留的 qa tab 不得永久擋住推進器規則 6（驗收）（2026-12-14 v0.6.0 正式版卡在 D-019、SA-248）。

起因：規則 6 只在「qa tab 不存在」時開 qa 派驗收；規則 9 只在兩種情況關 qa tab——
  (1) .qa-accept-ids 有內容且指派的 Task ID 驗收檔都已 commit；(2) .qa-started 之後 main 有新的 docs/bootstrap/ 報告。
2026-12-12 13:35 有人手動以 qa-start.sh 跑 ACCEPT-procedure-qa.md（不經規則 6，.qa-accept-ids 是空的），
驗收檔寫在 docs/acceptance/ 而不是 docs/bootstrap/ → 兩個條件都不成立，qa tab 閒置兩天沒關，規則 6 從此不再派。

由 pump.sh 規則 6 之後一行呼叫，帶本輪待驗收的 Task ID（規則 6 的 qa_ids）：
  qa_gate.py --root R pump [ID…]    執行
  qa_gate.py --root R plan [ID…]    乾跑：只印判斷與會採取的動作，不關 tab、不推送、不寫狀態檔
判斷（只看 label 為 qa 的 tab）：
  a) qa 閒置（idle／done）≥ 寬限期，且沒有未完成的驗收批次（.qa-accept-ids 空，或列的 Task ID 驗收檔都已在 main 且未過期）
     → 關 qa tab、清空 .qa-accept-ids 並把 mtime 退回 1 小時（規則 6 下一輪立刻重開派工）、記一行 log。
     寬限期：有待驗收的 ID → QA_IDLE_GRACE_PENDING（預設 300 秒）；沒有 → QA_IDLE_GRACE（預設 900 秒）。
     閒置起點記在 .pump/qa-idle-since（「<pane> <epoch>」），qa 變成 working 即刪。
     有未完成批次時不關（規則 9 會推 qa 繼續）。
  b) a 成立時再查 qa_busy.py（任一成立就不關）：qa pane 行程樹仍有背景行程；交給 qa 的未結單最後進展未超過稽核門檻 2 倍（work_audit 共用判斷）。
     背景行程 ≥ QA_BG_MAX_SEC（預設 7200 秒）→ 不關、推 lead 一次。關 tab 的 log 寫明背景行程數、未結單數（2026-12-23 QA-GATE-background-close）。
  c) 有待驗收的 ID、qa tab 存在，且距最後進展（.qa-started、main 上 docs/acceptance／docs/bootstrap 最後 commit 取最新）
     ≥ QA_STALE_SEC（預設 7200 秒）→ 【回覆 coordinator】一次（key：.pump/qa-stale-<tab>-<ID 雜湊>；coordinator 忙碌時下一輪再送）。
最後一行：QA-GATE NOTAB | QA-GATE CLOSE <tab> <pane> | QA-GATE WAIT <原因> | QA-GATE STALE-SENT <tab> | QA-GATE BG-OVERDUE-SENT <tab> | （plan 模式前綴 PLAN）
"""
import hashlib
import os
import re
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import acc_stale  # noqa: E402
import pr_lib as L  # noqa: E402
import qa_busy as QB  # noqa: E402  關 tab 前：背景行程／未結 qa 單（2026-12-23 QA-GATE-background-close）

ID_RE = re.compile(r"^[A-Za-z]+-[0-9A-Za-z-]+$")


def herdr_json(*args):
    return L.run_json(["herdr", *args], timeout=60)


def qa_tab():
    """→ (tab_id, pane_id)；herdr 失敗 → (None, None)；沒有 qa tab → ("", "")。"""
    t = herdr_json("tab", "list", "--workspace", L.WS)
    if not isinstance(t, dict) or not isinstance(t.get("result"), dict):
        return None, None
    tab = next((x.get("tab_id") for x in t["result"].get("tabs") or [] if isinstance(x, dict) and x.get("label") == "qa"), "")
    if not tab:
        return "", ""
    p = herdr_json("pane", "list", "--workspace", L.WS)
    panes = ((p or {}).get("result") or {}).get("panes") or []
    return tab, next((x.get("pane_id") for x in panes if isinstance(x, dict) and x.get("tab_id") == tab), "") or ""


def status(pane):
    j = herdr_json("agent", "get", pane)
    return (((j or {}).get("result") or {}).get("agent") or {}).get("agent_status") or "none"


def mtime(p):
    try:
        return p.stat().st_mtime
    except OSError:
        return 0.0


def last_commit(ctx, *paths):
    rc, o, _ = ctx.git("log", "-1", "--format=%ct", "main", "--", *paths)
    return int(o.strip()) if rc == 0 and o.strip().isdigit() else 0


def accepted(ctx, i):
    """同 lib-roles.sh accepted：main 上有 docs/acceptance/<ID>.md，且未過期（acc_stale.py：驗收後沒有帶 ID 的 crates commit、也沒有該任務 swe 分支的 PR 合併，且實測部署不缺目前部署含的該任務程式 commit）。"""
    return acc_stale.check(ctx, i)[0] == "fresh"


def batch(ctx):
    try:
        return [x.strip() for x in (ctx.coord / ".qa-accept-ids").read_text(encoding="utf-8").splitlines() if ID_RE.match(x.strip())]
    except OSError:
        return []


def idle_since(ctx, pane, idle, now, write):
    f = ctx.pump_dir / "qa-idle-since"
    try:
        p, t = f.read_text(encoding="utf-8").split()
        since = float(t) if p == pane else None
    except (OSError, ValueError):
        since = None
    if not idle:
        if write:
            f.unlink(missing_ok=True)
        return None
    if since is None:
        since = now
        if write:
            ctx.pump_dir.mkdir(parents=True, exist_ok=True)
            f.write_text(f"{pane} {int(now)}\n", encoding="utf-8")
    return since


def close(ctx, tab, pane, why):
    rc, _, _ = L.run(["herdr", "tab", "close", tab], timeout=60)
    if rc:
        return f"QA-GATE WAIT herdr tab close {tab} 失敗"
    f = ctx.coord / ".qa-accept-ids"
    f.write_text("", encoding="utf-8")
    old = time.time() - 3600
    os.utime(f, (old, old))   # 同規則 9：退回 mtime，規則 6 下一輪不必再等 10 分鐘
    (ctx.pump_dir / "qa-idle-since").unlink(missing_ok=True)
    ctx.log("pump", f"qa-gate：{why} → tab close（{tab} {pane}）")
    return f"QA-GATE CLOSE {tab} {pane}"


def stale(ctx, tab, pending, now, write):
    """c) 有待驗收、qa tab 在、距最後進展 ≥ QA_STALE_SEC → 【回覆 coordinator】一次。→ 結果行或 ""。"""
    thr = int(os.environ.get("QA_STALE_SEC") or 7200)
    ids = ctx.coord / ".qa-accept-ids"   # 規則 6 剛派一批（寫 .qa-accept-ids）也算進展：新開的 qa tab 不得立刻判逾時（2026-12-14 wD:t11G 開 tab 同一輪即通知）
    batch = mtime(ids) if ids.exists() and ids.read_text(encoding="utf-8").strip() else 0
    last = max(mtime(ctx.coord / ".qa-started"), batch, last_commit(ctx, "docs/acceptance", f"{ctx.rs}/docs/acceptance", "docs/bootstrap"))
    if now - last < thr:
        return ""
    key = ctx.pump_dir / f"qa-stale-{re.sub(r'[^A-Za-z0-9]', '_', tab)}-{hashlib.sha1(' '.join(sorted(pending)).encode()).hexdigest()[:10]}"
    if key.exists():
        return ""
    ids = " ".join(pending)
    msg = (f"【回覆 coordinator】推進器（qa 閘門）：qa tab {tab} 已 {int((now - last) // 60)} 分沒有驗收進展（.qa-started／docs/acceptance 最後 commit），"
           f"待驗收：{ids}。qa 閒置超過寬限期會由 qa_gate.py 自動關 tab 讓規則 6 重開；仍在 working 則請查 qa 是否卡住（handoff.md 卡住的 agent）。")
    if not write:
        return f"QA-GATE PLAN STALE {tab}（{ids}）"
    if status(L.COORD_PANE) not in ("idle", "done"):
        return ""
    if L.run(["herdr", "agent", "prompt", L.COORD_PANE, L.safe_text(msg, 1200)], timeout=60)[0]:
        return ""
    ctx.pump_dir.mkdir(parents=True, exist_ok=True)
    key.touch()
    ctx.log("pump", f"qa-gate：qa tab {tab} 逾 {thr // 60} 分無驗收進展（待驗收 {ids}）→ 【回覆 coordinator】")
    return f"QA-GATE STALE-SENT {tab}"


def gate(ctx, pending, write=True, now=None):
    now = now or time.time()
    tab, pane = qa_tab()
    if tab is None:
        return ["QA-GATE WAIT herdr tab list 失敗"]
    if not tab:
        if write:
            (ctx.pump_dir / "qa-idle-since").unlink(missing_ok=True)
        return ["QA-GATE NOTAB"]
    st = status(pane) if pane else "none"
    idle = st in ("idle", "done")
    since = idle_since(ctx, pane, idle, now, write)
    left = [i for i in batch(ctx) if not accepted(ctx, i)]
    out = []
    s = stale(ctx, tab, pending, now, write) if pending else ""
    if s:
        out.append(s)
    if not idle:
        return out + [f"QA-GATE WAIT qa {st}"]
    if left:
        return out + [f"QA-GATE WAIT 驗收批次未完成：{' '.join(left)}（規則 9 推 qa 繼續）"]
    grace = int(os.environ.get("QA_IDLE_GRACE_PENDING" if pending else "QA_IDLE_GRACE") or (300 if pending else 900))
    idle_s = now - since
    if idle_s < grace:
        return out + [f"QA-GATE WAIT qa 閒置 {int(idle_s)}s < {grace}s"]
    busy, basis = QB.hold(ctx, tab, pane, now, write)
    if busy:
        return out + busy
    why = f"qa 閒置 {int(idle_s // 60)} 分且無未完成驗收批次、{basis}" + (f"（規則 6 待驗收：{' '.join(pending)}）" if pending else "")
    if not write:
        return out + [f"QA-GATE PLAN CLOSE {tab} {pane}：{why}"]
    return out + [close(ctx, tab, pane, why)]


def order(ctx, ids):
    """規則 6 派 qa 的順序：正式版阻斷項（.pump/promote-wait-ids，pump.sh 1b 由 PROMOTE WAIT 寫入）排最前，其餘保持原順序
    （2026-12-14：v0.6.0 只差 D-019、SA-248，qa 重開後一批 5 項把 SA-248 擠到下一批）。"""
    try:
        first = set((ctx.pump_dir / "promote-wait-ids").read_text(encoding="utf-8").split())
    except OSError:
        first = set()
    ids = list(dict.fromkeys(ids))   # 重複 ID 只留第一個：規則 6 的 PM 判定候選（backlog Deployed＋swe 任務）兩邊會重複，2026-12-16 起同用此順序
    return [i for i in ids if i in first] + [i for i in ids if i not in first]


def main(argv):
    if len(argv) < 3 or argv[0] != "--root" or argv[2] not in ("pump", "plan", "order"):
        print("QA-GATE WAIT 用法：qa_gate.py --root R pump|plan|order [ID…]")
        return 2
    ctx = L.Ctx(argv[1])
    if argv[2] == "order":   # 每行一個 ID（pump.sh 規則 6 以 mapfile 讀回）
        print("\n".join(order(ctx, [a for a in argv[3:] if ID_RE.match(a)])))
        return 0
    pending = [a for a in argv[3:] if ID_RE.match(a)]
    for ln in gate(ctx, pending, write=argv[2] == "pump"):
        print(ln)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
