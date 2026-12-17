**Task ID:** SA-093
**PR:** #262 https://github.com/wusung/oh-my-moda/pull/262
**分支：** SA-093-swe-20261576
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20261576
**Head：** 4d03436ca57ec29857f020b430a0d41dc7b70df6
**標題：** SA-093: 實作 Sandbox 子命令
**開立：** task_pr.py 2026-12-17 10:11:42（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-093 Sandbox（REQ-073）實作完成，並提交至分支 SA-093-swe-20261576。

變更：
- 新增 crates/oh-my-moda-config/src/settings/sandbox.rs：sandbox 設定區段（enabled、filesystem allowWrite/denyWrite/denyRead、network proxy/allowedDomains、excludedCommands、failIfUnavailable、allowUnsandboxedCommands、certificateMasking），自 settings.rs 搬移並擴充，既有 settings.sandbox.filesystem.deny_read 路徑保持不變。
- settings.rs：mod sandbox（pub）+ pub use 重新匯出，移除舊 SandboxSettings/SandboxFilesystem 定義（檔案變小，未新增違規）。
- 新增 crates/oh-my-moda-cli/src/commands/sandbox.rs：ommd sandbox [--enable|--disable] 子命令，顯示沙箱狀態並支援會話內切換（FR-073-01／08），含 is_command_excluded、is_domain_allowed（*. 子網域）、is_write_allowed（denyWrite 優先）、mask_certificate（不洩漏真值、會話綁定）等純函式。
- 新增 commands/sandbox/tests.rs：上述純函式單元測試（7 測試）。
- args.rs／commands/mod.rs／app.rs：註冊 Sandbox 子命令與分派。

驗證（worktree oh-my-moda/）：
- cargo check --workspace --tests：EXIT=0
- cargo test --workspace --no-fail-fast：TEST_EXIT=0
- module_lint：LINT_EXIT=0，無新違規

commit 4d03436c（訊息含 SA-093）。
