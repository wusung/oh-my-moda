**Task ID:** SA-102
**PR:** #328 https://github.com/wusung/oh-my-moda/pull/328
**分支：** SA-102-swe-20261717
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261717
**Head：** 63ba6c998d76ec2c8d4f819e05619677d7a3cd8a
**標題：** 實作 install 指令（安裝 Claude Code 原生建置）
**開立：** task_pr.py 2026-12-18 18:22:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-102
分支: SA-102-swe-20261717
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20261717/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-102-swe-20261717.md

`git log --oneline main..HEAD`:
63ba6c998 SA-102: 實作 install 指令（安裝 Claude Code 原生建置）

改了哪些檔與原因：
- crates/oh-my-moda-cli/src/commands/install.rs（新）：實作 `ommd install [target]`（REQ-102），接受 stable、latest 或特定版本號；從發佈端查詢版本資訊、下載、SHA-256 驗證、原子安裝為 claude（保留 .prev 備份）；安裝過程以 stderr 回報進度，失敗不變更現行安裝並提供明確錯誤訊息。
- crates/oh-my-moda-cli/src/commands/install/tests.rs（新）：unit tests（目標解析/拒絕、版本驗證、release URL 組建、SHA-256 比對、原子安裝建立 .prev、失敗保留原檔）。
- crates/oh-my-moda-cli/src/commands/mod.rs：依字母序登記 `pub(crate) mod install;`（在 insights 與 instance 之間）。
- crates/oh-my-moda-cli/src/args.rs：新增 InstallArgs 匯入與 Commands::Install 列舉（在 Insights 與 Keybindings 之間）。
- crates/oh-my-moda-cli/src/app.rs：新增 run_command 分派臍呼叫 commands::install::run。

驗收條件：
- cargo check --workspace --tests：通過，無 error、無新增 warning。
- cargo test --workspace --no-fail-fast：通過，0 失敗。
