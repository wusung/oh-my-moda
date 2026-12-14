**Task ID:** SA-221
**PR:** #141 https://github.com/wusung/oh-my-moda/pull/141
**分支：** SA-221-swe-20261352
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352
**Head：** 13064a18783187238a56079071e7ed16de6e6931
**標題：** 實作 ommd auth login/logout/status（M0-M2）
**開立：** task_pr.py 2026-12-15 04:00:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-221
分支: SA-221-swe-20261352
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352
派交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-swe-20261352.md

git log --oneline main..HEAD:
13064a18 SA-221: 實作 ommd auth login/logout/status 子命令（M0-M2）

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-agent/src/auth/{credential,mod,store}.rs：新增憑證模型、JSON 憑證庫（0600/0700、atomic write）、授權來源解析（FR-221-08 層級：設定檔 > OAuth/裝置碼 > API key > env > none）。
- oh-my-moda/crates/oh-my-moda-agent/src/lib.rs：登記 auth 模組。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/auth/{login,logout,status,mod}.rs：新增 ommd auth login|logout|status 子命令（clap AuthCommands，login 僅支援 api-key；oauth/device 回報未實作；logout 冪等；status 預設 JSON 不洩漏密值）。
- oh-my-moda/crates/oh-my-moda-cli/src/args.rs：新增 Commands::Auth 與 AuthCommands。
- oh-my-moda/crates/oh-my-moda-cli/src/app.rs：dispatch arm Commands::Auth。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/mod.rs：登記 auth 子模組。

驗收條件（第一階段 M0-M2）：
- cargo check --workspace --tests：通過。
- cargo test --workspace --no-fail-fast：全部通過。
- scripts/py/module_lint.py：MODULE-LINT OK 126，exit 0。
- 黑箱：OMMD_API_KEY 環境變數 → auth status loggedIn:true/activeProvider:moda/method:api-key/source:env:OMMD_API_KEY；無憑證 → loggedIn:false/source:none；printf 金鑰 | auth login --provider moda → 寫入 ~/.ommd/.credentials.json（mode 600）、source:credential-store；logout → loggedIn:false 且冪等 exit 0。

純文件：否
