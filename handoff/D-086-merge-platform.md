**Task ID:** D-086
**PR:** #525 https://github.com/wusung/oh-my-moda/pull/525
**分支：** D-086-swe-20262047
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-086-swe-20262047
**Head：** 958928d305c91bb77cc598f991bb700df86a860c
**標題：** D-086: .mcp.json 不再自帶核准（安全）
**開立：** task_pr.py 2026-12-20 19:50:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題
專案 `.mcp.json`（進版控）條目上的 `"approved": true` 被 `project_decision` 視為核准；惡意 repo 只要 commit 這種 `.mcp.json`，ommd 啟動即載入並執行其 stdio command。`ommd mcp list`／`get` 也依此旗標對未經同意的伺服器跑健康檢查。

## 風險
High（安全）。clone 不受信任的 repo 後執行 ommd 即可觸發任意指令。

## 做法（對齊 Claude Code）
1. `session_load.rs` `project_decision` 只看 `McpjsonChoices`（disabled > enableAll／enabled），不讀 `.mcp.json` 的 `approved`／`rejected`；舊旗標一律忽略＝未核准、會重新詢問。
2. 互動回答寫進 `<cwd>/.claude/settings.local.json`：Approve／ApproveAll → `enabledMcpjsonServers`，Reject → `disabledMcpjsonServers`（同名從另一清單移除）；只改這兩鍵、保留其他鍵，暫存檔＋rename；檔案不存在則建立；檔案不是 JSON 物件時報錯不覆寫。新檔 `session_load/local_choices.rs`。
3. 讀取層：`candidate_settings_paths()` 已含 `.claude/settings.local.json`（project 層、在 `.claude/settings.json` 前），`McpjsonChoices::load` 不需改；未改 `candidate_settings_paths()`（D-096 範圍）。
4. `reset-project-choices` 改清 settings.local.json 兩清單中 `.mcp.json` 列出的名稱，不再寫 `.mcp.json`。
5. project scope 寫 `.mcp.json` 改用專用序列化（新檔 `config/project_file.rs`）：只輸出 type、command、args、env、url、headers，省略 null／空值；不輸出 approved／rejected／scope。`client_id`／`callback_port` 有值才輸出（沿用既有欄位，避免 `--client-id` 設定遺失）。讀取仍容忍舊欄位。local／user scope 格式不變。
6. `config::list_all` 對 project 伺服器的 `approved` 改由設定層判定（`ommd mcp list`／`get` 不再對自帶核准的條目跑健康檢查）。
7. `-p` 行為不變：未核准不載入、不詢問、stderr 一行提示。

## 改動檔
- 新增：`crates/oh-my-moda-cli/src/commands/mcp/session_load/local_choices.rs`、`session_load/local_choices/tests.rs`、`config/project_file.rs`
- 修改：`mcp/session_load.rs`、`mcp/reset_project_choices.rs`、`mcp/config.rs`
- 測試：`mcp/session_load/tests.rs`、`mcp/tests.rs`、`tests/d052_mcp_session_load.rs`、`tests/d053_mcp_scope.rs`
- `add.rs`、`add_json.rs` 未改：其 `approved: true` 對 project scope 不再寫出，local／user scope 照舊。

## 改動的既有測試（依賴舊行為）與理由
- `session_load/tests.rs::decision_follows_settings_then_stored_choice` → 改名 `decision_follows_settings_only`：移除「條目 approved／rejected 決定結果」的斷言，加 disabled（project 層）優先於 enabled（user 層）。
- `session_load/tests.rs::ask_policy_writes_choices_back_to_mcp_json` → 改名 `ask_policy_writes_choices_to_settings_local_json`：選擇改寫 settings.local.json，並斷言 `.mcp.json` 位元組不變、其他鍵保留。
- `session_load/tests.rs::skip_policy_neither_asks_nor_writes`：加斷言不建立 settings.local.json。
- `mcp/tests.rs::reset_project_choices_clears_approval`：改驗 settings.local.json 只清 `.mcp.json` 列出的名稱、其他鍵保留。
- `tests/d053_mcp_scope.rs::d_reset_project_choices_keeps_local_server`：原斷言 `.mcp.json` 的 `approved == false`，改為 `.mcp.json` 不變、settings.local.json 清掉 `prj` 保留 `loc` 與其他鍵。
- `tests/d052_mcp_session_load.rs::project_servers_follow_enabled_mcpjson_servers`：加斷言 `-p` 不建立 settings.local.json。

## 新測試
- AC1：`tests/d052_mcp_session_load.rs::self_approved_mcp_json_is_not_loaded_in_print_session`（`-p`：未載入、未 spawn、首個請求 tools 不含該 server、stderr 有提示）；`session_load/tests.rs::self_approved_mcp_json_entry_is_still_asked`（互動：會詢問、未回答不載入）
- AC2：`tests/d052_mcp_session_load.rs::settings_local_json_choices_apply`（settings.local.json enabled 載入；settings.local.json disabled 優先於 settings.json enabled）；`decision_follows_settings_only`
- AC3：`ask_policy_writes_choices_to_settings_local_json`
- AC4：`tests/d053_mcp_scope.rs::d086_project_scope_entries_have_only_claude_code_keys`（add stdio／http、add-json 帶 approved+scope → 條目只含 CC 鍵）
- AC5：`d_reset_project_choices_keeps_local_server`、`reset_project_choices_clears_approval`、`local_choices/tests.rs::clear_removes_only_listed_names_and_keeps_other_keys`
- 其他：`local_choices/tests.rs::record_creates_file_with_both_lists`、`record_keeps_other_keys_dedups_and_moves_between_lists`、`record_refuses_to_overwrite_non_object`

## cargo 結果
- `cargo check --workspace --tests`：`Finished dev profile`，無錯誤。
- `cargo test --workspace --no-fail-fast`：MCP 相關全過（d052 7/7、d053 9/9、bin `mcp::` 43/43）。失敗項皆與本改動無關：
  - `oh-my-moda-cli/tests/d060_max_tokens.rs`（3 項）、`oh-my-moda-model/tests/d060_max_tokens.rs`（2 項）：在 main 1494684bc 的暫時 worktree 同樣失敗（`no model configured ... missing "data" array`），既有問題。
  - `d018_input_echo`、`sa202_interactive_tools`、`plugin::install::tests::install_command_timed_out_sets_command_failed`：全量並行時 timeout；單獨重跑通過（d018 兩輪中一輪 4/4 通過、一輪 timeout），屬 pty／計時型 flaky。
  - CI 為最終判定。

## module_lint
`MODULE-LINT OK 459`（另有 `SHRINK settings.rs 1496 -> 1490` 非本單改動，未動 baseline）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #525 51ecc48f7afd016ab2bc745be826d91f64b241ec（pr_merge.py）
