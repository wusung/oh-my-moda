**Task ID:** SA-221
**PR:** #141 https://github.com/wusung/oh-my-moda/pull/141
**分支：** SA-221-swe-20261352
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352
**Head：** 099887f0d4575510bc47ca91b44c1329483526bf
**標題：** SA-221: 實作 omod auth login|logout|status 子命令（REQ-221 M0-M2）
**開立：** task_pr.py 2026-12-15 04:04:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-221
分支: SA-221-swe-20261352
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-swe-20261352.md

git log --oneline main..HEAD:
099887f0 SA-221: 實作 omod auth login|logout|status 子命令（REQ-221 M0-M2）

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-cli/src/commands/auth/args.rs（新）：AuthCommands clap Subcommand（Login/Logout/Status），與 commands/auth/mod.rs 分離，符合一個功能一個檔。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/auth/mod.rs（改）：auth 子命令分派入口（run），委派 login/logout/status。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/auth/login.rs（改）：從 stdin/TTY 讀入 API key（不回顯提示），寫入憑證庫；不以命令列參數傳入金鑰（FR-221-02）。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/auth/logout.rs（改）：冪等登出，--provider 刪單一，否則刪全部（FR-221-05）。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/auth/status.rs（改）：預設 JSON 的 auth status，loggedIn/activeProvider/method/source/credentials，不發網路請求（FR-221-06, NFR-221-04）。
- oh-my-moda/crates/oh-my-moda-cli/src/args.rs（改）：註冊 Commands::Auth(AuthCommands)。
- oh-my-moda/crates/oh-my-moda-cli/src/app.rs（改）：Commands::Auth 分支分派；壓縮 tracing 初始化使 async_main 回到模組化基準。

憑證庫實作在 oh-my-moda-agent::auth（AuthManager/JsonCredentialStore）：~/.ommd/.credentials.json (0600)，目錄 0700，原子寫入，金鑰值不外洩（FR-221-09, NFR-221-01/02）。第一階段僅支援 api-key（M0/M2），oauth/device 列入第二階段（M3-M6）。

驗收條件（依交接單 Step 4）：
- module_lint.py --repo <worktree> → exit 0（MODULE-LINT OK 134）
- cargo check --workspace --tests → EXIT=0（僅 warnings，無錯誤）
- cargo test --workspace --no-fail-fast → EXIT=0（全部測試通過）

本地黑箱驗證（獨立 HOME 沙盒）：auth status 無金鑰→loggedIn:false/source:none exit 0；stdin 登入→檔案 600/目錄 700，status loggedIn:true/source:credential-store；登出冪等 exit 0；stdout 不洩漏金鑰。

本次不合併、不移除 worktree（由 review tab 與 pr-merge.sh 處理）。
