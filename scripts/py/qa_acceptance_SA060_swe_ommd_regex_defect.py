#!/usr/bin/env -S python3 -I
"""SA-060-swe-ommd-regex-defect QA 驗收腳本（Python，標準庫，python3 -I）。

取代 oh-my-moda/tests/acceptance/SA-060-swe-ommd-regex-defect.sh（新腳本預設寫 Python，
見 scripts.md「撰寫新腳本：預設 Python」與 bash_lint new-file 規則）。

驗收條件（來自 handoff/SA-060-swe-ommd-regex-defect-merge-platform.md）：
條件 1：程式碼已修改並 commit（訊息含 Task ID SA-060-swe-ommd-regex-defect）
條件 2：以 task_pr.py 開 task PR，寫 PR 紀錄 handoff/SA-060-swe-ommd-regex-defect-merge-platform.md
條件 3：未在本機編譯（skip，流程條件）
條件 4：--（空條件，skip）

用法：python3 -I qa_acceptance_SA060_swe_ommd_regex_defect.py

最後一行：QA-ACCEPTANCE OK|FAIL <說明>
"""
import os
import subprocess
import sys

TASK_ID = "SA-060-swe-ommd-regex-defect"
REPO = "/home/ubuntu/Workspace/oh-my-moda"
MERGE_RECORD = f"{REPO}/handoff/{TASK_ID}-merge-platform.md"


def main() -> int:
    findings = []
    ok = True

    # 條件 1：git log 含 Task ID 的 commit
    try:
        proc = subprocess.run(
            ["git", "-C", REPO, "log", "--oneline", "--all", "--grep=" + TASK_ID],
            capture_output=True, text=True, timeout=30,
        )
    except (OSError, subprocess.TimeoutExpired):
        proc = None
    if proc is not None and proc.returncode == 0 and TASK_ID in proc.stdout:
        findings.append("條件 1 PASS：git log 含 Task ID " + TASK_ID)
    else:
        findings.append("條件 1 FAIL：git log 未找到含 Task ID " + TASK_ID + " 的 commit")
        ok = False

    # 條件 2：task PR 紀錄存在且含 PR 與 Task ID
    try:
        with open(MERGE_RECORD, encoding="utf-8", errors="replace") as fh:
            record = fh.read()
    except OSError:
        record = ""
    if record and "PR:" in record and TASK_ID in record:
        findings.append("條件 2 PASS：task PR 紀錄 " + MERGE_RECORD)
    else:
        findings.append("條件 2 FAIL：未找到 task PR 紀錄 " + MERGE_RECORD)
        ok = False

    findings.append("條件 3 skip：未在本機編譯（build／test 由 GitHub Actions 判定）")
    findings.append("條件 4 skip：空條件，無內容")

    status = "OK" if ok else "FAIL"
    print(" | ".join(findings))
    print(f"QA-ACCEPTANCE {status} {TASK_ID}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
