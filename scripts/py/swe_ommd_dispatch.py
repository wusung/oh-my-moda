#!/usr/bin/env -S python3 -I
"""派正式任務給 swe-ommd（使用者 2026-12-27：ommd 上線，成果直接進 codebase——經 task PR、review、CI）。

用法：swe_ommd_dispatch.py [--root R] [--dry-run] <TaskID>｜next
  next：先收試跑成果——有未合入 commit 的 <TaskID>-swe-ommd 分支（新到舊），該任務可派者取第一個；沒有 → NONE（由呼叫者指定 TaskID）。
可派條件：backlog 狀態 Pending／Redo；In Progress 只限有試跑成果、且 PR 紀錄沒有「已合入」者（合入後等部署也是 In Progress）；GitHub 沒有 <TaskID>-swe-* 的 OPEN PR；沒有本機正式分支 <TaskID>-swe-<n>；
  swe-ommd 的 ommd 閒置（swe-ommd-start.sh 再查一次）。任一查詢失敗 → 不派。
步驟：swe_seq.py 取號 → 從 main 建 worktree／分支 <TaskID>-swe-<n> → 有試跑分支就 cherry-pick（衝突則放棄帶入，交接單註明）
  → 寫 handoff/<TaskID>-swe-<n>.md → swe-ommd-start.sh → 送「請執行 <交接單>」→ 核對 .swe-ommd-session 的 task。
最後一行：SWE-OMMD-DISPATCH OK <TaskID>-swe-<n>｜NONE｜SKIP <原因>｜FAIL <原因>（exit 0／0／1／2）
"""
import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = "/home/ubuntu/Workspace/oh-my-moda"
OPEN_STATES = ("Pending", "Redo")
ID_RE = re.compile(r"[A-Z]+-[0-9]+[a-z]?(?:-[A-Za-z0-9]+)*")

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
3. cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過；失敗的項目單獨重跑，並照實寫結果。cargo 名額不足時會排隊，等待即可，不要中止別人的程序。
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


def open_pr_heads(root):
    rc, o, e = run("gh", "pr", "list", "--state", "open", "--limit", "200", "--json", "headRefName", "-R", "wusung/oh-my-moda")
    if rc:
        raise Stop("FAIL", f"GitHub 查詢失敗：{e.strip()[:120]}", 2)
    return [p["headRefName"] for p in json.loads(o)]


def blocked(root, tid, branches, heads):
    """不可派的原因；可派 → ""。"""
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
    return f"{tid} 已有正式分支或 PR：{hit}" if hit else ""


def trial_commits(root, tid, branches):
    b = f"{tid}-swe-ommd"
    if b not in branches:
        return []
    rc, o, _ = run("git", "-C", root, "rev-list", "--reverse", "--no-merges", f"main..{b}")
    return o.split() if rc == 0 else []


def pick_next(root, branches, heads):
    for b in branches:
        tid = b[:-len("-swe-ommd")] if b.endswith("-swe-ommd") else ""
        if tid and ID_RE.fullmatch(tid) and trial_commits(root, tid, branches) and not blocked(root, tid, branches, heads):
            return tid
    raise Stop("NONE", "沒有可收的試跑成果；請從 backlog 選任務後以 TaskID 執行", 0)


def bring_trial(root, wt, tid, commits):
    if not commits:
        return ""
    rc, _, _ = run("git", "-C", wt, "cherry-pick", *commits)
    if rc == 0:
        return f"分支上已有試跑時的 {len(commits)} 個 commit（來自 {tid}-swe-ommd），未經完整測試：先核對是否符合需求，再補齊並測試。"
    run("git", "-C", wt, "cherry-pick", "--abort")
    return f"試跑分支 {tid}-swe-ommd 與 main 衝突，沒有帶入；可用 git show 參考，重新實作。"


def dispatch(root, tid, dry):
    branches, heads = local_branches(root), open_pr_heads(root)
    if tid == "next":
        tid = pick_next(root, branches, heads)
    if not ID_RE.fullmatch(tid):
        raise Stop("SKIP", f"TaskID 格式不合：{tid[:60]}", 1)
    why = blocked(root, tid, branches, heads)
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
        raise Stop("FAIL", f"啟動失敗（worktree 與交接單 {ticket} 已建立）：{(o or e).strip()[-200:]}", 2)
    pane = m.group(1)
    rc1, _, _ = run("herdr", "pane", "send-text", pane, f"請執行 {ticket}")
    rc2, _, _ = run("herdr", "pane", "send-keys", pane, "enter")
    session = (root / "docs/coordination/.swe-ommd-session").read_text(encoding="utf-8")
    if rc1 or rc2 or f"\ntask={br}\n" not in session:
        raise Stop("FAIL", f"訊息未送達或 session 任務不符（{pane}，{ticket}）", 2)
    return f"OK {br}（{pane}，交接單 {ticket}）"


def main():
    ap = argparse.ArgumentParser(description="派正式任務給 swe-ommd")
    ap.add_argument("--root", default=ROOT)
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("task")
    a = ap.parse_args()
    try:
        print("SWE-OMMD-DISPATCH", dispatch(Path(a.root), a.task, a.dry_run))
        return 0
    except Stop as s:
        print("SWE-OMMD-DISPATCH", s)
        return s.code


if __name__ == "__main__":
    sys.exit(main())
