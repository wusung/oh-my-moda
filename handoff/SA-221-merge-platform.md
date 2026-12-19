**Task ID:** SA-221
**PR:** #269 https://github.com/wusung/oh-my-moda/pull/269
**分支：** SA-221-swe-20261593
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261593
**Head：** b856bca4259ea93698ba2b5a00ee067ff372d29b
**標題：** SA-221: 實作登入功能（REQ-221）
**開立：** task_pr.py 2026-12-17 13:41:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-221
分支: SA-221-swe-20261593
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261593/oh-my-moda
派工單: handoff/SA-221（交付 platform 合併工作）

git log --oneline main..HEAD:
b856bca4 SA-221: 實作登入功能（REQ-221）

改動與原因：
- crates/oh-my-moda-cli/src/commands/auth/{mod,login,logout,status}.rs：實作 ommd auth login/logout/status 三個子命令（REQ-221 M0-M2），moda 為預設 provider；TTY 以 echo-disabled 提示讀取並設 5 分鐘逾時，非 TTY 讀 stdin 一行；upsert 憑證至 ~/.ommd/.credentials.json（檔案 0600、目錄 0700、temp file + rename）。
- crates/oh-my-moda-cli/src/commands/auth/login/tests.rs：新增 parse_provider_selection 單元測試（9 筆）。
- crates/oh-my-moda-cli/src/commands/auth/status/tests.rs：新增 build_status_report 單元測試（未登入 / env / store / config / oauth / 跨 provider），以 ENV_GUARD Mutex 序列化 set_var/remove_var。
- crates/oh-my-moda-agent/src/auth/{mod,credential,tests}.rs：CredentialView method 以 kebab-case 序列化（api-key/oauth/device/none，不改存檔格式）；resolve_auth_source 依 FR-221-08 優先順序（設定檔 > store OAuth/device > store API key > 環境變數 > none）解析認證來源，並新增 8 筆單元測試，以 ENV_GUARD 序列化。
- crates/oh-my-moda-cli/src/commands/setup_token/tests.rs：加 SUB_ENV_GUARD Mutex，序列化 HOME / OMMD_CLAUDE_SUBSCRIPTION_ACTIVE 動態環境變數測試，消除多執行緒 flaky；邏輯不變。
- crates/oh-my-moda-cli/tests/auth_status.rs：新增整合測試（黑箱，獨立 HOME tempdir），驗證登入→credential 檔案 0600→status source=credential-store→登出兩次皆 exit 0→回到未登入，且斷言憑證值不出現在 status JSON。

驗收條件：
- cargo check --workspace --tests：EXIT=0
- cargo test --workspace --no-fail-fast：全部綠（含新增測試）
- scripts/py/module_lint.py：MODULE-LINT OK 211（無新違規；SHRINK 僅為既存檔案因上層合併）
- 端對端冒煙：status 未登入 loggedIn=false/method=none/source=none；登入成功後檔案 0600 且 status source=credential-store；--method oauth 報「第一階段僅支援 api-key」；logout x2 冪等且 exit 0；憑證值不出現在 stdout/stderr/status JSON。

PR 紀錄: handoff/SA-221-merge-platform.md

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #269 2f7704f8f6f070cc100cbb90f092691350fc864f（pr_merge.py）
