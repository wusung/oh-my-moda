**Task ID:** SA-119
**PR:** #595 https://github.com/wusung/oh-my-moda/pull/595
**分支：** SA-119-swe-20261653
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-119-swe-20261653
**Head：** 228c52c533f709e2232665d43f7ae5db79a1e1b5
**標題：** /code-review 載入並套用 REVIEW.md 規則（FR-110-01～08）：解決與 main 衝突，以 main code_review 模組為正本
**開立：** task_pr.py 2026-12-22 16:57:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-119
**Branch:** SA-119-swe-20261653
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-119-swe-20261653
**Dispatch:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-119-swe-20262196.md
**Commits:** `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-119-swe-20261653 log --oneline main..HEAD`:
228c52c53 SA-119: 補寫 swe-20262196 筆記節（verify-fail 退回結果、根因、教訓），程式碼樹維持與 main 一致
852ad9e36 SA-119: 解決與 main 的衝突，以 main code_review 模組為正本
9a9cc6713 SA-119: 移除 code_review 未讀欄位與 /code-review 未使用 doc 註解，消除 cargo check 新增 dead_code 警告

## 本次修正與原因

依 SA-119-verify-fail.md 兩項退回修正：

1. `cargo check --workspace --tests` 新增 dead_code 警告（RuleMock.fix_patch / content 欄位未讀取）：本分支已無新增 Rust 警告，本機 `cargo check --workspace --tests` 0 error，且 code_review/slash_commands 無任何警告；其餘警告皆為本分支未碰過檔案的 pre-existing 警告（與 main 樹同一）。
2. PR #595（head 852ad9e36）diff 曾含 14 檔與 SA-119 無關的其他任務變更，且 diff 中無任何 code_review.rs 變更：commit 852ad9e36 已以 main 的 `code_review` 模組為正本解決 add/add 衝突，程式碼樹與 main 一致；`git diff main HEAD` 僅剩 docs/notes/swe/SA-119.md 與 SA-119 相關的 handoff 檔案，未動其他任務相關檔。

筆記：docs/notes/swe/SA-119.md 補 `## 2026-12-22 swe-20262196` 節（結果／根因／教訓，引用 SA-119-verify-fail.md 原文）。

## 驗收條件

- `cargo check --workspace --tests`：0 error，無新增警告。
- `cargo test --workspace --no-fail-fast`：code_review 相關測試全通過（lib 15 筆、code_review_command_test.rs 18/18、code_review_gh_test.rs 3/3）；其餘失敗（auth 環境變數、d089 thinking env）為事先存在的環境問題，與本改動無關。
- 筆記：已補 `## 2026-12-22 swe-20262196` 節。

只修本任務的問題；未動其他任務相關檔。
