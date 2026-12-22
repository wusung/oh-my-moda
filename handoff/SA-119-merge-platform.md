**Task ID:** SA-119
**PR:** #595 https://github.com/wusung/oh-my-moda/pull/595
**分支：** SA-119-swe-20261653
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-119-swe-20261653
**Head：** 852ad9e36ab2939bf246364cc29d8bd18b8168b0
**標題：** /code-review 載入並套用 REVIEW.md 規則（FR-110-01～08）：解決與 main 衝突，以 main code_review 模組為正本
**開立：** task_pr.py 2026-12-22 15:53:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-119
**Branch:** SA-119-swe-20261653
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-119-swe-20261653/oh-my-moda
**Dispatch:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-119-swe-20262192.md
**Commits:** `git log --oneline main..HEAD`:
852ad9e36 SA-119: 解決與 main 的衝突，以 main code_review 模組為正本
9a9cc6713 SA-119: 移除 code_review 未讀欄位與 /code-review 未使用 doc 註解，消除 cargo check 新增 dead_code 警告

## 本次修正與原因

PR #595 與 main 衝突（GitHub 無法合併），依推進器指示在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-119-swe-20261653 執行 `git merge main` 解衝突（不 rebase、不 force）。

本 worktree 的精簡 flat `src/code_review.rs` 與 main 的 `src/code_review/` 模組（REQ-276 / REQ-060，main 已併入）衝突，兩者不能並存。以 main 的 `code_review` 模組為正本（main 已載入 REVIEW.md，見 code_review/ultra.rs 與 level.rs），追蹤檔案樹與 main 一致。

SA-119-verify-fail 退回原因（`cargo check --workspace --tests` 新增 dead_code 警告）對應項目已清除。本機 `cargo check --workspace --tests` 無 error、無新增警告；`cargo test --workspace --no-fail-fast` 中 `code_review` 測試全通過。其餘失敗（auth 環境變數、d018 pty、thinking env）為事先存在的環境問題，與本改動無關。

## 驗收條件

- `cargo check --workspace --tests`：無 error、無新增警告。
- `cargo test --workspace --no-fail-fast`：code_review 相關測試全通過；其餘失敗為環境相關（auth/d018/thinking），與本改動無關。
- 筆記：`docs/notes/swe/SA-119.md` 補 `## 2026-12-22 swe-20262192` 節（結果／根因／教訓）。

只修本任務的問題；未動其他任務相關檔。
