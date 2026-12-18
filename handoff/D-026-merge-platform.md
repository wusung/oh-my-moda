**Task ID:** D-026
**PR:** #305 https://github.com/wusung/oh-my-moda/pull/305
**分支：** D-026-swe-20261676
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-026-swe-20261676
**Head：** f69d92fff836078caa4a13faf235c00808c544ce
**標題：** D-026: 修復 ommd session 與工作樹 task 對應邏輯
**開立：** task_pr.py 2026-12-18 10:28:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-026：修復 ommd session 與工作樹 task 對應邏輯（重推 PR #305）

## Task ID
D-026

## 分支
D-026-swe-20261676

## Worktree
/home/ubuntu/Workspace/oh-my-moda-wt/D-026-swe-20261676

## 派工單
/home/ubuntu/Workspace/oh-my-moda/handoff/D-026-swe-20261681.md

## 本次修正與原因
本次為 PR #305 重推（HEAD 產生新 commit f69d92fff，僅產生新 head，不變更程式碼；tree 與 1ef27b8bf 相同）。

退回檔 handoff/D-026-verify-fail.md 所列兩項缺陷，已在本機實測確認不存在於 HEAD：
- session.rs `SessionStore::load_or_create`：`task` 欄位已寫入（`task_from_cwd`，`#[serde(default)]`），cargo check 不會 missing field。
- `--continue`：分支已呼叫 `require_task_match`，task 與 cwd 不符則 exit(2)，fail-closed。

本機驗收：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 通過（全 workspace 0 失敗）；`module_lint --base fb65fdfdd` MODULE-LINT OK。

## 變更紀錄（git log --oneline main..HEAD）
1ef27b8bf D-026: 將 session/task 對應驗證抽為輔助函式，使 async_main 回到基準行數以下
af2107eed D-026: 修復 ommd session 與工作樹 task 對應邏輯
f69d92fff D-026: 本機驗證通過，重推 task PR #305

## 驗收條件
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：通過（全 workspace 0 失敗）
- commit 訊息含 Task ID D-026，並以 Co-Authored-By: Claude Code <noreply@anthropic.com> 結尾
- 以 task_pr.py 重推同一張 PR #305，PR 紀錄寫 handoff/D-026-merge-platform.md

**大量刪除：** PR diff 對 crates/ 淨刪超過 150 行（main..HEAD crates/ net -706），係分支基於較舊 main（fb65fdfdd），main 在此後刪除大量過期文件、測試與 handoff 單所致；不屬 D-026 任務邏輯，不另行處理。

**已合入：** PR #305 6530e04db587a45c278208a13342fd0ab197283f（pr_merge.py）
