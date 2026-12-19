#!/usr/bin/env -S python3 -I
"""出版專用臨時角色 tab（rel-triage／rel-pm）的開啟、推送與收尾（使用者 2026-12-10：「把 release 的資源用獨立的資源處理 swe, pm, triage 等。
都獨立的。不與原本功能開發資源排擠」「release 專用的 用完即關 不要開著」）。規則正本：skill reference/roles.md rel-triage／rel-pm 一節。

角色與 label：rel-triage、rel-pm 各最多 1 個 tab（本腳本依 label 找現有 tab，沒有才建立）；rel-swe-<n> 由 swe-fix-start.sh／rel-triage 開（不經本腳本）。
都不佔功能 swe 名額（CAP 2）；rel-swe 另有上限 REL_CAP（lib-roles.sh）。pane 一律依 label 動態查 herdr tab list／pane list，不寫死。

停用（預設，使用者 2026-12-14）：docs/coordination/.pump/rel-tabs-on 不存在 → push 改推常駐 triage／pm（rel-triage→triage、rel-pm→pm），
  不開 tab；rel-swe 改用一般 swe 名額（lib-roles.sh REL_ON）。close 照舊（只關仍開著的舊 rel-* tab）。

用法：
  rel_start.py --root R push <rel-triage|rel-pm> --msg <訊息>
      tab 已存在：agent idle／done → 推送訊息；忙碌 → 不送（同推進器 push：下一輪再推）。
      tab 不存在：herdr tab create --label <label> --cwd R --no-focus → pane run moda → 等 idle（最多 120 秒）→ 推送。
      訊息中的交接單絕對路徑（R/handoff/*.md）記入工作紀錄 docs/coordination/.rel/<label>.jobs（收尾判斷用）。
      最後一行：REL PUSHED <label> <pane> | REL STARTED <label> <pane>（exit 0）| REL BUSY <label> <pane> | REL SKIP <原因>（exit 1）
  rel_start.py --root R close
      推進器收尾（pump.sh 每輪一行呼叫）：rel-triage／rel-pm tab 的 agent idle／done、距上次推送 ≥ REL_CLOSE_GRACE 秒（預設 600），
      且工作紀錄的交接單都已結（不存在＝已歸檔；*-triage.md：Reply 區有交接單絕對路徑或 **不需修：**，同 pump.sh is_reply_done；
      其他：Reply 區有結案標記〔Done／結案／作廢／取消／不需修／規劃完成／裁決完成／釐清完成〕或引用其他交接單絕對路徑；程序單與範本〔procedure／template〕不算工作單）
      → herdr tab close、清工作紀錄。每關一個印一行 `REL CLOSED <label> <pane>`；herdr 查不到 → 不動作。
      仍有工作時推進器規則照常推送，本腳本會重新開 tab（對話不保留：交接單與 Reply 是唯一狀態）。
  rel_start.py --root R pane <label>      印該 label 的 pane（沒有印空行）
"""
import fcntl
import os
import re
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import pr_lib as L  # noqa: E402

LABELS = ("rel-triage", "rel-pm")
# 停用臨時 tab（使用者 2026-12-14：「移除 rel-* 相關的 agent。因為現在同時可以跑的 agent 太少了」）：預設停用，
# 出版工作改推常駐的 triage／pm（忙碌不送，下一輪再推），不開 tab；docs/coordination/.pump/rel-tabs-on 存在才恢復舊行為。
RESIDENT = {"rel-triage": "triage", "rel-pm": "pm"}


def tabs_on(ctx):
    return (ctx.coord / ".pump" / "rel-tabs-on").exists()
CLOSE_RE = re.compile(r"^\s*\*\*(Done|結案|作廢|取消|不需修|規劃完成|裁決完成|釐清完成)[^*]*\*\*")   # 同 work_audit.py CLOSE_RE
NOFIX_RE = re.compile(r"\*\*不需修[：:](\*\*|[^*\n]+\*\*)")   # 同 work_audit.py NOFIX_RE（粗體可包理由）
INTRO = {
    "rel-triage": "你是 rel-triage（出版專用臨時角色：只處理 RELEASE-fail／REGRESS／backport／凍結線修正，派 rel-swe-<n>；規則 skill reference/roles.md rel-triage 一節；用完由推進器關 tab，狀態一律寫在交接單 Reply）。",
    "rel-pm": "你是 rel-pm（出版專用臨時角色：出版計畫、排除、changelog、正式版標記、rc 驗收判定；規則 skill reference/roles.md rel-pm 一節；用完由推進器關 tab，狀態一律寫在交接單 Reply）。",
}


def herdr_json(*args):
    return L.run_json(["herdr", *args], timeout=60)


def lists():
    t = herdr_json("tab", "list", "--workspace", L.WS)
    p = herdr_json("pane", "list", "--workspace", L.WS)
    if not isinstance(t, dict) or not isinstance(t.get("result"), dict):
        return None, None   # herdr 失敗：不判定（不得當成沒有 tab 而重開）
    return t["result"].get("tabs") or [], ((p or {}).get("result") or {}).get("panes") or []


def find(label, tabs, panes):
    """label → (tab_id, pane_id)；沒有 → ("", "")。"""
    for t in tabs or []:
        if isinstance(t, dict) and t.get("label") == label:
            pane = next((p.get("pane_id") for p in panes or [] if isinstance(p, dict) and p.get("tab_id") == t.get("tab_id")), "")
            return t.get("tab_id") or "", pane or ""
    return "", ""


def status(pane):
    j = herdr_json("agent", "get", pane)
    return (((j or {}).get("result") or {}).get("agent") or {}).get("agent_status") or "none"


def jobs_file(ctx, label):
    return ctx.coord / ".rel" / f"{label}.jobs"


def record(ctx, label, msg):
    f = jobs_file(ctx, label)
    f.parent.mkdir(parents=True, exist_ok=True)
    paths = sorted(set(re.findall(re.escape(str(ctx.handoff)) + r"/[^\s/`'\"）)，。]+\.md", msg))) or ["-"]
    with open(f, "a", encoding="utf-8") as fh:
        for p in paths:
            fh.write(f"{int(time.time())}\t{p}\n")


def prompt(ctx, label, pane, msg):
    rc, _, _ = L.run(["herdr", "agent", "prompt", pane, f"{INTRO[label]}{msg}"], timeout=60)
    if rc:
        return False
    record(ctx, label, msg)
    return True


def push(ctx, label, msg):
    if label not in LABELS:
        return f"REL SKIP 不支援的 label {label}（只限 {'／'.join(LABELS)}；rel-swe 由 swe-fix-start.sh 開）", 1
    lock = open(ctx.coord / ".rel-start.lock", "w")
    for _ in range(60):
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            break
        except OSError:
            time.sleep(3)
    else:
        return "REL SKIP 另一個 rel_start 執行中", 1
    tabs, panes = lists()
    if tabs is None:
        return "REL SKIP herdr tab list 失敗", 1
    if not tabs_on(ctx):
        _, pane = find(RESIDENT[label], tabs, panes)
        if not pane:
            return f"REL SKIP 找不到常駐 {RESIDENT[label]} tab（rel-* 臨時 tab 已停用）", 1
        if status(pane) not in ("idle", "done"):
            return f"REL BUSY {RESIDENT[label]} {pane}", 1
        rc, _, _ = L.run(["herdr", "agent", "prompt", pane, f"【出版工作（原 {label}，臨時 tab 已停用，由你處理）】{msg}"], timeout=60)
        if rc:
            return f"REL SKIP 推送失敗（{RESIDENT[label]} {pane}）", 1
        ctx.log("rel", f"push {label} → 常駐 {RESIDENT[label]} {pane}")
        return f"REL PUSHED {RESIDENT[label]} {pane}", 0
    _, pane = find(label, tabs, panes)
    if pane:
        if status(pane) not in ("idle", "done"):
            return f"REL BUSY {label} {pane}", 1
        if not prompt(ctx, label, pane, msg):
            return f"REL SKIP 推送失敗（{label} {pane}）", 1
        ctx.log("rel", f"push {label} {pane}")
        return f"REL PUSHED {label} {pane}", 0
    j = herdr_json("tab", "create", "--workspace", L.WS, "--label", label, "--cwd", str(ctx.root), "--no-focus")
    pane = ((((j or {}).get("result") or {}).get("root_pane") or {}).get("pane_id")) or ""
    if not pane:
        return "REL SKIP 建立 tab 失敗", 1
    L.run(["herdr", "pane", "run", pane, "moda"], timeout=60)
    for _ in range(int(os.environ.get("REL_START_WAIT_N") or 40)):
        if status(pane) == "idle":
            break
        time.sleep(3)
    if not prompt(ctx, label, pane, msg):
        return f"REL SKIP 派工失敗（{label} {pane}）", 1
    ctx.log("rel", f"start {label} {pane}")
    return f"REL STARTED {label} {pane}", 0


def job_done(ctx, path):
    p = Path(path)
    if path == "-" or re.search(r"procedure|template", p.name, re.I):
        return True
    if not p.exists():
        return True   # 已歸檔（移到 handoff/archive/）
    reply = L.reply_section(p) or ""
    hd = str(ctx.handoff) + "/"
    for ln in reply.splitlines():
        if p.name.endswith("-triage.md"):
            if hd in ln or NOFIX_RE.search(ln):
                return True
        elif CLOSE_RE.match(ln) or (hd in ln and ln.replace(str(p), "").find(hd) >= 0):
            return True
    return False


def close(ctx, now=None):
    now = now or time.time()
    tabs, panes = lists()
    if tabs is None:
        return []
    out = []
    grace = int(os.environ.get("REL_CLOSE_GRACE") or 600)
    for label in LABELS:
        tab, pane = find(label, tabs, panes)
        if not tab:
            continue
        f = jobs_file(ctx, label)
        try:
            rows = [ln.split("\t", 1) for ln in f.read_text(encoding="utf-8").splitlines() if "\t" in ln]
            last = f.stat().st_mtime
        except OSError:
            rows, last = [], 0.0
        if now - last < grace or (pane and status(pane) not in ("idle", "done")):
            continue
        if not all(job_done(ctx, p) for _, p in rows):
            continue
        rc, _, _ = L.run(["herdr", "tab", "close", tab], timeout=60)
        if rc == 0:
            f.unlink(missing_ok=True)
            ctx.log("rel", f"close {label} {pane}（工作紀錄 {len(rows)} 筆皆已結、閒置）")
            out.append(f"REL CLOSED {label} {pane}")
    return out


def main(argv):
    if len(argv) < 3 or argv[0] != "--root":
        print("REL SKIP 用法：rel_start.py --root R push <label> --msg <訊息> | close | pane <label>")
        return 2
    ctx = L.Ctx(argv[1])
    cmd, rest = argv[2], argv[3:]
    if cmd == "push" and len(rest) == 3 and rest[1] == "--msg":
        line, rc = push(ctx, rest[0], rest[2])
        print(line)
        return rc
    if cmd == "close" and not rest:
        for ln in close(ctx):
            print(ln)
        return 0
    if cmd == "pane" and len(rest) == 1:
        tabs, panes = lists()
        print(find(rest[0], tabs, panes)[1])
        return 0
    print("REL SKIP 用法：rel_start.py --root R push <label> --msg <訊息> | close | pane <label>")
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
