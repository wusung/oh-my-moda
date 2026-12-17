**Task ID:** SA-096
**PR:** #275 https://github.com/wusung/oh-my-moda/pull/275
**分支：** SA-096-swe-20261604
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604
**Head：** 07bbaff34b3fa8539dc31031c64e23ecc251c1b4
**標題：** SA-096: 實作 Status line（REQ-076）
**開立：** task_pr.py 2026-12-17 18:54:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-096 實作 Status line（REQ-076）——修正 PR #275 與 main 的合併衝突

Task ID：SA-096
分支：SA-096-swe-20261604
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-096-swe-20261609.md

本次修正與原因：
- PR #275 head b3fdb5bc 與 main 衝突退回（SA-096-verify-fail.md：「退回原因：衝突」，分類：實作缺陷）。
- 在原 worktree 內 `git merge main`（不 rebase），兩次合入目前 main（61eb1355），解決 settings.rs 修改/刪除衝突：checkpoint（main）與 statusline（SA-096）並存、依字母序登記；app.rs/args.rs/commands/mod.rs 自動合併已同時保留兩組子命令註冊；未動 Rust 原始碼。
- 本機驗證：cargo check --workspace--tests EXIT=0；cargo test --workspace--no-fail-fast TEST_EXIT=0（sa154_interactive_rendering 7 通過）。
- 補寫 docs/notes/swe/SA-096.md 2026-12-17 swe-20261609 筆記（結果／根因／教訓）。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604 log --oneline main..HEAD`：
07bbaff3 Merge branch 'main' into SA-096-swe-20261604
12eb8443 SA-096: 合併 main 並解決 PR #275 與 main 的衝突（statusline 與 checkpoint 並存）
b3fdb5bc SA-096: 實作 Status line（REQ-076）

驗收條件（PR 紀錄 SA-096-merge-platform.md）：
- cargo check --workspace--tests：EXIT=0
- cargo test --workspace--no-fail-fast：TEST_EXIT=0
- module_lint：LINT_EXIT=0，未引入新違規
- PR 與 main 可合併（已 `git merge main` 解衝突）

不合併、不直接執行 gh，由 pr-merge.sh 以 gh pr merge 合入 main。
