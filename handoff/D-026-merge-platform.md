**Task ID:** D-026
**PR:** #305 https://github.com/wusung/oh-my-moda/pull/305
**分支：** D-026-swe-20261676
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-026-swe-20261676
**Head：** 1ef27b8bfd3a7f87d4d53d5a2d29e933c43006bc
**標題：** D-026: 修復 ommd session 與工作樹 task 對應邏輯
**開立：** task_pr.py 2026-12-18 09:46:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-026：修復 ommd session 與工作樹 task 對應邏輯（修正 CI lint 失敗）

## Task ID
D-026

## 分支
D-026-swe-20261676

## Worktree
/home/ubuntu/Workspace/oh-my-moda-wt/D-026-swe-20261676/oh-my-moda

## 派工單
/home/ubuntu/Workspace/oh-my-moda/handoff/D-026-swe-20261681.md

## 本次修正與原因
CI lint (module_lint.py --base fb65fdfdd, run 50198732857) 單一違規：
`crates/oh-my-moda-cli/src/app.rs::async_main` 615 行 > 基準 585 行（分類：實作缺陷）。
D-026 將 session/task 對應驗證 inline 寫入 async_main，導致單一函式超過 100 行上限並突破基準。本次將 --session-id/--continue/--resume 的 task 對應驗證、--resume 同名過濾與 remote-control suffix 產生抽成輔助函式（require_task_match / filter_task_compatible_sessions / remote_control_suffix），使 async_main 由 615 行縮至 571 行（≤ 基準 585）；以 module_lint --write-baseline 下修基準；新增 docs/notes/swe/D-026.md 筆記。僅修本任務的問題。

## 變更紀錄（git log --oneline main..HEAD）
1ef27b8bf D-026: 將 session/task 對應驗證抽為輔助函式，使 async_main 回到基準行數以下
af2107eed D-026: 修復 ommd session 與工作樹 task 對應邏輯

## 驗收條件
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：通過（全 workspace 0 失敗）
- module_lint --base fb65fdfdd：MODULE-LINT OK
- commit 訊息含 Task ID D-026，並以 Co-Authored-By: Claude Code <noreply@anthropic.com> 結尾
- 以 task_pr.py 重推同一張 PR #305，PR 紀錄寫 handoff/D-026-merge-platform.md

---
🤖 Generated with [Claude Code](https://claude.com/claude-code)
