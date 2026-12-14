**Task ID:** SA-221
**PR:** #141 https://github.com/wusung/oh-my-moda/pull/141
**分支：** SA-221-swe-20261352
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352
**Head：** 099887f0d4575510bc47ca91b44c1329483526bf
**標題：** 實作 ommd auth login/logout/status 子命令（REQ-221 M0-M2）
**開立：** task_pr.py 2026-12-15 04:06:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-221
**分支:** SA-221-swe-20261352
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-swe-20261352.md

## 改動與原因
實作 REQ-221 第一階段（M0-M2）：`ommd auth login|logout|status` 子命令與憑證庫。

- `crates/oh-my-moda-agent/src/auth/`：`Credential`（provider/method/account/expires_at/created_at/value，`value` 為秘密且 `Debug` 遮蔽）、`CredentialView`（非秘密視圖）、`AuthSource`（logged_in/method/source_str 供 `auth status`）、`AuthManager`（list/upsert/remove_provider/remove_all/resolve_auth_source/active_provider）、`JsonCredentialStore`（原子寫入 tmp+rename，檔 0600／目錄 0700，FR-221-09／NFR-221-02）。
- `crates/oh-my-moda-cli/src/commands/auth/`：`login.rs`（TTY 非回顯／非 TTY 讀 stdin 一行，不接受 argv 傳金鑰，FR-221-02；oauth/device 暫拒）、`logout.rs`（未給 --provider 刪全部，冪等，FR-221-05）、`status.rs`（預設 JSON 含 loggedIn/activeProvider/method/source/credentials，不發網路請求，NFR-221-04）、`mod.rs`（登記 AuthCommands 與 run() 分派）。
- `crates/oh-my-moda-cli/src/args.rs`、`app.rs`、`commands/mod.rs`：登記 `Commands::Auth` 與 `auth` 子命令模組，分派至 `commands::auth::run`。

## 驗收
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`：通過（d018 PTY echo 兩案為環境先前既失敗，與本改動無關）
- `scripts/py/module_lint.py`：MODULE-LINT OK

NFR-221-01：金鑰值不出現在 stdout/stderr/日誌/錯誤/panic/`auth status`。NFR-221-02：憑證檔 0600、目錄 0700。

第二階段 M3-M6（OAuth／裝置碼）需 provider 轉接，不在本範圍，由 PM 決定是否立案。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
