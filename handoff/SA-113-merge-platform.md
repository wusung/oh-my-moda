**Task ID:** SA-113
**PR:** #363 https://github.com/wusung/oh-my-moda/pull/363
**分支：** SA-113-swe-20261787
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-113-swe-20261787
**Head：** a08148bcdc303544fab79d470be33d03ab65ffd7
**標題：** SA-113 autocompact command (REQ-094)
**開立：** task_pr.py 2026-12-19 10:22:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-113：實作 /autocompact 自動壓縮視窗（REQ-094）

## 任務
- Task ID：SA-113
- 分支：SA-113-swe-20261787（任務分支，符合 task_pr.py `<TaskID>-…` 規則）
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-113-swe-20261787/oh-my-moda
- 基準：main（HEAD a08148bcd，兩筆提交）

## 修正與原因
REQ-094（Medium，M2，SA self-driven）：新增 `ommd autocompact [VALUE]` 子命令，顯示／設定自動壓縮視窗 `context.autoCompactWindow`，於下一次 compaction 生效。
- 新增 `crates/oh-my-moda-cli/src/commands/autocompact.rs`：run / run_with_path / show_window / set_window / effective_window / parse_window / write_settings_object，並 export `handle(input, agent)` 供互動模式 `/autocompact` 斜線命令即時寫入設定並更新 live agent。
- 新增 `crates/oh-my-moda-cli/src/commands/autocompact/tests.rs`：parse_window（auto/0/百分比/tokens/非法）、set_percent_writes_settings（寫入、不合法不變更、0 關閉、auto 移除鍵、顯示不寫檔）、show_window_default_when_no_settings。
- 修改 `crates/oh-my-moda-config/src/settings/context.rs`：新增 `autoCompactWindow` 欄位（與既有 `autocompact` 並存）。
- 修改 `commands/mod.rs`、`args.rs`、`dispatch.rs`：註冊子命令與分支（單行分支維持 run_command ≤ 100 行）。

本次重推（head a08148bcd）：修正 PR #363 review agent FAIL 指出的實作缺陷（AC-094-05）：
- `crates/oh-my-moda-config/src/autocompact_window.rs` 的 `read_settings_value` 與 `persist_window` 改讀寫 `context.autoCompactWindow`，與 `ContextSettings`（settings.rs:129、context.rs）及 CLI `set_window` 一致，使啟動解析 `resolve_startup` 能抓到 settings 裡的 `autoCompactWindow`，新 session 會以 settings 值生效。
- 同步修正 `read_and_persist_settings_value` 測試的 JSON 結構（`context.autoCompactWindow`）。

值格式：token 數（`100000`、`500k`）、百分比（`50%`，百分號必填）、`0` 關閉、`auto` 還原預設 50%。
生效順序：即時指令＞啟動 flag＞環境變數 `CLAUDE_CODE_AUTOCOMPACT_WINDOW`＞settings＞預設 50%。

## 驗收條件
- `cargo check --workspace --tests`：通過（僅既有警告，無錯誤）
- `cargo test --workspace --no-fail-fast`：全部通過，0 失敗
- `module_lint.py`：MODULE-LINT OK（dispatch.rs run_command ≤ 100 行）

## git log (main..HEAD)
a08148bcd SA-113: 修正 autocompact settings 讀寫路徑一致性（REQ-094）
d33aed5b3 SA-113: 實作 /autocompact 自動壓縮視窗（REQ-094）

不合併，僅開 PR 供審核。

**已合入：** PR #363 f3acf8e25c0ca4ae8670b4379892ccb4b5c0d372（pr_merge.py）

**已合入：** PR #363 f3acf8e25c0ca4ae8670b4379892ccb4b5c0d372（pr_merge.py）
