#!/usr/bin/env -S python3 -I
"""等前置 PR 的 swe 停放（PROC-park-waiting-swe，2026-12-24）：實作已全部提交、只等前置 PR 合入才能開自己的 task PR 的 swe，
關 tab 讓出名額（worktree 與分支保留），推進器不催開 PR；前置 PR 合入或被關閉後通知 lead。
起因：D-194（swe-20262332）依賴 #736，herdr-prompt-guard 以「尚未完工（階段 handoff）」擋 tab close，佔 4 個 swe 名額之一。

標記：派工單（handoff/<TaskID>-<label>.md，最新那張）一行 `**等前置 PR：** #<N>`（lead 寫；半形冒號也算；同單多行取最後一行）。
  ``` 或 ~~~ 區塊內、`>` 引用行內的不算。
判定（evaluate；swe_facts 階段 handoff 時才呼叫）：
  NO     沒有標記、前置 PR 不是 OPEN／CLOSED（已合入／查不到）→ 照現行規則（hook 擋 tab close、推進器照常催開 PR）。
  HOLD   有標記且前置 PR OPEN 或 CLOSED（未合入），但 worktree 有未提交改動（含未追蹤檔）、找不到 worktree、tab 內 agent 在跑（working／blocked）、
         或有執行中的程序用到 worktree → 推進器不催開 PR、不關 tab；hook 仍擋 tab close。
  CLOSE  有標記、前置 PR OPEN 或 CLOSED、worktree 乾淨、沒有執行中的程序 → hook 放行 tab close；推進器規則 2 關 tab（worktree／分支保留，不清理）。
         CLOSED 時不催開 PR（不對 main 開不含前置變更的 PR）；裁決由 scan 通知 lead（tab 關後才發）。verify-fail 修正另由規則 10 派，不受停放擋（見 parked）。
  執行中的程序（/proc 掃描）：執行檔在 worktree 內者一律算；cwd 在 worktree 內者，只豁免該 tab 自己 pane（環境 HERDR_PANE_ID）的
  agent（claude／moda／codex）與 pane 的根殼層（父程序不屬同一 pane）；node、agent 開的背景 shell 都算。本程序與其祖先不算（hook 由關 tab 的一方執行）。
  推進器（pump）關 tab 前另套用 swe_close.py 的改派（reassigned）與背景工作（busy：畫面「N shells still running」、pane 的 shell snapshot 行程，
  不論 cwd 在哪）核對，成立 → HOLD（2026-12-24 PUMP-close-reused-swe；PR #757 review）。
前置 PR 狀態：gh pr view <N> --json state（cwd＝repo）；環境 OMMD_PARK_GH 可指定 gh 執行檔（測試用假 gh）。
  pump／scan 以 .pump/park-pr-<N> 快取 PARK_PR_TTL 秒（預設 300）；hook（check）每次即時查。

用法：
  park_wait.py --root R check <label> <tab_id> <worktree>   stdin：herdr pane list JSON → `PARK CLOSE|HOLD|NO <理由>`；exit 0｜3｜1（hook 用）
  park_wait.py --root R pump <label> <tab_id> <worktree>    同上（用快取）；CLOSE → herdr tab close <tab_id>，印 CLOSED（失敗印 HOLD）；
                                                            HOLD 印 HOLD；兩者 exit 0（推進器略過催促）；NO exit 1（照常推）
  park_wait.py --root R scan                                stdin：herdr tab list JSON。每行 `<冷卻鍵>\\t<訊息>`：有標記的派工單，
                                                            前置 PR 已 MERGED → 通知 lead 派工接續；CLOSED（未合入）→ 通知 lead 裁決，不自動開工。
                                                            MERGED 要原 swe label 的 tab 已關（tab 還開著交規則 2 催原 swe）；CLOSED 不以 tab 關閉為前提（tab 仍開著時訊息註明）；tab list 無法解析 → 兩者本輪都不發；
                                                            CLOSED 的 tab 條件已由 PR-778 review 第三輪覆寫）。
                                                            略過（停止通知）：同 Task ID 有編號更大的 swe 派工單（不比 mtime）；backlog 該列為 Pending／
                                                            Pending-Impact／Deployed／Done（Redo 照常通知）；本輪已開 task PR（pr_opened：PR 紀錄的 **Worktree:**／
                                                            **分支：** 指向本任務且 **Head：** 已含分支目前的 commit；archive/ 的紀錄只有帶 **已合入：** 才算；
                                                            不比 mtime；舊輪 PR 紀錄不擋，TLA+ 缺陷 2）；CLOSED 另外：標記之後出現「停放當時沒有」的結案行
                                                            （close_marker CLOSE_RE）或另一張 swe 派工單絕對路徑（快照 .pump/park-snap-<ID>-pr<N>，
                                                            前置 PR OPEN 時每輪更新）
  park_wait.py --root R parked <TaskID>                     停放中（該任務最新〔swe 編號最大〕的 swe 派工單有標記、前置 PR OPEN 或狀態查不到，用快取）：印 `N` 或 `N 狀態查不到`，exit 0；否則 exit 1
                                                            → 印前置 PR 編號、exit 0；否則 exit 1（swe-fix-start.sh 用：停放中不重派，TLA+ 缺陷 1）
"""
import glob
import hashlib
import json
import os
import re
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import backlog as B  # noqa: E402
import pr_lib as L  # noqa: E402
import proc_guard as PG  # noqa: E402
import swe_facts as SF  # noqa: E402
from close_marker import CLOSE_RE  # noqa: E402

MARK_RE = re.compile(r"^\s*\*\*等前置\s*PR\s*[：:]\s*\*\*\s*#?(\d+)\b")
FENCE_RE = re.compile(r"^\s*(```|~~~)")
LABEL_RE = re.compile(r"-((?:rel-)?swe-[0-9]+)\.md$")
TASK_LBL_RE = re.compile(r"(?:rel-)?swe-[0-9]+")
TID_RE = re.compile(rf"Task ID:\**\s*({L.TASK_RE}(?:-[A-Za-z0-9._]+)*)")
STATES = ("OPEN", "MERGED", "CLOSED")
AGENT_COMMS = frozenset({"claude", "moda", "codex"})   # agent 本身；node 不算（背景 node 程序同樣會被中斷，PR #757 review）
SHELL_COMMS = frozenset({"bash", "sh", "dash", "zsh", "fish"})   # 只豁免 pane 的根殼層（父程序不屬同一 pane）；agent 開的背景 shell 不豁免
BUSY_ST = frozenset({"working", "blocked"})
CODE = {"CLOSE": 0, "HOLD": 3, "NO": 1}


def marker_at(text):
    """(前置 PR 編號, 該標記的行號)；沒有 → (None, -1)。``` ／~~~ 區塊內與 `>` 引用行不算；多行取最後一行。"""
    n, at, fence = None, -1, None
    for i, line in enumerate((text or "").splitlines()):
        m = FENCE_RE.match(line)
        if m:
            fence = m.group(1) if fence is None else (None if fence == m.group(1) else fence)
            continue
        if fence or line.lstrip().startswith(">"):
            continue
        m = MARK_RE.match(line)
        if m:
            n, at = int(m.group(1)), i
    return n, at


def marker(text):
    """派工單的前置 PR 編號（int）；沒有 → None。"""
    return marker_at(text)[0]


SWE_PATH_RE = re.compile(r"/handoff/([A-Za-z0-9][A-Za-z0-9._-]*-(?:rel-)?swe-[0-9]+\.md)")


def decision_lines(text, hdir, self_path):
    """標記之後、可當裁決的行（strip 後原文）：結案標記行（close_marker.CLOSE_RE：**作廢：**／**Done：**…），
    或引用另一張 swe 派工單（<任務>-(rel-)swe-<n>.md，存在於 handoff/）絕對路徑的行（改派／接續）。其他交接單（例 PR-710-review.md）不算。"""
    _, at = marker_at(text)
    out = []
    for ln in (text or "").splitlines()[at + 1:] if at >= 0 else []:
        refs = [m.group(1) for m in SWE_PATH_RE.finditer(ln.replace(self_path, ""))]
        if CLOSE_RE.match(ln) or any(os.path.isfile(hdir + r) for r in refs):
            out.append(ln.strip())
    return out


def _hash(ln):
    return hashlib.sha1(ln.encode("utf-8")).hexdigest()[:16]


def decided_after_marker(ctx, tid, n, text, hdir, self_path, state):
    """前置 PR 被關閉後 lead 已裁決 → True。停放當時已有的內容不算：前置 PR 仍 OPEN 的每一輪把 decision_lines 的雜湊記到
    .pump/park-snap-<TaskID>-pr<N>（第一次看到 CLOSED 而沒有快照時，以當下內容建快照）；CLOSED 時只有快照外的新行才算裁決
    （例：標記在單首、swe 之後寫的 **完成：**；接續步驟引用的既有單據）。"""
    snap = ctx.pump_dir / f"park-snap-{re.sub(r'[^A-Za-z0-9._-]', '_', tid)}-pr{n}"
    cur = {_hash(x) for x in decision_lines(text, hdir, self_path)}
    try:
        old = set(snap.read_text(encoding="utf-8").split())
        have = True
    except OSError:
        old, have = set(), False
    if state == "OPEN" or not have:
        try:
            ctx.pump_dir.mkdir(parents=True, exist_ok=True)
            snap.write_text("".join(f"{h}\n" for h in sorted(cur)), encoding="utf-8")
        except OSError:
            pass
        return False
    return bool(cur - old)


def label_no(lbl):
    m = re.search(r"([0-9]+)$", lbl)
    return int(m.group(1)) if m else -1


def open_labels(tabs_json):
    """herdr tab list JSON → 開著的 tab label 集合；無法解析 → None。"""
    try:
        return {t.get("label", "") for t in json.loads(tabs_json)["result"]["tabs"]}
    except (ValueError, KeyError, TypeError, AttributeError):
        return None


def branch_tip(ctx, wt, br):
    """任務分支目前的 commit（worktree HEAD，其次 refs/heads/<br>）；都沒有 → ""。"""
    cmds = [["git", "-C", wt, "rev-parse", "HEAD"]] if os.path.isdir(wt) else []
    cmds.append(["git", "-C", str(ctx.root), "rev-parse", "--verify", "-q", f"refs/heads/{br}"])
    for c in cmds:
        rc, o, _ = L.run(c, timeout=60)
        if rc == 0 and re.fullmatch(r"[0-9a-f]{40}", o.strip()):
            return o.strip()
    return ""


def covers(ctx, head, tip):
    """PR 紀錄的 **Head：** 已含分支目前的 commit（相同，或 tip 是 head 的祖先）→ True。"""
    return head == tip or L.run(["git", "-C", str(ctx.root), "merge-base", "--is-ancestor", tip, head], timeout=60)[0] == 0


def pr_opened(ctx, tid, lbl, text, wts):
    """本輪派工已開 task PR → 紀錄路徑；否則 ""。PR 紀錄（handoff/<TaskID>-merge-platform.md 或 handoff/archive/<TaskID>-merge-platform*.md）
    須 **Worktree:**／**分支：** 指向派工單的 worktree 或分支（swe_facts.record_points_to），且：
      ① 紀錄的 **Head：** 已含分支目前的 commit（相同或為其祖先）——停放時 swe 已提交本輪改動，舊輪（修正輪之前）的 PR 紀錄 Head 不含這些 commit，不算；
      ② handoff/archive/ 的紀錄（task PR 作廢或已合入後歸檔）只有帶「**已合入：**」才算（作廢的不擋通知）；
      ③ worktree 與分支都已不存在（合入後收尾清掉）→ 只看「**已合入：**」。
    不比 mtime：swe 或 lead 開 PR 後再寫派工單 Reply／接續段不得重新通知（PR #757 review）；舊紀錄不得擋住本輪通知（TLA+ 缺陷 2）。"""
    wt = SF.ticket_worktree(ctx.root, text, wts) or f"{ctx.root}-wt/{tid}-{lbl}"
    br = dict(wts).get(wt) or f"{tid}-{lbl}"
    tip = branch_tip(ctx, wt, br)
    recs = [ctx.handoff / f"{tid}-merge-platform.md", *sorted((ctx.handoff / "archive").glob(f"{glob.escape(tid)}-merge-platform*.md"))]
    for r in recs:
        if not (r.is_file() and SF.record_points_to(r, wt, br)):
            continue
        rt = SF.read(r)
        merged = bool(SF.MERGED_RE.search(rt))
        if r.parent.name == "archive" and not merged:
            continue
        h = SF.HEAD_RE.search(rt)
        if (bool(h) and covers(ctx, h.group(1), tip)) if tip else merged:
            return str(r)
    return ""


def latest_task_ticket(hdir, tid):
    """任務最新的 swe 派工單 handoff/<TaskID>-(rel-)swe-<n>.md（swe 編號最大；不比 mtime）；沒有 → None。"""
    best = None
    for p in hdir.glob(f"{glob.escape(tid)}-*swe-*.md"):
        lbl = p.name[len(tid) + 1:-3]
        if TASK_LBL_RE.fullmatch(lbl) and (best is None or label_no(lbl) > best[0]):
            best = (label_no(lbl), p)
    return best[1] if best else None


def parked(ctx, tid, ttl=0):
    """停放中 → (前置 PR 編號, 狀態)；否則 None。swe-fix-start.sh 據此不重派（TLA+ 缺陷 1）。
    最新 swe 派工單有標記且前置 PR 為 OPEN，或狀態查不到（gh 暫時失敗；不寫快取，下一輪重查）都算停放——
    只有明確 MERGED／CLOSED 才照常重派（PR #776 review：查不到就重派會寫出無標記的新派工單，停放永久失效）。"""
    h = latest_task_ticket(ctx.handoff, tid)
    text = SF.read(h) if h else ""
    n = marker(text) if "等前置" in text else None
    if n is None:
        return None
    st = pr_state(ctx, n, ttl)
    return (n, st) if st in ("OPEN", "") else None


def pr_state(ctx, n, ttl=0, write=True):
    """前置 PR 狀態 OPEN／MERGED／CLOSED；查不到 → ""。ttl > 0 時先讀 .pump/park-pr-<N> 快取。"""
    cache = ctx.pump_dir / f"park-pr-{n}"
    if ttl > 0:
        try:
            if time.time() - cache.stat().st_mtime < ttl:
                s = cache.read_text(encoding="utf-8").strip()
                if s in STATES:
                    return s
        except OSError:
            pass
    gh = os.environ.get("OMMD_PARK_GH") or "gh"
    rc, o, _ = L.run([gh, "pr", "view", str(n), "--json", "state", "-q", ".state"], timeout=60, cwd=str(ctx.root))
    s = o.strip().upper() if rc == 0 else ""
    if s not in STATES:
        return ""
    if ttl > 0 and write:
        try:
            ctx.pump_dir.mkdir(parents=True, exist_ok=True)
            cache.write_text(s + "\n", encoding="utf-8")
        except OSError:
            pass
    return s


def dirty(wt):
    """worktree 未提交改動數（含未追蹤檔，不含 ignore）；git 失敗 → None。"""
    rc, o, _ = L.run(["git", "-C", wt, "status", "--porcelain"], timeout=60)
    return None if rc else len([x for x in o.splitlines() if x])


def ancestors(pid=None):
    """本程序與其祖先的 pid（讀真 /proc）。"""
    out, p = set(), pid or os.getpid()
    while p > 1 and p not in out:
        out.add(p)
        try:
            p = int(Path(f"/proc/{p}/stat").read_text().rsplit(")", 1)[1].split()[1])
        except (OSError, ValueError, IndexError):
            break
    return out


def _link(p):
    try:
        s = os.readlink(p)
    except OSError:
        return ""
    return s[: -len(" (deleted)")] if s.endswith(" (deleted)") else s


def _under(p, roots):
    return bool(p) and any(p == r or p.startswith(r + "/") for r in roots)


def _pane_of(d):
    try:
        raw = (d / "environ").read_bytes()
    except OSError:
        return ""
    for kv in raw.split(b"\0"):
        if kv.startswith(b"HERDR_PANE_ID="):
            return kv[len(b"HERDR_PANE_ID="):].decode("utf-8", "replace")
    return ""


def _ppid(d):
    try:
        return (d / "stat").read_text().rsplit(")", 1)[1].split()[1]
    except (OSError, IndexError):
        return ""


def own_agent(d, comm, tab_panes, proc_root):
    """該 tab 自己 pane 的 agent（claude／moda／codex），或 pane 的根殼層（父程序的 HERDR_PANE_ID 不同）→ True。"""
    pane = _pane_of(d)
    if pane not in tab_panes:
        return False
    if comm in AGENT_COMMS:
        return True
    pp = _ppid(d)
    return comm in SHELL_COMMS and (not pp or _pane_of(Path(proc_root) / pp) != pane)


def busy_procs(wt, tab_panes, proc_root="/proc", skip=()):
    """用到 worktree 的執行中程序（排除該 tab 自己 pane 的殼層／agent 與 skip）→ ["<pid>（<comm>…）", …]。"""
    roots = {wt.rstrip("/"), os.path.realpath(wt)}
    out = []
    try:
        ds = list(Path(proc_root).iterdir())
    except OSError:
        return ["無法讀取 " + str(proc_root)]
    for d in ds:
        if not d.name.isdigit() or int(d.name) in skip:
            continue
        u = PG.probe(d)   # 讀不到 cwd／exe 的同使用者行程（D-187）
        if u is not None:
            # 證據為空＝位置不明（ommd 登記失敗、另一個 HOME）：涵蓋全部路徑，但「不確定」不應永遠佔用所有 swe 名額；
            # 只有確實證據指向此 worktree 才算忙碌，否則不計入（D-187 原意在 wt-cleanup 不刪，不宜擴展為不關 tab）。
            if PG.covering([u], wt) and u.evidence:
                out.append(f"{d.name}（{u.comm}，讀不到 cwd／exe，D-187）")
                continue
        cwd, exe = _link(d / "cwd"), _link(d / "exe")
        if not (_under(cwd, roots) or _under(exe, roots)):
            continue
        try:
            comm = (d / "comm").read_text(encoding="utf-8", errors="replace").strip()
        except OSError:
            comm = "?"
        if _under(exe, roots):
            out.append(f"{d.name}（{comm}，執行檔在 worktree）")
        elif not own_agent(d, comm, tab_panes, proc_root):
            out.append(f"{d.name}（{comm}）")
    return out


def tab_panes(panes_json, tab):
    """herdr pane list JSON → {pane_id: agent_status}（該 tab）；無法解析 → None。"""
    try:
        ps = json.loads(panes_json)["result"]["panes"]
        return {p.get("pane_id", ""): (p.get("agent_status") or "") for p in ps if p.get("tab_id") == tab}
    except (ValueError, KeyError, TypeError, AttributeError):
        return None


def evaluate(ctx, lbl, tab, wt, panes_json, ttl=0, proc_root="/proc"):
    """→ (CLOSE|HOLD|NO, 理由)。見檔頭。"""
    h = SF.latest_ticket(ctx.handoff, lbl)
    n = marker(SF.read(h)) if h else None
    if n is None:
        return "NO", f"派工單（{h or '找不到'}）沒有「**等前置 PR：** #N」標記（``` 區塊與 > 引用內不算；由 lead 填）"
    st = pr_state(ctx, n, ttl)
    if st not in ("OPEN", "CLOSED"):
        return "NO", f"前置 PR #{n} 狀態 {st or '查不到'}（不是 OPEN／CLOSED：照現行規則，已合入請 lead 派工接續）"
    # 前置 PR CLOSED（未合入）：同 OPEN 的停放流程——不催開 PR（不會對 main 開不含前置變更的 PR）；
    # 乾淨且閒置才關 tab，tab 關後 scan 通知 lead 裁決（review PR #778：tab 開著時 lead 收不到通知）。
    tag = f"等前置 PR #{n}（{st}）"
    if not wt or not os.path.isdir(wt):
        return "HOLD", f"{tag}，但找不到 worktree（{wt or '無'}）"
    d = dirty(wt)
    if d != 0:
        return "HOLD", f"{tag}，但 {wt} 有 {'?' if d is None else d} 個未提交改動（含未追蹤檔）：先 commit 再關 tab"
    ps = tab_panes(panes_json, tab)
    if ps is None:
        return "HOLD", f"{tag}，但無法解析 herdr pane list"
    run = sorted(p for p, s in ps.items() if s in BUSY_ST)
    if run:
        return "HOLD", f"{tag}，但 tab 內 agent 仍在執行（{'、'.join(run)}）"
    bp = busy_procs(wt, set(ps), proc_root, ancestors())
    if bp:
        return "HOLD", f"{tag}，但有執行中的程序用到 {wt}：{'、'.join(bp[:5])}"
    if st == "CLOSED":
        return "CLOSE", f"{tag}：{wt} 已全部提交、沒有執行中的程序；未合入、不催開 PR，可關 tab 讓出名額（worktree 與分支保留，推進器通知 lead 裁決）"
    return "CLOSE", f"{tag}：{wt} 已全部提交、沒有執行中的程序；可關 tab 讓出名額（worktree 與分支保留，#{n} 合入後推進器通知 lead 派工接續）"


def close_guard(ctx, lbl, tab, panes_json):
    """推進器關停放 tab 前，套用 swe_close.py 的改派（reassigned）與背景工作（busy）核對（2026-12-24 PUMP-close-reused-swe；PR #757 review）：
    任一成立 → 說明字串（呼叫端改 HOLD，不設延後上限：停放任務不急著釋放名額）；都沒有 → ""。"""
    import swe_close as SC   # 只有 pump 需要（hook 的 check 不走這裡）
    try:
        ps = [p for p in json.loads(panes_json)["result"]["panes"] if p.get("tab_id") == tab]
    except (ValueError, KeyError, TypeError):
        return "無法解析 herdr pane list"
    h = SF.latest_ticket(ctx.handoff, lbl)
    tid = ticket_tid(SF.read(h), h.name, lbl) if h else ""
    cwds = [c for p in ps for c in (p.get("cwd"), p.get("foreground_cwd")) if c]
    for p in ps:
        why = SC.reassigned(ctx, lbl, tid, p.get("pane_id", ""), cwds) or SC.busy(p.get("pane_id", ""))
        if why:
            return why
    return ""


def ticket_tid(text, name, lbl):
    m = TID_RE.search(text or "")
    return L.SWE_SUFFIX_RE.sub("", m.group(1)) if m else name[: -len(f"-{lbl}.md")]


# backlog 狀態為以下任一 → 停止通知；In Progress、Redo（開發中，backlog 維持 Redo）與其他狀態照常通知（PR #757 review）
STOP_STATES = frozenset({"Pending", "Pending-Impact", "Deployed", "Done"})

def scan(ctx, ttl, tabs_json=""):
    """→ [(冷卻鍵, 訊息)]：前置 PR 已 MERGED／CLOSED、仍待 lead 處理的停放任務。停止條件見檔頭。tabs_json：herdr tab list（推進器規則 2 已取得）。"""
    out, wts, hdir, labels = [], L.worktree_list(ctx), str(ctx.handoff) + "/", open_labels(tabs_json)
    try:
        bl = (ctx.root / B.PATH).read_text(encoding="utf-8", errors="replace")
    except OSError:
        bl = ""
    for p in sorted(ctx.handoff.glob("*-*swe-*.md")):
        m = LABEL_RE.search(p.name)
        text = SF.read(p) if m else ""
        n = marker(text) if "等前置" in text else None
        if n is None:
            continue
        lbl = m.group(1)
        tid = ticket_tid(text, p.name, lbl)
        if any((q := LABEL_RE.search(o.name)) and label_no(q.group(1)) > label_no(lbl) for o in ctx.handoff.glob(f"{glob.escape(tid)}-*.md")):
            continue   # 同 Task ID 已有較新的 swe 派工單（swe 編號只增不減；不比 mtime：lead 派出新單後再改舊單不算）
        st = B.status(bl, tid)
        if st in STOP_STATES:
            continue   # backlog 該列已退回 Pending 或已完成；Redo 仍在開發（swe-redo-start.sh 不改 backlog），照常通知（PR #757 review）
        if pr_opened(ctx, tid, lbl, text, wts):
            continue   # 已開 task PR（紀錄內容指向本任務的 worktree／分支）
        st = pr_state(ctx, n, ttl)
        decided = decided_after_marker(ctx, tid, n, text, hdir, str(p), st)
        if st == "MERGED" and labels is not None and lbl not in labels:
            out.append((f"park-{tid}-pr{n}-merged", f"推進器（事實核對）：{tid}（{lbl}，派工單 {p}）等的前置 PR #{n} 已合入；"
                        f"{lbl} 的 tab 已關，worktree 與分支保留。請派 swe 接續（依派工單「接續」段：git merge main → 重跑測試 → task_pr.py 開 PR）；"
                        "新派工單不要再寫「**等前置 PR：**」。開出 task PR、派新單或 backlog 改為 Pending／Pending-Impact／Deployed／Done 後即停止通知。"))
        elif st == "CLOSED" and not decided and labels is not None:
            # review PR #778（第三輪）：tab 還開著（worktree 有未提交改動而 HOLD）時也要通知，否則停放永遠無人裁決
            tab_note = ""
            if lbl in labels:
                tab_note = f"原 swe（{lbl}）tab 仍開著（未收尾：未提交改動或執行中），請先由 lead 指示該 swe 收尾或關 tab；"
            out.append((f"park-{tid}-pr{n}-closed", f"推進器（事實核對）：{tid}（{lbl}，派工單 {p}）等的前置 PR #{n} 已關閉、沒有合入；{tab_note}"
                        "不由停放流程自動開工（verify-fail 修正仍由規則 10 派，PR-778 review 裁決）。請 lead 裁決（改做法接續、改等別的 PR〔改標記〕或作廢），裁決寫在該派工單標記之後：新的結案行（**作廢：**／**Done：**…）"
                        "或新 swe 派工單的絕對路徑，或 backlog 該列改為 Pending／Pending-Impact／Deployed／Done；之後即停止通知。"))
    return out


def main(argv):
    if len(argv) < 3 or argv[0] != "--root":
        print("用法：park_wait.py --root R check|pump <label> <tab_id> <worktree>｜--root R scan｜--root R parked <TaskID>", file=sys.stderr)
        return 2
    ctx, cmd = L.Ctx(argv[1]), argv[2]
    ttl = int(os.environ.get("PARK_PR_TTL") or 300)
    if cmd == "parked" and len(argv) >= 4:
        r = parked(ctx, argv[3], ttl)
        if r is None:
            return 1
        print(r[0] if r[1] == "OPEN" else f"{r[0]} 狀態查不到")
        return 0
    if cmd == "scan":
        for k, msg in scan(ctx, ttl, sys.stdin.read() if not sys.stdin.isatty() else ""):
            print(f"{k}\t{msg}")
        return 0
    if cmd not in ("check", "pump") or len(argv) < 6:
        print("用法：park_wait.py --root R check|pump <label> <tab_id> <worktree>", file=sys.stderr)
        return 2
    lbl, tab, wt = argv[3:6]
    panes_json = sys.stdin.read()
    v, why = evaluate(ctx, lbl, tab, wt, panes_json, ttl if cmd == "pump" else 0)
    if cmd == "check":
        print(f"PARK {v} {why}")
        return CODE[v]
    if v == "NO":
        return 1
    if v == "CLOSE":
        import swe_close as SC   # 只有 pump 需要
        why = close_guard(ctx, lbl, tab, panes_json)
        if why:
            ctx.log("pump", f"{lbl} 停放可關 tab，但{why} → HOLD")
            v = "HOLD"
        elif on := SC.tab_working(tab):   # evaluate 用的是推進器本輪開頭的快照（TLA+ NoCloseWorking，2026-12-26）
            ctx.log("pump", f"{lbl} 停放可關 tab，但剛被喚醒或狀態不明（{on}）→ HOLD")
            v = "HOLD"
    if v == "CLOSE" and L.run(["herdr", "tab", "close", tab], timeout=60)[0] == 0:
        ctx.log("pump", f"{lbl} 停放 → tab close：{why}")
        print("CLOSED")
    else:
        print("HOLD")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
