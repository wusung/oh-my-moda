# SA-060-swe-ommd-verify-fail swe 筆記

## 2026-12-19 swe-20261854

**結果**：PR #402 被推進器退回，原因是分支 `SA-060-swe-ommd-verify-fail-swe-20261851`（head 60a739f35fd0f4d1d143f055fda529866118329e）與 main 衝突，GitHub 無法合併（退回檔：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-060-swe-ommd-verify-fail-verify-fail.md，原文「分支 ... 的 PR #402 與 main 衝突；退回原因：衝突」）。

**根因**：前一輪 dev-N 已在分支上 commit 修復（escape_literal_braces 與其測試），卻未先將 main 合進分支即開 PR；此間 main 又前進 24 個 commit，其中包含 Grep 工具相關變更（3064f9d0d），導致 GitHub 無法自動合併。

**教訓**：task_pr.py 推送／開 PR 前必須先在本地 `git merge main` 解完衝突，並以 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 驗證後再 commit 與重推；不得假設分支頭始終可與 main 自動合併。
