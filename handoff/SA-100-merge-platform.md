**Task ID:** SA-100
**PR:** #279 https://github.com/wusung/oh-my-moda/pull/279
**分支：** SA-100-swe-20261614
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20261614
**Head：** 741bca53185ca6f37115f2556ebac0436974263f
**標題：** SA-100: 實作 Usage command
**開立：** task_pr.py 2026-12-17 19:39:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-100
**分支:** SA-100-swe-20261614
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20261614
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/swe-20261614.md

**git log --oneline main..HEAD:**
741bca53 SA-100: 實作 Usage command（REQ-081）

**改了哪些檔與原因:**
- crates/oh-my-moda-cli/src/commands/usage.rs（新增）：實作 `ommd usage` / `ommd cost` / `ommd stats` 子命令，顯示 Session 用量與預估花費、Prompt cache 行、Plan usage breakdown；僅讀本機統計，不發計費 API 請求（REQ-081 / NFR-081-01）。
- crates/oh-my-moda-cli/src/commands/usage/tests.rs（新增）：單元測試（預估花費計算、50% 折扣、模型定價查詢、plan breakdown share ≥10% 閾值、d/w 切換結構、managed pricing 預設 1.0）。
- crates/oh-my-moda-cli/src/commands/mod.rs（修改）：登記 `pub(crate) mod usage;`。
- crates/oh-my-moda-cli/src/app.rs（修改）：`run_command` 分派 `Commands::Usage` 與 `Commands::UsageCredits`。
- crates/oh-my-moda-cli/src/args.rs（修改）：`Commands` enum 新增 `Usage(UsageArgs)`（aliases `cost`、`stats`）與 `UsageCredits`。

**驗收條件:**
- cargo check --workspace --tests：EXIT=0
- cargo test --workspace --no-fail-fast：TEST_EXIT=0（10 個 usage 測試皆通過）
- python3 -I scripts/py/module_lint.py：LINT_EXIT=0，未引入新違規
- commit 訊息含 SA-100
- /cost 與 /stats 為 /usage 別名（clap alias）
- /usage-credits 於非互動模式不發網路請求（僅印出提示）

**已合入：** PR #279 d11913b75d4a0a020c3903a1e7bba0435ea5ebbf（pr_merge.py）
