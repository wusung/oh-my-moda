**Task ID:** D-284
**PR:** #813 https://github.com/wusung/oh-my-moda/pull/813
**分支：** D-284-swe-20262418
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-284-swe-20262418
**Head：** d136253eaf23fab0eb7c31fb7d79b0d86d7ee053
**標題：** D-284／D-285: 子代理的 worktree 進入不改主 session 目錄，結果冒泡到主 TUI
**開立：** task_pr.py 2026-12-25 16:15:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**大量刪除：** 否（新增 +32 行，刪除 1 行）

**Task ID：** D-284
**分支：** D-284-swe-20262418
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-284-swe-20262418
**退回來源：** handoff/D-284-verify-fail.md 最後一段「重驗：PR #813 review agent FAIL（head 09245f5df）」（`/copy` 相對寫檔路徑）

## 本次修正（第 7 輪，review agent）
1. **`/copy` 寫檔路徑改讀執行單元目錄**：`oh-my-moda-agent/src/copy_command.rs` 的 `CopyIo.cwd` 原用 `std::env::current_dir()`，改為 `copy_cwd()`（包住 `exec_cwd::current()`）。EnterWorktree 後，相對路徑與預設檔名（`ommd-copy-N.md`）寫入 worktree，不再覆寫主工作樹。
2. 新增測試 `copy_command::tests::copy_relative_write_follows_execution_unit`（`copy_command/tests.rs`）：在 `exec_cwd::scope` 內設定單元目錄，驗證 `copy_cwd()` 與相對路徑寫檔結果都落在單元目錄。
- 筆記：docs/notes/swe/D-284.md 新增 `## 2026-12-25 swe-20262440` 節。

## 範圍判定
退回檔此項標註 D-284 實作缺陷、為 REQ-189 FR-189-03 的工作目錄來源，屬本任務，已修正。

## 本地驗證
- `cargo check --workspace --tests` → Finished（僅既有 warning）
- `cargo test --workspace --no-fail-fast` → 338 個 test result 行，passed=4645、failed=0（exit 0）
- `python3 -I scripts/py/module_lint.py --base main`（worktree 根目錄）→ `MODULE-LINT OK 1032`

## 未做項目（逐條說明）
- `oh-my-moda-agent` 內 `code_conventions/prompt.rs:141`、`app.rs`、`session.rs`、`block.rs` 等仍讀行程目錄的讀取點：不在本輪退回檔的明列項目，依範圍規則不實作，需另開任務盤點。（沿用前幾輪說明）
- 驗收 #7a／#7b（`.worktreeinclude` 複製）：屬 SA-189，未在本 PR。（沿用前幾輪說明）

## 本分支提交（`git log --oneline main..HEAD`）
見 PR 紀錄 handoff/D-284-merge-platform.md。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #813 12519583ca10bf92640c4e36203238df0fc8c71d（pr_merge.py）
