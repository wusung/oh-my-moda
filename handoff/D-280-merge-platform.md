**Task ID:** D-280
**PR:** #909 https://github.com/wusung/oh-my-moda/pull/909
**分支：** D-280-swe-20262394
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-280-swe-20262394
**Head：** 328c197ca057a2605181c6936480f492c5922e21
**標題：** D-280: ommd 執行的外部程式不再收到金鑰
**開立：** task_pr.py 2026-12-28 01:32:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-280：ommd 執行的外部程式不再收到金鑰

## 變更摘要
新增 `crates/oh-my-moda-config/src/env/subprocess.rs` 的三個單一入口：
- `sensitive_command(program) -> Command`：建立命令後立即移除 `SENSITIVE_ENV_VARS`、依設定檔設定 `HOME`（D-145 行為保留）。
- `sensitive_tokio_command(program) -> tokio::process::Command`：tokio 版本，同樣先移除金鑰。
- `ommd_self_command(program) -> Command`：例外入口，**不**移除金鑰，僅用於再啟動 ommd 自己（daemon/respawn/attach），理由：背景工作階段、respawn、attach 需繼承 API 金鑰才能完成模型請求（Scope 2）。

所有啟動外部程式的產品程式碼均改用單一入口（hook、MCP、statusLine、shell、plugin install、health、repo_git、code_review/git、git_install、clipboard、sandbox/availability、sandbox/bwrap、ide、instance、app、browser、update、doctor/checks、proc_group、skills.rs:283）。

`GH_TOKEN`、`GITHUB_TOKEN`、`SSH_AUTH_SOCK`、`GIT_*`、credential helper 不變；`SENSITIVE_ENV_VARS` 內容不變（Scope 4、6）。D-114 未信任 repo 限制不放寬。

## --tmux 行為變更
`--tmux` 開啟的 shell 也不再收到金鑰，屬行為變更，已寫進 docs/usage.md 並列入本 PR 的 changelog 建議文字。

## CI 防護
`config/tests/it/d280_command_guard.rs` 掃描 `crates/*/src`（排除 `build.rs` 與 `tests/`），偵測產品程式碼直接呼叫 `Command::new` / `tokio::process::Command::new`；例外僅列定義處 subprocess.rs；另斷言 `ommd_self_command(` 僅可出現在 daemon.rs、respawn.rs、attach.rs。

## 文件
- docs/usage.md：v0.12.0 起外部程式不再繼承金鑰變數，列出例外，說明 --tmux 行為變更。
- docs/notes/swe/D-280.md：開發筆記（/home/ubuntu/Workspace/oh-my-moda-wt/D-280-swe-20262394/docs/notes/swe/D-280.md）。

## 測試結果
- `cargo check --workspace --tests`：通過
- `module_lint`：MODULE-LINT OK 1109
- `cargo test --workspace --no-fail-fast`：本單測試全部通過；4 項既有失敗（d089_thinking::always_thinking_setting_enables_default_budget_and_env_zero_disables、doctor::doctor_output_follows_format_rules、model::d106_default_retry::ac24_tls_certificate_failure_is_not_retried、model::d115_redirect_key_guard::model_lists_do_not_follow_cross_host_redirect）為 D-191 / model crate 既有問題，與本單無關，不修。

## Changelog 建議文字
- 安全：ommd 啟動的外部程式（git、gh、tmux、IDE、xdg-open、herdr、剪貼簿工具、bwrap、brew 等）不再繼承 OMMD_API_KEY、ANTHROPIC_API_KEY、ANTHROPIC_AUTH_TOKEN 等敏感環境變數（D-280）。
- 例外：再啟動 ommd 自己（daemon/respawn/attach）仍需金鑰，以 `ommd_self_command` 建立。
- 行為變更：`--tmux` 開啟的 shell 不再收到金鑰。
- 不變：GH_TOKEN、GITHUB_TOKEN、SSH_AUTH_SOCK、GIT_*、credential helper；D-114 未信任 repo 限制不放寬。

**已合入：** PR #909 e88564be6a726e6c3322bb5f1d9bf1311994b984（pr_merge.py）
