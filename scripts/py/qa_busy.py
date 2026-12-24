#!/usr/bin/env -S python3 -I
"""qa tab 是否仍有工作：qa_gate.py 關 qa tab 前呼叫（2026-12-23 QA-GATE-background-close）。

起因：2026-12-23 11:39:02 qa_gate 以「qa 閒置 28 分且無未完成驗收批次」關掉 qa tab，但 qa 正在背景跑 3 個 shell
（QA-FOLLOWUP2 第 4 項的腳本），還有兩張 lead 直接派的未結單（不寫 .qa-accept-ids）在等回歸鎖；agent 等背景工作時狀態也是 done。

兩項檢查，任一成立就不關：
  a) 背景行程：`herdr pane process-info --pane P` 的 shell_pid 與 foreground_processes（前景 agent）的 pid，走 /proc 行程樹；
     背景行程＝前景 agent 的子行程＋shell 的子行程（前景 agent 本身除外），殭屍（Z）不算。不比對畫面文字。
     /proc 位置 QA_BUSY_PROC（測試用假 /proc：<pid>/stat、uptime）。
  b) 未結單：work_audit.open_handoffs(root, now, "qa")（與工作歸屬稽核同一套範圍與結案判定），最後進展距今 < 門檻×ESCALATE_X（2 倍）。
背景行程最久的一個 ≥ QA_BG_MAX_SEC（預設 7200 秒）→ 不關，改推 lead 一次（key：.pump/qa-bgover-<tab>-<pid>；lead 忙碌時下一輪再送）。
判斷結果有變才寫 patrol.log 一行（.pump/qa-busy-last），寫明背景行程數、未結單數。
"""
import os
import re
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import pr_lib as L  # noqa: E402
import work_audit as W  # noqa: E402


def proc_table(proc):
    """→ {pid: (ppid, state, age 秒)}；讀不到 → {}。"""
    proc = Path(proc)
    try:
        up = float((proc / "uptime").read_text().split()[0])
    except (OSError, ValueError, IndexError):
        return {}
    hz = os.sysconf("SC_CLK_TCK")
    out = {}
    for d in proc.iterdir() if proc.is_dir() else []:
        if not d.name.isdigit():
            continue
        try:
            rest = (d / "stat").read_text().rpartition(")")[2].split()
            out[int(d.name)] = (int(rest[1]), rest[0], max(0.0, up - int(rest[19]) / hz))
        except (OSError, ValueError, IndexError):
            continue
    return out


def bg_procs(pane, proc=None):
    """pane 下的背景行程 → [(pid, 秒)]（最久的在前）；herdr process-info 失敗 → None。"""
    j = L.run_json(["herdr", "pane", "process-info", "--pane", pane], timeout=30)
    info = ((j or {}).get("result") or {}).get("process_info")
    if not isinstance(info, dict) or not str(info.get("shell_pid") or "").isdigit():
        return None
    shell = int(info["shell_pid"])
    fg = {int(p["pid"]) for p in info.get("foreground_processes") or [] if isinstance(p, dict) and str(p.get("pid") or "").isdigit()} - {shell}
    tab = proc_table(proc or os.environ.get("QA_BUSY_PROC") or "/proc")
    parents = fg | {shell}
    bg = [(pid, age) for pid, (ppid, st, age) in tab.items() if ppid in parents and pid not in fg and st != "Z"]
    return sorted(bg, key=lambda x: -x[1])


def open_tickets(root, now):
    """交給 qa、未結且最後進展 < 門檻×ESCALATE_X 的交接單 → [(單名, 最後進展分鐘)]。"""
    return [(i.id, i.age_min(now)) for i in W.open_handoffs(root, now, "qa") if now - i.progress < i.thr * 60 * W.ESCALATE_X]


def _log_once(ctx, tab, msg, write):
    f = ctx.pump_dir / "qa-busy-last"
    key = f"{tab} {re.sub(r'[0-9]+ ?(分|秒|小時)', '', msg)}"   # 時間變動不算新狀態
    try:
        old = f.read_text(encoding="utf-8").strip()
    except OSError:
        old = ""
    if write and old != key:
        ctx.pump_dir.mkdir(parents=True, exist_ok=True)
        f.write_text(key + "\n", encoding="utf-8")
        ctx.log("pump", f"qa-gate：{msg} → 不關 tab")


def _notify_lead(ctx, tab, pane, bg, write):
    """背景行程逾時 → 推 lead 一次。→ 結果行。"""
    pid, age = bg[0]
    key = ctx.pump_dir / f"qa-bgover-{re.sub(r'[^A-Za-z0-9]', '_', tab)}-{pid}"
    head = f"背景行程 {len(bg)} 個，最久 pid {pid} 已 {int(age // 60)} 分"
    if not write:
        return f"QA-GATE PLAN BG-OVERDUE {tab}（{head}）"
    if key.exists():
        return f"QA-GATE WAIT {head}（已通知 lead）"
    j = L.run_json(["herdr", "agent", "get", L.LEAD_PANE], timeout=60)
    if ((((j or {}).get("result") or {}).get("agent") or {}).get("agent_status") or "none") not in ("idle", "done"):
        return f"QA-GATE WAIT {head}（lead 忙碌，下一輪再通知）"
    msg = (f"推進器（qa 閘門）：qa tab {tab}（{pane}）閒置，但{head}仍未結束，qa_gate.py 不自動關 tab。"
           f"請查 qa 是否卡住（handoff.md 卡住的 agent）：仍需要就讓 qa 跑完；不需要就請 qa 結束背景行程，閘門下一輪會關 tab 讓規則 6 重開。")
    if L.run(["herdr", "agent", "prompt", L.LEAD_PANE, L.safe_text(msg, 1200)], timeout=60)[0]:
        return f"QA-GATE WAIT {head}（通知 lead 失敗，下一輪再送）"
    ctx.pump_dir.mkdir(parents=True, exist_ok=True)
    key.touch()
    ctx.log("pump", f"qa-gate：qa tab {tab} {head}（≥ {int(os.environ.get('QA_BG_MAX_SEC') or 7200) // 60} 分）→ 通知 lead，不關 tab")
    return f"QA-GATE BG-OVERDUE-SENT {tab}"


def hold(ctx, tab, pane, now, write):
    """→ (結果行 list，空＝可關；判斷依據字串，寫進關 tab 的 log)。"""
    bg = bg_procs(pane)
    if bg is None:
        return [f"QA-GATE WAIT herdr pane process-info {pane} 失敗（無法判斷背景行程）"], ""
    tk = open_tickets(str(ctx.root), now)
    basis = f"背景行程 {len(bg)}、未結單 {len(tk)}"
    if bg and bg[0][1] >= int(os.environ.get("QA_BG_MAX_SEC") or 7200):
        _log_once(ctx, tab, f"qa 閒置但{basis}（背景行程逾時）", write)
        return [_notify_lead(ctx, tab, pane, bg, write)], basis
    if bg or tk:
        names = "、".join(n for n, _ in tk[:5])
        why = f"qa 閒置但仍有工作：{basis}" + (f"（{names}）" if names else "")
        _log_once(ctx, tab, why, write)
        return [f"QA-GATE WAIT {why}"], basis
    return [], basis
