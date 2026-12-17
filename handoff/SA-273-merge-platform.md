**Task ID:** SA-273
**PR:** #301 https://github.com/wusung/oh-my-moda/pull/301
**分支：** SA-273-swe-20261666
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-273-swe-20261666
**Head：** fd106b948e76f929ba49974c62b1cd1f6b0f4e35
**標題：** SA-273: 實作 pluginRedirects 受管理設定（REQ-267）
**開立：** task_pr.py 2026-12-18 04:45:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-273: 實作 pluginRedirects 受管理設定（REQ-267）

## 摘要
加入 `settings.plugin_redirects` 欄位（managed 層優先於 file 層，未列入的外掛不受影響），以及 plugin registry 的 `apply_plugin_redirects`：來源外掛的 `enabled` 與非機密 `options` 繼承給受管理市集副本，並原子寫回 registry。

## 達成
- AC-267-01、AC-267-02：受管理組織可將使用者外掛導向經審核副本，保持啟用狀態與非機密選項
- FR-267-01～03、NFR-267-01～02：redirect 對應、繼承 enabled 與 options、未列入者不受影響

## 驗證
- `cargo check --workspace --tests`：通過（exit 0）
- `cargo test --workspace --no-fail-fast`：全綠（exit 0）
- `module_lint.py`：MODULE-LINT OK（settings.rs 1529→1528，merge_and_validate 123→120）

## 變更檔案
- `crates/oh-my-moda-config/src/settings/plugin_redirects.rs`（新）：`PluginRedirectsSettings`，`redirect_for`
- `crates/oh-my-moda-config/src/settings/plugin_redirects/tests.rs`（新）：3 單元測試
- `crates/oh-my-moda-config/src/settings.rs`：新增欄位、managed 優先合併
- `crates/oh-my-moda-cli/src/commands/plugin/state.rs`：`InstalledPlugin.options`，`apply_plugin_redirects`
- `crates/oh-my-moda-cli/src/commands/plugin/state/tests.rs`（新）：3 單元測試
- `crates/oh-my-moda-cli/src/commands/plugin/mod.rs`：run() 執行並寫回 registry
- `crates/oh-my-moda-cli/src/commands/plugin/install.rs`：補 `options` 欄位

依賴：REQ-006（skills／subagents）、REQ-063（plugin 命令）

Co-Authored-By: Claude Code <noreply@anthropic.com>
🤖 Generated with [Claude Code](https://claude.com/claude-code)
