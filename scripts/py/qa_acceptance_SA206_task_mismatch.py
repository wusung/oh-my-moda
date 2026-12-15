#!/usr/bin/env -S python3 -I
"""SA-206-swe-ommd-task-mismatch-defect QA 驗收腳本（Python，標準庫，python3 -I）。

驗收條件（來自 handoff/SA-206-swe-ommd-task-mismatch-defect.md Resolution）：
1. session 檔案 task 欄與指派任務一致（task=SA-206-swe-ommd）
2. worktree 內無 task mismatch 證據（SA-204b 檔案已移除）
3. worktree 狀態乾淨（無未提交變更）

最後一行：QA-ACCEPTANCE OK|FAIL <說明>
"""
import subprocess
import sys
from pathlib import Path

REPO = Path("/home/ubuntu/Workspace/oh-my-moda")
SESSION = REPO / "docs" / "coordination" / ".swe-ommd-session"
WORKTREE = Path("/home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd")
EXPECTED_TASK = "SA-206-swe-ommd"


def run(cmd):
    p = subprocess.run(cmd, capture_output=True, text=True, timeout=30)
    return p.returncode, p.stdout, p.stderr


def main():
    findings = []

    # 1. 檢查 session 檔案 task 欄
    if SESSION.exists():
        text = SESSION.read_text(encoding="utf-8", errors="replace")
        task = None
        for line in text.splitlines():
            if line.startswith("task="):
                task = line.split("=", 1)[1].strip()
                break
        if task == EXPECTED_TASK:
            findings.append(f"session task={task} 與指派一致")
        else:
            findings.append(f"session task={task!r} 不符（預期 {EXPECTED_TASK}）")
    else:
        findings.append("session 檔案不存在")

    # 2. 檢查 worktree 內是否殘留 SA-204b task mismatch 檔案
    mismatch_found = False
    if WORKTREE.exists():
        for pattern in ("**/SA-204b*", "**/sa-204b*"):
            for _p in WORKTREE.glob(pattern):
                mismatch_found = True
                findings.append(f"發現 task mismatch 檔案：{_p}")
    if not mismatch_found:
        findings.append("worktree 內無 SA-204b task mismatch 檔案")

    # 3. 檢查 worktree 狀態是否乾淨
    if WORKTREE.exists():
        rc, out, _ = run(["git", "-C", str(WORKTREE), "status", "--porcelain", "-uno"])
        if rc == 0:
            if out.strip():
                findings.append(f"worktree 有未提交變更：{out.strip()[:120]}")
            else:
                findings.append("worktree 狀態乾淨")
        else:
            findings.append(f"worktree git status 失敗（rc={rc}）")

    failed = any(
        "不符" in f or "不存在" in f or "發現 task mismatch" in f
        or "未提交變更" in f or "失敗" in f
        for f in findings
    )
    status = "FAIL" if failed else "OK"
    print(" | ".join(findings))
    print(f"QA-ACCEPTANCE {status} {'；'.join(findings)}")
    return 0 if status == "OK" else 1


if __name__ == "__main__":
    sys.exit(main())
