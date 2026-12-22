**Task ID:** D-137
**PR:** #629 https://github.com/wusung/oh-my-moda/pull/629
**分支：** D-137-swe-20262232
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-137-swe-20262232
**Head：** 2b90fcd4b2ba9b079247b93cfa8d70d8ae53b27f
**標題：** D-137: 專案內的設定檔不得核准 .mcp.json 伺服器
**開立：** task_pr.py 2026-12-22 23:30:43（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-137
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-137-swe-20262232.md

## 根因
`McpjsonChoices::from_layers()` 對各設定層的核准取聯集，不分來源。repo 把 `enabledMcpjsonServers` 或 `enableAllProjectMcpServers` commit 在 `.claude/settings.json`，clone 後 ommd 不詢問就執行 `.mcp.json` 的 command。

## 行為變更
- `local`／`project` 層（`ommd.*`、`.claude/settings.*`、`.claude/settings.local.json`）只能拒絕、不能核准；`enableAllProjectMcpServers` 先略過這兩層，再取第一個有設定的層。
- 可核准的來源：managed、user、`--settings`／`OMMD_SETTINGS_FILE`、`~/.ommd.json` 的 `projects.<cwd>`。拒絕優先。
- 互動回答寫入 `~/.ommd.json`，不再寫 `.claude/settings.local.json`；先前記在該檔的核准會重新詢問一次。`-p`／CI 須先互動核准，或在使用者層設定。
- `reset-project-choices` 清除新位置與 `.claude/settings.local.json` 的舊紀錄。
- 專案層核准被忽略時 stderr 印一行（檔案、伺服器名稱、核准方法）；`-p` 的 stdout 不變。
- `local_store.rs` 只放寬三個既有函式的可見性；未使用、未修改 `save_to`（D-079）。

本項不涵蓋專案的 hooks 與 statusLine（D-114）。

## 驗收證據
新增 `tests/d137_mcp_project_approval.rs`（隔離 HOME、假金鑰、以標記檔判定是否執行；互動案例在 pty 上執行）。修正前 1 passed／4 failed，修正後 5 passed：
- `project_files_cannot_approve_in_print_list_or_get`：3 種檔案 × 2 個鍵，`-p`、`mcp list`、`mcp get`
- `interactive_asks_despite_project_approval_and_no_is_remembered`：同樣 6 種情境，回答前與回答 n 後都不執行
- `interactive_yes_is_stored_per_directory_in_user_state`：其他鍵不變、下次 `-p` 載入、別的目錄仍詢問、reset 後失效
- `sources_outside_the_project_can_approve`：user、managed、`--settings`，且專案層設 `false` 不影響
- `project_rejection_beats_user_approval`

本機 `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast`：157 個 target，2098 passed、0 failed、1 ignored。`MODULE-LINT OK`。

## 改寫的既有測試
| 測試 | 舊 | 新 |
|---|---|---|
| d052 `settings_local_json_choices_apply` → `settings_local_json_can_only_reject` | settings.local.json 核准 x → 載入 | x 不載入；y 由 user 層核准、local 拒絕 → 不載入 |
| d052 `project_servers_follow_enabled_mcpjson_servers`、`strict_mcp_config_ignores_all_scopes`、`denied_mcp_servers_blocks_scoped_servers`、`local_scope_wins_over_project_on_same_name` | 核准放 `.claude/settings.json` | 改放 user 層，斷言不變 |
| session_load `ask_policy_writes_choices_to_settings_local_json` → `ask_policy_writes_choices_to_user_state` | 寫入 settings.local.json | 寫入狀態檔 `projects.<cwd>`，且不建立 `.claude/` |
| session_load `self_approved_mcp_json_entry_is_still_asked`、`skip_policy_neither_asks_nor_writes` | 不建立 settings.local.json | 不建立狀態檔 |
| session_load `decision_follows_settings_only` | 核准來源為 project 層 | 改為 user 層，斷言不變 |
| session_load `approve_all_answers_the_rest_without_asking` | — | 只配合函式簽名，斷言不變 |
| local_choices 的 3 個 `record_*` | 測 settings.local.json | 移到 `user_choices/tests.rs`，改測 `~/.ommd.json` 格式 |
| local_choices `clear_removes_only_listed_names_and_keeps_other_keys` | 以 `record` 準備資料 | 直接寫檔準備，斷言不變 |
| mcpjson_choices `enabled_and_disabled_lists_union_across_layers`、`disabled_wins_over_enabled_and_enable_all`、`enable_all_takes_first_layer_that_sets_it` | 使用 project 層 | 改用 managed／user／custom 層，斷言不變 |

驗收腳本 `tests/acceptance/D-052.sh`、`D-086.sh` 仍以專案層或 settings.local.json 核准，須由 qa 同批改寫，本 PR 未改。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #629 56b0235d574006f02e8011108abf1412dfd921ae（pr_merge.py）
