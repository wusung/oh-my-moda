#!/usr/bin/env -S python3 -I
"""等前置 PR 的 swe 停放（PROC-park-waiting-swe，2026-12-24）：實作已全部提交、只等前置 PR 合入才能開自己的 task PR 的 swe，
關 tab 讓出名額（worktree 與分支保留），推進器不催開 PR；前置 PR 合入或被關閉後通知 lead。
起因：D-194（swe-20262332）依賴 #736，herdr-prompt-guard 以「尚未完工（階段 handoff）」擋 tab close，佔 4 個 swe 名額之一。

標記：派工單（handoff/<TaskID>-<label>.md，最新那張）一行 `**等前置 PR：** #<N>`（lead 寫；半形冒號也算；同單多行取最後一行）。
  ``` 或 ~~~ 區塊內、`>` 引用行內的不算。
判定（evaluate；swe_facts 階段 handoff 時才呼叫）：
  NO     沒有標記、前置 PR 不是 OPEN（已合入／已關閉／查不到）→ 照現行規則（hook 擋 tab close、推進器照常催開 PR）。
  HOLD   有標記且前置 PR OPEN，但 worktree 有未提交改動（含未追蹤檔）、找不到 worktree、tab 內 agent 在跑（working／blocked）、
         或有執行中的程序用到 worktree → 推進器不催開 PR、不關 tab；hook 仍擋 tab close。
  CLOSE  有標記、前置 PR OPEN、worktree 乾淨、沒有執行中的程序 → hook 放行 tab close；推進器規則 2 關 tab（worktree／分支保留，不清理）。
  執行中的程序（/proc 掃描）：執行檔在 worktree 內者一律算；cwd 在 worktree 內者，除非是該 tab 自己 pane 的殼層／agent
  （環境 HERDR_PANE_ID 屬該 tab，且 comm 為 AGENT_COMMS）才不算。本程序與其祖先不算（hook 由關 tab 的一方執行）。
前置 PR 狀態：gh pr view <N> --json state（cwd＝repo）；環境 OMMD_PARK_GH 可指定 gh 執行檔（測試用假 gh）。
  pump／scan 以 .pump/park-pr-<N> 快取 PARK_PR_TTL 秒（預設 300）；hook（check）每次即時查。

用法：
  park_wait.py --root R check <label> <tab_id> <worktree>   stdin：herdr pane list JSON → `PARK CLOSE|HOLD|NO <理由>`；exit 0｜3｜1（hook 用）
  park_wait.py --root R pump <label> <tab_id> <worktree>    同上（用快取）；CLOSE → herdr tab close <tab_id>，印 CLOSED（失敗印 HOLD）；
                                                            HOLD 印 HOLD；兩者 exit 0（推進器略過催促）；NO exit 1（照常推）
  park_wait.py --root R scan                                每行 `<冷卻鍵>\\t<訊息>`：有標記的最新派工單，其前置 PR 已 MERGED → 通知 lead 派工接續；
                                                            CLOSED（未合入）→ 通知 lead 裁決，不自動開工。略過（停止通知）：同 Task ID 有更新的派工單；
                                                            backlog 該列存在且不是 In Progress（同 work_audit）；已開 task PR（PR 紀錄〔含 handoff/archive/〕
                                                            內容的 **Worktree:**／**分支：** 指向本任務，不比 mtime：開 PR 後再寫 Reply 不重新通知）；
                                                            CLOSED 另外：標記之後已有結案行（close_marker CLOSE_RE）或其他交接單絕對路徑（lead 已裁決）
"""
import glob
import json
import os
import re
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import backlog as B  # noqa: E402
import pr_lib as L  # noqa: E402
import swe_facts as SF  # noqa: E402
from close_marker import CLOSE_RE  # noqa: E402

MARK_RE = re.compile(r"^\s*\*\*等前置\s*PR\s*[：:]\s*\*\*\s*#?(\d+)\b")
FENCE_RE = re.compile(r"^\s*(```|~~~)")
LABEL_RE = re.compile(r"-((?:rel-)?swe-[0-9]+)\.md$")
TID_RE = re.compile(rf"Task ID:\**\s*({L.TASK_RE}(?:-[A-Za-z0-9._]+)*)")
STATES = ("OPEN", "MERGED", "CLOSED")
AGENT_COMMS = frozenset({"bash", "sh", "dash", "zsh", "fish", "claude", "moda", "node", "codex"})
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


def decided_after_marker(text, hdir, self_path):
    """前置 PR 被關閉後 lead 已裁決：標記那一行之後有結案標記行（close_marker.CLOSE_RE：**Done：**／**作廢：**／**結案：**…，同 work_audit.reply_closed），
    或引用其他交接單的絕對路徑（已派出／轉交）。只看標記之後：swe 先前寫的 Reply（例 **完成：**）不算裁決。"""
    _, at = marker_at(text)
    for ln in (text or "").splitlines()[at + 1:] if at >= 0 else []:
        if CLOSE_RE.match(ln) or (hdir in ln and hdir in ln.replace(self_path, "")):
            return True
    return False


def pr_opened(ctx, tid, lbl, text, wts):
    """該任務已開 task PR：PR 紀錄（handoff/<TaskID>-merge-platform.md 或 handoff/archive/<TaskID>-merge-platform*.md）的
    **Worktree:**／**分支：** 指向派工單的 worktree 或分支（swe_facts.record_points_to；同 swe_facts 以紀錄內容判斷，不比 mtime：
    swe 或 lead 開 PR 後再寫派工單 Reply／接續段不得重新通知）→ 紀錄路徑；否則 ""。"""
    wt = SF.ticket_worktree(ctx.root, text, wts) or f"{ctx.root}-wt/{tid}-{lbl}"
    br = dict(wts).get(wt) or f"{tid}-{lbl}"
    recs = [ctx.handoff / f"{tid}-merge-platform.md", *sorted((ctx.handoff / "archive").glob(f"{glob.escape(tid)}-merge-platform*.md"))]
    return next((str(r) for r in recs if r.is_file() and SF.record_points_to(r, wt, br)), "")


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
        cwd, exe = _link(d / "cwd"), _link(d / "exe")
        if not (_under(cwd, roots) or _under(exe, roots)):
            continue
        try:
            comm = (d / "comm").read_text(encoding="utf-8", errors="replace").strip()
        except OSError:
            comm = "?"
        if _under(exe, roots):
            out.append(f"{d.name}（{comm}，執行檔在 worktree）")
        elif not (_pane_of(d) in tab_panes and comm in AGENT_COMMS):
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
    if st != "OPEN":
        return "NO", f"前置 PR #{n} 狀態 {st or '查不到'}（不是 OPEN：照現行規則，已合入請 lead 派工接續、已關閉請 lead 裁決）"
    if not wt or not os.path.isdir(wt):
        return "HOLD", f"等前置 PR #{n}（OPEN），但找不到 worktree（{wt or '無'}）"
    d = dirty(wt)
    if d != 0:
        return "HOLD", f"等前置 PR #{n}（OPEN），但 {wt} 有 {'?' if d is None else d} 個未提交改動（含未追蹤檔）：先 commit 再關 tab"
    ps = tab_panes(panes_json, tab)
    if ps is None:
        return "HOLD", f"等前置 PR #{n}（OPEN），但無法解析 herdr pane list"
    run = sorted(p for p, s in ps.items() if s in BUSY_ST)
    if run:
        return "HOLD", f"等前置 PR #{n}（OPEN），但 tab 內 agent 仍在執行（{'、'.join(run)}）"
    bp = busy_procs(wt, set(ps), proc_root, ancestors())
    if bp:
        return "HOLD", f"等前置 PR #{n}（OPEN），但有執行中的程序用到 {wt}：{'、'.join(bp[:5])}"
    return "CLOSE", f"等前置 PR #{n}（OPEN）：{wt} 已全部提交、沒有執行中的程序；可關 tab 讓出名額（worktree 與分支保留，#{n} 合入後推進器通知 lead 派工接續）"


def ticket_tid(text, name, lbl):
    m = TID_RE.search(text or "")
    return L.SWE_SUFFIX_RE.sub("", m.group(1)) if m else name[: -len(f"-{lbl}.md")]


def scan(ctx, ttl):
    """→ [(冷卻鍵, 訊息)]：前置 PR 已 MERGED／CLOSED、仍待 lead 處理的停放任務。停止條件見檔頭。"""
    out, wts, hdir = [], L.worktree_list(ctx), str(ctx.handoff) + "/"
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
        pt = SF.mtime(p) or 0
        if any(LABEL_RE.search(q.name) and (SF.mtime(q) or 0) > pt for q in ctx.handoff.glob(f"{glob.escape(tid)}-*.md") if q != p):
            continue   # 同 Task ID 已有更新的派工單（lead 已派接續）
        st = B.status(bl, tid)
        if st is not None and st != "In Progress":
            continue   # backlog 該列已不是 In Progress（作廢／退回 Pending／已完成；同 work_audit）
        if pr_opened(ctx, tid, lbl, text, wts):
            continue   # 已開 task PR（紀錄內容指向本任務的 worktree／分支）
        st = pr_state(ctx, n, ttl)
        if st == "MERGED":
            out.append((f"park-{tid}-pr{n}-merged", f"推進器（事實核對）：{tid}（{lbl}，派工單 {p}）等的前置 PR #{n} 已合入；"
                        f"該任務的 worktree 與分支保留、tab 已關或閒置。請派 swe 接續（依派工單「接續」段：git merge main → 重跑測試 → task_pr.py 開 PR）；"
                        "新派工單不要再寫「**等前置 PR：**」。開出 task PR、派新單或 backlog 改離 In Progress 後即停止通知。"))
        elif st == "CLOSED" and not decided_after_marker(text, hdir, str(p)):
            out.append((f"park-{tid}-pr{n}-closed", f"推進器（事實核對）：{tid}（{lbl}，派工單 {p}）等的前置 PR #{n} 已關閉、沒有合入；"
                        "不自動開工。請 lead 裁決（改做法接續、改等別的 PR〔改標記〕或作廢），裁決寫在該派工單標記之後：結案行（**作廢：**／**Done：**…）"
                        "或新派工單絕對路徑，或 backlog 該列改離 In Progress；之後即停止通知。"))
    return out


def main(argv):
    if len(argv) < 3 or argv[0] != "--root":
        print("用法：park_wait.py --root R check|pump <label> <tab_id> <worktree>｜--root R scan", file=sys.stderr)
        return 2
    ctx, cmd = L.Ctx(argv[1]), argv[2]
    ttl = int(os.environ.get("PARK_PR_TTL") or 300)
    if cmd == "scan":
        for k, msg in scan(ctx, ttl):
            print(f"{k}\t{msg}")
        return 0
    if cmd not in ("check", "pump") or len(argv) < 6:
        print("用法：park_wait.py --root R check|pump <label> <tab_id> <worktree>", file=sys.stderr)
        return 2
    lbl, tab, wt = argv[3:6]
    v, why = evaluate(ctx, lbl, tab, wt, sys.stdin.read(), ttl if cmd == "pump" else 0)
    if cmd == "check":
        print(f"PARK {v} {why}")
        return CODE[v]
    if v == "NO":
        return 1
    if v == "CLOSE" and L.run(["herdr", "tab", "close", tab], timeout=60)[0] == 0:
        ctx.log("pump", f"{lbl} 停放 → tab close：{why}")
        print("CLOSED")
    else:
        print("HOLD")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
