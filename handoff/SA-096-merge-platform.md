**Task ID:** SA-096
**PR:** #275 https://github.com/wusung/oh-my-moda/pull/275
**分支：** SA-096-swe-20261604
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604
**Head：** ba3936d5b81203a4af5395102f1fc08511115cc6
**標題：** SA-096: 實作 Status line（REQ-076）
**開立：** task_pr.py 2026-12-17 19:20:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-096 修正 PR #275 CI lint FAIL 並重新與 main 可合併

Task ID：SA-096
分支：SA-096-swe-20261604
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604
本次修正與原因：
- PR #275 CI（run 50036245793, job=lint）FAIL。module_lint 回報 `VIOLATION file oh-my-moda/crates/oh-my-moda-config/src/settings.rs 1530 > 基準 1529`；基準線只能下修、不可調高，故在不改行為前提下刪除多餘空行，使 settings.rs 回到 1529 行。
- main 前進至 5a5f72d5（PR #276 等），與本分支的 app.rs/args.rs 產生 modify/add 衝突；已 `git merge main` 解決，保留雙方功能（SA-096 的 statusline/REQ-076 與 main 的 vim/REQ-077 並存），未刪除任何子命令。
- 本地驗證：cargo check --workspace--tests EXIT=0；cargo test --workspace--no-fail-fast TEST_EXIT=0；module_lint MODULE-LINT OK 224、LINT_EXIT=0。
- 筆記：docs/notes/swe/SA-096.md 補 `## 2026-12-17 swe-20261613`（結果／根因／教訓），與修正同一個 commit。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604 log --oneline main..HEAD`：
ba3936d5 SA-096: 併入 main 並解決 app.rs/args.rs 衝突（statusline 與 Vim 並存；settings.rs 回到 module 基準線 1529 行）
16d9fdea SA-096: 修 CI lint FAIL（settings.rs 回到 module 基準線 1529 行）

驗收條件（PR 紀錄 SA-096-merge-platform.md）：
- cargo check --workspace--tests：EXIT=0
- cargo test --workspace--no-fail-fast：TEST_EXIT=0
- module_lint：LINT_EXIT=0，未引入新違規
- PR 與 main 可合併（worktree 已 `git merge main`，已解決衝突）
