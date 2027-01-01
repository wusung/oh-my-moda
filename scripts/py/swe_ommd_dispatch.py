#!/usr/bin/env -S python3 -I
"""派正式任務給 swe-ommd（使用者 2026-12-27：ommd 上線，成果直接進 codebase——經 task PR、review、CI）。

用法：swe_ommd_dispatch.py [--root R] [--dry-run] <TaskID>｜next｜auto
  next：先收試跑成果——有未合入 commit 的 <TaskID>-swe-ommd 分支（新到舊），該任務可派者取第一個；
    沒有 → backlog 的 defect（D-<n>、Assignee 為 lead、Pending／Redo、High→Medium→Low，同級編號小者先）；都沒有 → NONE。
    Highest 由 lead 派；列內寫暫緩／停放／不派者不取。
  auto（推進器規則 2，ommd 閒置時；使用者 2026-12-27：「完工後，一直用 ommd 去實際工作」）：看 swe_facts.py 的階段——
    已開 PR、已合入、待裁決、退回（由推進器另派 swe 修）→ 等同 next；還沒做完 → 提示繼續，同一任務最多 NUDGE_MAX 次，之後通知 lead 並換下一張；
    連續 GIVEUP_MAX 張沒做完 → 通知 triage 並暫停到 ommd 換版（避免 ommd 或模型端壞掉時把 backlog 全部開過一輪）。
可派條件：backlog 狀態 Pending／Redo；In Progress 只限有試跑成果、且 PR 紀錄沒有「已合入」者（合入後等部署也是 In Progress）；GitHub 沒有 <TaskID>-swe-* 的 OPEN PR；沒有本機正式分支 <TaskID>-swe-<n>；Pending 者沒有已合入的 <TaskID>-swe-* PR（backlog 狀態可能落後）；
  swe-ommd 的 ommd 閒置（swe-ommd-start.sh 再查一次）。任一查詢失敗 → 不派。
步驟：swe_seq.py 取號 → 從 main 建 worktree／分支 <TaskID>-swe-<n> → 有試跑分支就 cherry-pick（衝突則放棄帶入，交接單註明）
  → 寫 handoff/<TaskID>-swe-<n>.md → swe-ommd-start.sh → 送「請執行 <交接單>」→ 核對 .swe-ommd-session 的 task。
最後一行：SWE-OMMD-DISPATCH OK <TaskID>-swe-<n>｜CONTINUE <任務>｜NONE｜SKIP <原因>｜FAIL <原因>（exit 0／0／0／1／2）
"""
import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import swe_cap as SC  # noqa: E402

ROOT = "/home/ubuntu/Workspace/oh-my-moda"
OPEN_STATES = ("Pending", "Redo")
RANK = {"High": 0, "Medium": 1, "Low": 2}
HOLD_RE = re.compile(r"暫緩|停放|不派|不得派")
NEXT_STAGES = ("wait", "done", "decide", "held", "fix", "conflict", "unknown")   # 其餘（start／dev／handoff）＝還沒做完
NUDGE_MAX = 3
GIVEUP_MAX = 2
LEAD_PANE, TRIAGE_PANE = "wD:pT", "wD:pF8"
STATE = "docs/coordination/.pump/swe-ommd-auto.json"
ID_RE = re.compile(r"[A-Z]+-[0-9]+[a-z]?(?:-[A-Za-z0-9]+)*")
PRE_RE = re.compile(r"\*\*前置：\*\*(.*)")

TICKET = """# {tid} → swe-ommd（正式任務）

**Task ID:** {tid}
**From:** swe_ommd_dispatch.py（使用者 2026-12-27：ommd 上線）
**To:** swe-ommd
**Worktree:** {wt}
**分支：** {br}
**Background:** 正式任務，成果經 task PR 合入 main。{trial}
**需求（backlog 原文）：**

> {row}

**Acceptance Criteria:** 上列需求所寫的範圍與驗收逐項達成；每項都有測試或實測輸出為證。

**Steps:**
1. 先讀需求引用的 REQ 與程式碼；行號可能已變，以目前內容為準。
2. 在 {wt}/oh-my-moda 修改並補測試。測試放子模組檔或 crate 的 tests/，不寫在實作檔內。
3. 編譯檢查用 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py check <crate>（可未 commit；本機名額有空用本機，滿了改用 GitHub）。commit 後以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名> 在 GitHub 跑直接相關的測試到 QUICK PASS（約 2 分鐘；用 timeout 600），照實寫結果。本機不跑 cargo；整個 workspace 的測試由 CI 跑。只有 GitHub 連不上時才改用本機 cargo -p <crate>。
4. python3 -I {wt}/scripts/py/module_lint.py 須為 OK；baseline 不得調高。
5. 新增或更新 docs/notes/swe/{tid}.md（做法、測試結果）；使用者看得到的行為有變時更新 docs/usage.md。git add 指定檔案後 commit，訊息以「{tid}:」開頭。
6. 在 {wt} 內執行 python3 -I {root}/scripts/py/task_pr.py open {tid} --title "<一句摘要>" --body-file -，PR 說明從 stdin 餵（heredoc），最後一行須為 TASKPR OPEN。
7. 在本檔 ## Reply 貼：commit hash、測試的真實輸出、PR 編號。做不到的驗收項目照實寫。

**Notes:** PR 內不得含 handoff/；不改 backlog／changelog；不合併 PR；不用 git commit --amend、不 rebase、不 force push。

## Reply
"""


class Stop(Exception):
    def __init__(self, word, why, code):
        super().__init__(f"{word} {why}")
        self.code = code


def run(*cmd, timeout=120):
    try:
        r = subprocess.run([str(c) for c in cmd], capture_output=True, text=True, timeout=timeout, stdin=subprocess.DEVNULL)
    except (OSError, subprocess.TimeoutExpired) as e:
        return 1, "", str(e)
    return r.returncode, r.stdout, r.stderr


def backlog_row(root, tid):
    """(狀態, 整列文字)；沒有該列 → ("", "")。列內可能有跳脫的 |，狀態以獨立欄位比對。"""
    text = (root / "oh-my-moda/docs/requirements/backlog.md").read_text(encoding="utf-8")
    for line in text.splitlines():
        cells = [c.strip() for c in re.split(r"(?<!\\)\|", line)]
        if len(cells) > 5 and cells[1] == tid:
            return cells[4], line.strip()
    return "", ""


def local_branches(root):
    rc, o, e = run("git", "-C", root, "for-each-ref", "--sort=-committerdate", "--format=%(refname:short)", "refs/heads")
    if rc:
        raise Stop("FAIL", f"git 分支查詢失敗：{e.strip()[:120]}", 2)
    return o.split()


def pr_heads(state):
    """GitHub 上指定狀態（open／merged）的 PR head 分支名。"""
    rc, o, e = run("gh", "pr", "list", "--state", state, "--limit", "1000", "--json", "headRefName", "-R", "wusung/oh-my-moda")
    if rc:
        raise Stop("FAIL", f"GitHub 查詢失敗：{e.strip()[:120]}", 2)
    return [p["headRefName"] for p in json.loads(o)]


def prereq_why(root, tid):
    """前置未滿足的原因；可派 → "」。

    唯一依據：handoff/<tid>-lead.md 第一個以 "**前置：" 開頭的行，只解析到第一個「。」。
    值為「無」＝滿足；以「、」分隔的 Task ID／#PR 編號：
    Task ID 需有已合併的 <ID>-<後綴> PR 且無 OPEN 者；#PR 需該 PR 已合併。
    沒有這一行＝無前置；解析不出 ID 也不是「無」＝未滿足；GH 查詢失敗＝未滿足。
    """
    lead = root / "handoff" / f"{tid}-lead.md"
    try:
        text = lead.read_text(encoding="utf-8", errors="replace")
    except OSError:
        return ""
    for line in text.splitlines():
        if not line.startswith("**前置："):
            continue
        m = PRE_RE.match(line)
        raw = (m.group(1) if m else line[len("**前置："):]).replace("**", "").strip().strip("。").strip()
        raw = raw.split("。", 1)[0]
        if raw == "無":
            return ""
        tokens = [t.strip() for t in raw.split("、") if t.strip()]
        if not tokens:
            return f"{tid} 前置行無法解析（非「無」或 Task ID／#PR）：{raw[:60]}"
        for tok in tokens:
            if not _prereq_one_met(root, tok):
                return f"{tid} 前置未滿足：{tok}"
        return ""
    return ""


def _prereq_one_met(root, tok):
    if tok.startswith("#"):
        num = tok[1:]
        if not num.isdigit():
            return False
        rc, o, _ = run("gh", "pr", "view", num, "--json", "state", "-R", "wusung/oh-my-moda")
        if rc:
            return False
        try:
            return json.loads(o).get("state") == "MERGED"
        except ValueError:
            return False
    if not ID_RE.fullmatch(tok):
        return False
    try:
        open_heads = pr_heads("open")
        merged_heads = pr_heads("merged")
    except Stop:
        return False
    want = tok + "-"
    if any(h.startswith(want) for h in open_heads):
        return False
    return any(h.startswith(want) for h in merged_heads)


def blocked(root, tid, branches, heads, merged):
    """不可派的原因；可派 → ""。"""
    pre = prereq_why(root, tid)
    if pre:
        return pre
    pat = re.compile(rf"{re.escape(tid)}-(rel-)?swe-\d+")
    state, _ = backlog_row(root, tid)
    if state == "In Progress":
        rec = root / "handoff" / f"{tid}-merge-platform.md"
        if rec.is_file() and "**已合入：**" in rec.read_text(encoding="utf-8", errors="replace"):
            return f"{tid} 已有合入 main 的 PR（{rec.name}）"
        if not trial_commits(root, tid, branches):
            return f"{tid} 是 In Progress 且沒有試跑成果，可能有人在做"
    elif state not in OPEN_STATES:
        return f"{tid} 的 backlog 狀態是「{state or '查無此列'}」"
    hit = next((b for b in [*heads, *branches] if pat.fullmatch(b)), "")
    if hit:
        return f"{tid} 已有正式分支或 PR：{hit}"
    done = next((b for b in merged if pat.fullmatch(b)), "") if state == "Pending" else ""
    return f"{tid} 已有合入的 PR（{done}），backlog 狀態落後" if done else ""


def trial_commits(root, tid, branches):
    b = f"{tid}-swe-ommd"
    if b not in branches:
        return []
    rc, o, _ = run("git", "-C", root, "rev-list", "--reverse", "--no-merges", f"main..{b}")
    return o.split() if rc == 0 else []


def backlog_picks(root):
    """backlog 內可由 ommd 接的 defect，依優先序。"""
    out = []
    for line in (root / "oh-my-moda/docs/requirements/backlog.md").read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in re.split(r"(?<!\\)\|", line)]
        if (len(cells) > 7 and re.fullmatch(r"D-\d+", cells[1]) and cells[2] == "defect" and cells[4] in OPEN_STATES
                and cells[5] in RANK and cells[6] == "lead" and not HOLD_RE.search(line)):
            out.append((RANK[cells[5]], int(cells[1][2:]), cells[1]))
    return [t for _, _, t in sorted(out)]


def pick_next(root, branches, heads, merged):
    for b in branches:
        tid = b[:-len("-swe-ommd")] if b.endswith("-swe-ommd") else ""
        if tid and ID_RE.fullmatch(tid) and trial_commits(root, tid, branches) and not blocked(root, tid, branches, heads, merged):
            return tid
    for tid in backlog_picks(root):
        if not blocked(root, tid, branches, heads, merged):
            return tid
    raise Stop("NONE", "沒有試跑成果，backlog 也沒有可派的 defect", 0)


def bring_trial(root, wt, tid, commits):
    if not commits:
        return ""
    rc, _, _ = run("git", "-C", wt, "cherry-pick", *commits)
    if rc == 0:
        return f"分支上已有試跑時的 {len(commits)} 個 commit（來自 {tid}-swe-ommd），未經完整測試：先核對是否符合需求，再補齊並測試。"
    run("git", "-C", wt, "cherry-pick", "--abort")
    return f"試跑分支 {tid}-swe-ommd 與 main 衝突，沒有帶入；可用 git show 參考，重新實作。"


def session_value(root, key):
    try:
        text = (root / "docs/coordination/.swe-ommd-session").read_text(encoding="utf-8")
    except OSError:
        return ""
    m = re.search(rf"(?m)^{key}=(\S+)", text)
    return m.group(1) if m else ""


def facts(root):
    """swe_facts.py 對 swe-ommd 目前任務的判定 → (階段, 說明)；讀不到 → 不派（避免打斷還沒做完的任務）。"""
    rc, o, e = run(sys.executable, "-I", root / "scripts/py/swe_facts.py", "--root", root, "swe-ommd")
    part = o.strip().split("\t", 2)
    if rc or len(part) < 3:
        raise Stop("FAIL", f"swe_facts 失敗：{(e or o).strip()[:120]}", 2)
    return part[0], part[2]


def ommd_pane(root):
    rc, o, _ = run("herdr", "tab", "list", "--workspace", "wD")
    tab = next((t["tab_id"] for t in json.loads(o)["result"]["tabs"] if t.get("label") == "swe-ommd"), "") if rc == 0 else ""
    rc, o, _ = run("herdr", "pane", "list", "--workspace", "wD")
    pane = next((p["pane_id"] for p in json.loads(o)["result"]["panes"] if tab and p.get("tab_id") == tab), "") if rc == 0 else ""
    if not pane:
        raise Stop("FAIL", "找不到 swe-ommd 的 pane", 2)
    return pane


def send(pane, text):
    ok = run("herdr", "pane", "send-text", pane, text)[0] == 0
    return ok and run("herdr", "pane", "send-keys", pane, "enter")[0] == 0


def nim_limited(root):
    """NIM 排隊壅塞中 → True（判定同 swe_cap.py；個別金鑰降速但不用排隊不算，2026-12-28）；讀不到或不合法 → False。"""
    return SC.congested()


def load_state(root):
    try:
        return json.loads((root / STATE).read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {}


def save_state(root, st):
    (root / STATE).parent.mkdir(parents=True, exist_ok=True)
    (root / STATE).write_text(json.dumps(st), encoding="utf-8")


def tell(pane, text):
    run("herdr", "agent", "prompt", pane, text)


def auto(root, dry):
    """ommd 閒置時的下一步：還沒做完 → 提示；做完或提示達上限 → 下一張；連續放棄 GIVEUP_MAX 張 → 停到換版。"""
    task, st = session_value(root, "task"), load_state(root)
    ver = session_value(root, "bin")
    if st.get("bin") != ver:   # 換版後重新計算放棄次數
        st.update(bin=ver, given=0, told=False)
    if re.search(r"-swe-\d+$", task):   # 正式任務才看階段；試跑或沒有任務 → 直接派下一張
        stage, why = facts(root)
        if stage in ("wait", "done"):
            # 真正完成（已開 PR 或已合入）：歸零放棄計數，可派下一張
            st.update(given=0, told=False)
        elif stage in NEXT_STAGES:
            # decide/held/fix/conflict/unknown：已放棄的任務（gave==task）不得讓 given 歸零，暫停持續至換版或真正完成
            if st.get("gave") != task:
                st.update(told=False)
        else:
            # start/dev/handoff：還沒做完
            if nim_limited(root):
                return f"CONTINUE {task}（NIM 限流中，不提示、不計次、不換下一張）"
            if st.get("gave") == task:
                # 已放棄的任務：不提示、不計次，保留暫停
                pass
            else:
                n = st.get("n", 0) + 1 if st.get("task") == task else 1
                if n <= NUDGE_MAX:
                    if not dry:
                        if not send(ommd_pane(root), f"任務 {task} 還沒完成，請繼續（交接單 {root}/handoff/{task}.md）。{why}"):
                            raise Stop("FAIL", "提示未送達", 2)
                        save_state(root, {**st, "task": task, "n": n})
                    return f"CONTINUE {task}（第 {n} 次）"
                st.update(gave=task, given=st.get("given", 0) + 1)
                if not dry:
                    tell(LEAD_PANE, f"swe-ommd：{task} 提示 {NUDGE_MAX} 次仍未完成（階段 {stage}）。分支與 worktree 保留，請裁決改派或結案。")
    if st.get("given", 0) >= GIVEUP_MAX:
        if not dry:
            if not st.get("told"):
                tell(TRIAGE_PANE, f"swe-ommd 連續 {GIVEUP_MAX} 張沒做完（最後 {task}），已暫停自動派工，換版後恢復。請查 ommd 或模型端是否異常。")
            save_state(root, {**st, "told": True})
        raise Stop("SKIP", f"連續 {GIVEUP_MAX} 張沒做完，暫停派工到換版", 1)
    if not dry:
        save_state(root, st)
    return dispatch(root, "next", dry)


def dispatch(root, tid, dry):
    branches, heads, merged = local_branches(root), pr_heads("open"), pr_heads("merged")
    if tid == "next":
        tid = pick_next(root, branches, heads, merged)
    if not ID_RE.fullmatch(tid):
        raise Stop("SKIP", f"TaskID 格式不合：{tid[:60]}", 1)
    why = blocked(root, tid, branches, heads, merged)
    if why:
        raise Stop("SKIP", why, 1)
    if dry:
        return f"OK {tid}（dry-run，試跑 commit {len(trial_commits(root, tid, branches))} 個）"
    py = root / "scripts/py"
    rc, o, e = run(sys.executable, "-I", py / "swe_seq.py", "alloc", "--note", tid)
    seq = o.split()[-1] if rc == 0 and o.split() else ""
    if not re.fullmatch(r"swe-\d+", seq):
        raise Stop("FAIL", f"取號失敗：{(e or o).strip()[:120]}", 2)
    br = f"{tid}-{seq}"
    wt = Path(f"{root}-wt") / br
    rc, _, e = run("git", "-C", root, "worktree", "add", "-q", "-b", br, wt, "main")
    if rc:
        raise Stop("FAIL", f"建 worktree 失敗：{e.strip()[:160]}", 2)
    trial = bring_trial(root, wt, tid, trial_commits(root, tid, branches))
    ticket = root / "handoff" / f"{br}.md"
    ticket.write_text(TICKET.format(tid=tid, wt=wt, br=br, trial=trial, row=backlog_row(root, tid)[1], root=root), encoding="utf-8")
    rc, o, e = run("bash", root / "scripts/swe-ommd-start.sh", wt, "auto", timeout=180)
    m = re.search(r"SWE-OMMD STARTED (\S+?)（", o)
    if not m:
        left = f"保留 {wt}"
        # ommd 沒換到這張：收回剛建的單、worktree、分支，否則該任務從此被當成有人在做（試跑 commit 仍在原試跑分支）
        if session_value(root, "task") != br and run("git", "-C", root, "worktree", "remove", wt)[0] == 0:
            run("git", "-C", root, "branch", "-D", br)
            ticket.unlink(missing_ok=True)
            left = "已收回 worktree、分支與交接單"
        raise Stop("FAIL", f"啟動失敗（{br}：{left}）：{(o or e).strip()[-200:]}", 2)
    pane = m.group(1)
    if not send(pane, f"請執行 {ticket}") or session_value(root, "task") != br:
        raise Stop("FAIL", f"訊息未送達或 session 任務不符（{pane}，{ticket}）", 2)
    tell(LEAD_PANE, f"swe-ommd 已接 {tid}（{br}，交接單 {ticket}）：請不要再派給 swe-N，並請 pm 把 backlog 改為 In Progress。")
    return f"OK {br}（{pane}，交接單 {ticket}）"


def main():
    ap = argparse.ArgumentParser(description="派正式任務給 swe-ommd")
    ap.add_argument("--root", default=ROOT)
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("task")
    a = ap.parse_args()
    try:
        print("SWE-OMMD-DISPATCH", auto(Path(a.root), a.dry_run) if a.task == "auto" else dispatch(Path(a.root), a.task, a.dry_run))
        return 0
    except Stop as s:
        print("SWE-OMMD-DISPATCH", s)
        return s.code


if __name__ == "__main__":
    sys.exit(main())
