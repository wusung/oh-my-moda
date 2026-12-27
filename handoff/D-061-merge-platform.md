**Task ID:** D-061
**PR:** #876 https://github.com/wusung/oh-my-moda/pull/876
**分支：** D-061-swe-20262495
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-061-swe-20262495
**Head：** 37d1afd3bc8e0200726e98b710e7e6c8318d61b9
**標題：** Bash 逾時訊息寫明上限與調整方式
**開立：** task_pr.py 2026-12-27 03:57:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

D-061：Bash 逾時的 tool_result 現在寫明上限秒數（`Command timed out after <N>s`）與調整方式（`limit set by OMMD_BASH_TIMEOUT_SECS`），並附上逾時前已產生的 stdout/stderr（各自截斷）；`is_error` 維持 true，逾時仍會終止整個程序群組。

## 改動

- `oh-my-moda/crates/oh-my-moda-agent/src/tool/bash/proc_group.rs`
  - 新增 `TIMEOUT_ECHO_BYTES = 16 * 1024` 與 `read_remaining()`。
  - 逾時時先 `guard.terminate(&mut child)` 終止整個行程樹（孫程序一併結束），再讀出尚未讀出的 stdout/stderr（子程序已終止，管線會 EOF），各自截斷後附在錯誤訊息後。
  - `Finished` 新增 `#[derive(Debug)]`。
- `oh-my-moda/crates/oh-my-moda-agent/src/tool/bash/output.rs`
  - `Finished` 增加 `#[derive(Debug)]`。
- `docs/notes/swe/D-061.md`：開發筆記。

## 驗收

1. Bash 逾時 tool_result 含「Command timed out after <N>s」與 OMMD_BASH_TIMEOUT_SECS；is_error 維持 true；逾時仍會結束整個程序群組。✓
2. 逾時前已產生的 stdout/stderr 附在訊息後（各自截斷）。✓
3. 測試實際跑過並通過。`cargo test -p oh-my-moda-agent --lib bash` → 53 passed, 0 failed；`module_lint.py` → MODULE-LINT OK 1099，baseline 未調高。

Commit: 37d1afd3bc8e0200726e98b710e7e6c8318d61b9

TASKPR OPEN

**已合入：** PR #876 2c9a7cafeb4d2d21862b703206ffafc2234a2d10（pr_merge.py）
