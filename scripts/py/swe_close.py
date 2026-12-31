#!/usr/bin/env -S python3 -I
"""推進器規則 2 關 swe tab 前的最後核對（pump.sh 在 swe_facts 判 wait／done 且 pane 閒置時一行呼叫）。

事件 2026-12-23 22:48:08：推進器以「D-224 已開 task PR 或 PR 已合入」關閉 swe-20262346（wD:t2XB），當時這位 swe 已由 lead
以 prompt 改派 D-217 解衝突，畫面顯示 `done … 2 shells still running`（背景兩組測試）；關 tab 中斷測試，要另開 swe 重跑。

用法：swe_close.py --root R <label> <tab> <pane> <stage> <Task ID> [<pane cwd>…]
  結束碼 0＝已關 tab（呼叫端清 done-<label>／swe-dec-<label>、設 TABS_CHANGED）；1＝延後或關閉失敗；2＝參數錯誤。stdout 不輸出，決定記 patrol.log [pump]。
  stage 為 wait／done（規則 2 完工）、held（lead 裁決停放，2026-12-26 SWE-hold）或 decide（規則 2 decide 逾 SWE_DECIDE_ESC，TLA+ 缺陷 4，2026-12-24：原本直接 herdr tab close，
  不看背景 shell 與改派）；兩者核對與延後上限相同，只有 log 句子不同。
用法二：swe_close.py --root R holder <Task ID>
  派工去重（swe-fix-start.sh，推進器規則 10 經它派修；TLA+ 缺陷 5）：逐一看 (rel-)swe tab（swe-ommd 除外），以 swe_facts 算該 tab 本身的任務，
  再以下方①判斷是否已改派到 <Task ID> 且該任務尚未完成 → stdout 印該 tab label、結束碼 0；沒有 → 結束碼 1（不輸出）。

判斷（依序）：
  ① 改派：這位 swe 正在做比 tab 名稱對到的派工單更新、且尚未完成的任務 → 延後。來源兩種：
     a. 頂層交接單（不含 *-<label>.md）內文有「執行者：<label>」（容許粗體與半形冒號），且 mtime 比本人最新派工單新；
     b. 最近一次引用可判定交接單的 prompt（herdr pane list 的 agent_session → ~/.claude/projects/*/<session>.jsonl，
        由新到舊看最後 PROMPT_SCAN 則使用者 prompt，第一則提到「本人單據或可判定負責人的交接單」者為準）引用了別的任務的交接單。
        只引用其他文件（PR-N-review.md、程序單等判不出負責人的單據）的 prompt 跳過、往更舊的看（TLA+ 缺陷 6，2026-12-24：
        改派後再收到一則只引用 review 紀錄的 prompt，原本以它為準 → 判不出改派）。
     可判定的交接單：<任務>-<swe label>.md（派工單）、<TaskID>-verify-fail.md／-merge-platform.md（由 PR 紀錄 **分支：** <TaskID>-<swe label> 找原 label）；
     以 swe_facts.facts(原 label) 算該任務階段，不是 wait／done／unknown → 尚未完成。程序單等其他交接單不算。
  ② 背景工作：`herdr pane read <pane> --source recent --lines 40` 畫面有「N shells still running」「N shells」「N bashes」「N background tasks」（N≥1），
     或 /proc 中環境變數 HERDR_PANE_ID＝此 pane、cmdline 含 Claude Code shell snapshot（`/shell-snapshots/snapshot-`）的行程仍在執行
     （pane 已閒置，還在跑的就是背景 shell）→ 延後。
  延後上限：第一次延後的時間記在 .pump/swe-close-defer-<label>（內容 `<首次延後 epoch> <Task ID> <原因>`；每次延後更新 mtime）。
    背景工作上限 BUSY_MAX、改派上限 REASSIGN_MAX（取適用者）；超過 → 照常關 tab 並記 log（避免永遠佔 swe 名額）。
    同一 label 換了 Task ID，或上次延後距今超過 DEFER_GAP（中間不是連續閒置延後）→ 重新起算。
  都沒有 → herdr tab close，log 沿用原句「<label> <id> 已開 task PR（wait）或 PR 已合入（done）：<stage> → tab close（不等 review／合併結果）」。
"""
import json
import os
import re
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import pr_lib as L  # noqa: E402
import swe_facts as F  # noqa: E402

BUSY_MAX = 3600        # 背景工作延後上限（秒）：測試卡住也不永遠佔名額
REASSIGN_MAX = 7200    # 改派任務未完成的延後上限（秒）
DEFER_GAP = 1800       # 兩次延後間隔超過此值 → 重新起算（推進器備援 600 秒一輪）
SCREEN_LINES = 40
WORKING = frozenset({"working", "blocked"})
PROMPT_SCAN = 5
TAIL_BYTES = 4 << 20
PROJECTS = Path.home() / ".claude" / "projects"
PROC = Path("/proc")
SNAPSHOT_MARK = "/shell-snapshots/snapshot-"
# 背景工作只認兩種畫面：完成列／訊息列的「N shells still running」「N bashes running」「N background tasks」，
# 與底部狀態列整段的「· N shells」。CC 合併工具呼叫的摘要列（REQ-315「Ran 2 shell commands」）、
# 「1 bash scripts/x.sh」這類命令敘述都不算。
_UNIT = r"(?:background\s+)?(?:shells?|bash(?:es)?)"
RUN_RE = re.compile(
    rf"(?<![\w.])([1-9][0-9]*)\s+(?:{_UNIT}\s+(?:still\s+)?running\b"
    r"|background\s+tasks?\b(?!\s+(?:completed|finished|done|stopped|failed|killed)\b))", re.I)
BAR_RE = re.compile(rf"·\s*([1-9][0-9]*)\s+(?:{_UNIT}|background\s+tasks?)\s*(?=·|$)", re.I)
HANDOFF_REF_RE = re.compile(r"handoff/([A-Za-z0-9][A-Za-z0-9._-]*\.md)")
SWE_TICKET_RE = re.compile(r"^(.+?)-((?:rel-)?swe-[A-Za-z0-9]+)\.md$")
TASK_REC_RE = re.compile(rf"^({L.TASK_RE})-(?:verify-fail|merge-platform)\.md$")
DONE_STAGES = ("wait", "done", "unknown", "held")   # held：lead 裁決停放，不算改派未完成（SWE-hold 2026-12-26，PR #828 備註）


def executor_re(lbl):
    return re.compile(rf"執行者\s*(?:\*\*)?\s*[:：]\s*(?:\*\*)?\s*`?{re.escape(lbl)}(?![\w-])")


def mtime(p):
    try:
        return p.stat().st_mtime
    except OSError:
        return None


# ---------- ① 改派 ----------

def owner_of(ctx, name):
    """交接單檔名 → 負責該任務的 swe label；判不出 → ""。"""
    m = SWE_TICKET_RE.match(name)
    if m:
        return m.group(2)
    m = TASK_REC_RE.match(name)
    if not m:
        return ""
    b = L.RECORD_BRANCH_RE.search(F.read(ctx.handoff / f"{m.group(1)}-merge-platform.md"))
    br = b.group(1) if b else ""
    sm = L.SWE_SUFFIX_RE.search(br)
    return sm.group(0)[1:] if sm and br.startswith(m.group(1) + "-") else ""


def own_file(name, lbl, tid):
    return name.endswith(f"-{lbl}.md") or (bool(tid) and name.startswith(f"{tid}-"))


def executor_tickets(ctx, lbl, tid):
    """頂層交接單有「執行者：<label>」且比本人最新派工單新 → [檔名…]（新到舊）。"""
    own = F.latest_ticket(ctx.handoff, lbl)
    base = (mtime(own) if own else None) or 0
    rx = executor_re(lbl)
    hits = []
    for p in ctx.handoff.glob("*.md"):
        t = mtime(p)
        if t is None or t <= base or own_file(p.name, lbl, tid) or not p.is_file():
            continue
        if rx.search(F.read(p)):
            hits.append((t, p.name))
    return [n for _, n in sorted(hits, reverse=True)]


def pane_session(pane):
    """herdr pane list 的 agent_session.value（Claude Code session id）；取不到 → ""。"""
    j = L.run_json(["herdr", "pane", "list", "--workspace", L.WS], timeout=30)
    try:
        for p in j["result"]["panes"]:
            if p.get("pane_id") == pane:
                return str((p.get("agent_session") or {}).get("value") or "")
    except (TypeError, KeyError):
        pass
    return ""


def prompt_text(d):
    """transcript 一行 → 使用者 prompt 文字；不是 prompt（tool_result、meta、子代理回報）→ None。"""
    if d.get("type") != "user" or d.get("isMeta") or (d.get("origin") or {}).get("kind") in ("task-notification", "peer"):
        return None
    c = (d.get("message") or {}).get("content")
    if isinstance(c, list):
        c = "\n".join(x.get("text", "") for x in c if isinstance(x, dict) and x.get("type") == "text") or None
    if not isinstance(c, str) or c.startswith("<task-notification>"):
        return None
    return c


def recent_prompts(session, n=PROMPT_SCAN):
    """session transcript 最後 n 則使用者 prompt（新到舊）。"""
    if not re.fullmatch(r"[A-Za-z0-9-]{8,}", session or ""):
        return []
    files = sorted(PROJECTS.glob(f"*/{session}.jsonl"), key=lambda p: mtime(p) or 0, reverse=True)
    if not files:
        return []
    try:
        with open(files[0], "rb") as f:
            f.seek(0, 2)
            f.seek(max(0, f.tell() - TAIL_BYTES))
            lines = f.read().decode("utf-8", "replace").splitlines()
    except OSError:
        return []
    out = []
    for ln in reversed(lines):
        try:
            t = prompt_text(json.loads(ln))
        except (ValueError, AttributeError):
            continue
        if t is not None:
            out.append(t)
            if len(out) >= n:
                break
    return out


def prompt_tickets(ctx, lbl, tid, pane):
    """最近一則引用「本人單據或可判定負責人的交接單」的 prompt 中、屬別的任務的交接單 → [檔名…]；該 prompt 只引用本人單據 → []。
    只引用判不出負責人的文件（PR-N-review.md、程序單…）的 prompt 不算，往更舊的看（TLA+ 缺陷 6）。"""
    for text in recent_prompts(pane_session(pane)):
        refs = [n for n in dict.fromkeys(HANDOFF_REF_RE.findall(text)) if (ctx.handoff / n).is_file()]
        mine = [n for n in refs if own_file(n, lbl, tid)]
        other = [n for n in refs if n not in mine and owner_of(ctx, n)]
        if mine or other:
            return other
    return []


def reassigned(ctx, lbl, tid, pane, cwds):
    """改派到尚未完成的任務 → 說明字串；沒有 → ""。"""
    r = reassigned_task(ctx, lbl, tid, pane, cwds)
    return r[1] if r else ""


def reassigned_task(ctx, lbl, tid, pane, cwds):
    """改派到尚未完成的任務 → (該任務 Task ID, 說明字串)；沒有 → None。"""
    seen = set()
    for src, names in (("交接單「執行者」", executor_tickets(ctx, lbl, tid)), ("最近 prompt", prompt_tickets(ctx, lbl, tid, pane))):
        for name in names:
            owner = owner_of(ctx, name)
            if not owner or owner == lbl or name in seen:
                continue
            seen.add(name)
            try:
                stage, otid, _ = F.facts(ctx, owner, tuple(cwds))
            except Exception:   # noqa: BLE001 — 判不出就不擋關 tab（同 unknown）
                continue
            if stage not in DONE_STAGES and otid != tid:
                return otid, f"已改派 {otid}（{src}引用 handoff/{name}，該任務在「{stage}」）"
    return None


SWE_TAB_RE = re.compile(r"^(?:rel-)?swe-(?!ommd$).+$")


def holder(ctx, tid):
    """已改派到 tid（尚未完成）的 swe tab label；沒有 → ""（TLA+ 缺陷 5：派工去重原本只認 tab 名稱與修正單）。"""
    tabs = L.run_json(["herdr", "tab", "list", "--workspace", L.WS], timeout=30)
    panes = L.run_json(["herdr", "pane", "list", "--workspace", L.WS], timeout=30)
    try:
        tabs, panes = tabs["result"]["tabs"], panes["result"]["panes"]
    except (TypeError, KeyError):
        return ""
    for t in tabs:
        lbl = str(t.get("label") or "")
        ps = [p for p in panes if p.get("tab_id") == t.get("tab_id")]
        if not SWE_TAB_RE.match(lbl) or not ps:
            continue
        cwds = tuple(c for c in (ps[0].get("cwd"), ps[0].get("foreground_cwd")) if c)
        try:
            ltid = F.facts(ctx, lbl, cwds)[1]
        except Exception:   # noqa: BLE001 — 判不出本身任務：仍可由改派單據判斷
            ltid = ""
        if ltid == tid:
            continue
        r = reassigned_task(ctx, lbl, ltid, ps[0].get("pane_id", ""), cwds)
        if r and r[0] == tid:
            return lbl
    return ""


# ---------- ② 背景工作 ----------

def screen(pane):
    rc, out, _ = L.run(["herdr", "pane", "read", pane, "--source", "recent", "--lines", str(SCREEN_LINES)], timeout=30)
    return out if rc == 0 else ""


def screen_busy(text):
    """畫面最後 SCREEN_LINES 行 → 背景工作的那段字；沒有 → ""。

    底部狀態列（最後 PROMPT_SCAN 個非空行）有「· N shells」→ 忙。捲動紀錄只看最新一則
    完成列（✻ 開頭）或背景工作列：較新的完成列沒有背景工作 → 舊列已過期、不算。
    """
    lines = [ln.strip() for ln in text.splitlines()[-SCREEN_LINES:] if ln.strip()]
    for ln in reversed(lines):
        m = RUN_RE.search(ln)
        if m:
            return m.group(0).strip()
        if ln.startswith("✻"):
            break
    for ln in lines[-PROMPT_SCAN:]:
        m = BAR_RE.search(ln)
        if m:
            return m.group(0).lstrip("·").strip()
    return ""


def proc_busy(pane):
    """環境變數 HERDR_PANE_ID＝pane、cmdline 含 Claude Code shell snapshot 的行程數。"""
    want = f"HERDR_PANE_ID={pane}".encode()
    n = 0
    for d in PROC.glob("[0-9]*"):
        try:
            if SNAPSHOT_MARK.encode() not in (d / "cmdline").read_bytes():
                continue
            if want in (d / "environ").read_bytes().split(b"\0"):
                n += 1
        except OSError:
            continue
    return n


def busy(pane):
    s = screen_busy(screen(pane))
    if s:
        return f"畫面顯示背景工作「{s}」"
    n = proc_busy(pane)
    return f"pane 仍有 {n} 個背景 shell 行程" if n else ""


# ---------- 延後計時與關閉 ----------

def tab_working(tab):
    """關 tab 前重新查一次：該 tab 有 agent 正在執行 → pane 清單，否則 ""（TLA+ `NoCloseWorking`，2026-12-26）。

    推進器在本輪開頭取得狀態，之後的核對要讀畫面與 /proc；這段時間 agent 可能被喚醒。查不到清單時視為執行中（不關）。
    """
    j = L.run_json(["herdr", "pane", "list", "--workspace", L.WS], timeout=30)
    try:
        ps = [p for p in j["result"]["panes"] if p.get("tab_id") == tab]
    except (KeyError, TypeError):
        return "查不到 pane 狀態"
    return "、".join(str(p.get("pane_id")) for p in ps if p.get("agent_status") in WORKING)


def defer_file(ctx, lbl):
    return ctx.pump_dir / f"swe-close-defer-{lbl}"


def first_deferred(ctx, lbl, tid, now):
    f = defer_file(ctx, lbl)
    try:
        first, ftid = f.read_text(encoding="utf-8").split()[:2]
        if ftid == tid and now - f.stat().st_mtime <= DEFER_GAP:
            return float(first)
    except (OSError, ValueError):
        pass
    return None


def decide(ctx, lbl, tid, pane, cwds, now=None, stage="wait"):
    """('close', 說明) | ('defer', 說明)；延後會寫／更新計時檔，關閉前不動。"""
    now = now or time.time()
    r, b = reassigned(ctx, lbl, tid, pane, cwds), busy(pane)
    why = "；".join(x for x in (r, b) if x)
    cap = max(REASSIGN_MAX, BUSY_MAX) if r else BUSY_MAX
    if not why:
        return "close", ""
    first = first_deferred(ctx, lbl, tid, now)
    if first is not None and now - first >= cap:
        return "close", f"延後已 {int((now - first) // 60)} 分鐘達上限 {cap // 60} 分（{why}）→ 仍關 tab"
    f = defer_file(ctx, lbl)
    ctx.pump_dir.mkdir(parents=True, exist_ok=True)
    if first is None:
        f.write_text(f"{int(now)} {tid} {why}\n", encoding="utf-8")
        where = {"decide": "decide 逾時待關 tab", "held": "lead 裁決停放待關 tab"}.get(stage, "已在 wait／done")
        ctx.log("pump", f"{lbl} {tid} {where}，但{why} → 不關 tab，下一輪再判斷（上限 {cap // 60} 分）")
    os.utime(f, (now, now))
    return "defer", why


def main(argv):
    if len(argv) == 2 and argv[0] == "idle-check":
        # restart-tabs.sh／bypass-guard.sh 送 /exit 前：0＝沒有背景工作；1＝有（原因印在 stdout）。其他結束碼一律視為不可重啟。
        why = busy(argv[1]) if screen(argv[1]) else "讀不到 pane 畫面"
        print(why, end="")
        return 1 if why else 0
    if len(argv) == 4 and argv[0] == "--root" and argv[2] == "holder":
        lbl = holder(L.Ctx(argv[1]), argv[3])
        if lbl:
            print(lbl)
        return 0 if lbl else 1
    if len(argv) < 7 or argv[0] != "--root":
        print("用法：swe_close.py --root <repo> <label> <tab> <pane> <stage> <Task ID> [<pane cwd>…]", file=sys.stderr)
        return 2
    ctx = L.Ctx(argv[1])
    lbl, tab, pane, stage, tid = argv[2:7]
    cwds = [c for c in argv[7:] if c]
    verdict, note = decide(ctx, lbl, tid, pane, cwds, stage=stage)
    if verdict != "close":
        return 1
    if on := tab_working(tab):
        ctx.log("pump", f"{lbl} {tid} 可關 tab，但剛被喚醒或狀態不明（{on}）→ 不關，下一輪再判斷")
        return 1
    if L.run(["herdr", "tab", "close", tab], timeout=30)[0] != 0:
        return 1
    defer_file(ctx, lbl).unlink(missing_ok=True)
    if stage == "decide":
        msg = f"{lbl} {tid} decide 逾時 lead 未處理 → tab close 釋放名額（分支 0 commit、無改動，worktree 保留）"
    elif stage == "held":
        msg = f"{lbl} {tid} lead 裁決停放（派工單 **停放（lead 裁決）：**）→ tab close 釋放名額（worktree 與未提交改動保留）"
    else:
        msg = f"{lbl} {tid} 已開 task PR（wait）或 PR 已合入（done）：{stage} → tab close（不等 review／合併結果）"
    ctx.log("pump", msg + (f"；{note}" if note else ""))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
