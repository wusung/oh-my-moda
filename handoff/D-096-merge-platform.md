**Task ID:** D-096
**PR:** #527 https://github.com/wusung/oh-my-moda/pull/527
**分支：** D-096-swe-20262049
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-096-swe-20262049
**Head：** 782350a9422a780315f703a145a599a265852e52
**標題：** D-096: settings 各層逐鍵深合併（user→project→local→CLI→managed）
**開立：** task_pr.py 2026-12-20 22:45:11（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-096
**分支：** D-096-swe-20262049
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-096-swe-20262049

## 本次修正（swe-20262055，2026-12-20）

- 退回原因：PR #527 與 main 衝突（/home/ubuntu/Workspace/oh-my-moda/handoff/D-096-verify-fail.md）。
- 處置：`git merge main`（不 rebase）。衝突只在 `scripts/module-baseline.json` 的 `settings.rs` 行數（本分支 1414、main 1447，main 端來自 SA-043 #502）；`settings.rs` 自動合併（SA-043 改 PermissionsSettings 欄位與 PermissionPrompts 搬出，與本任務區段不重疊）。
- 以 `module_lint.py --write-baseline` 依合併後實測下修：settings.rs 1371；`load_with_report` 仍移出 fn 基準。`git diff main -- scripts/module-baseline.json` 只有這兩項。
- `python3 -I scripts/py/module_lint.py`：`MODULE-LINT OK 465`。
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：passed=1774、failed=5，皆為 `d060_max_tokens`（cli 3：a_cli_default_is_32000、b_cli_claude_code_max_output_tokens、d_cli_flag_wins_over_both_env_vars；model 2：f_moda_default_is_32000、f_moda_claude_code_max_output_tokens_used），訊息為「no model configured」，與上一輪在 main 乾淨副本重現的既有缺陷相同，非本任務範圍。
- 退回檔無「屬其他任務」條件，無未做項目。

```
782350a94 D-096: 合併 main 解 module-baseline.json 衝突（settings.rs 依合併後實測 1371 下修）
450267c0e D-096: settings 各層逐鍵深合併（user→project→local→CLI→managed）
```

## 改動摘要

- `load_with_report` 原本「第一個可讀檔勝出」（`break`），改為呼叫新模組 `crates/oh-my-moda-config/src/settings/layer_merge.rs`：
  - 層級低→高：`~/.claude/settings.*` → `~/.ommd/settings.*` → `./.claude/settings.*` → `./ommd.*` → `./.claude/settings.local.json`（新 `local` 層）→ `OMMD_SETTINGS_FILE`／`--settings`；managed 最高，仍由 `merge_and_validate` 依現行 managed-only 鍵與權限分層處理。
  - 每層各自分段解析（沿用 section fallback），依 failures 剔除該層壞欄位後才合併；整檔語法錯誤 → fail-closed、略過該層，其餘層照常合併。
  - 深合併：物件遞迴、純量高層覆蓋、陣列串接去重（permissions.allow/deny/ask、hooks 各事件清單、additionalDirectories…）；`fallbackModel` 依 FR-174-04 整體取代。
  - `file_layer`＝合併後的非 managed 層（layer 標籤＝最高已載入層）；`SettingsReport.sources` 列出所有實際載入的層。
- `candidate_settings_paths` 維持高→低順序（hooks_gate／denied_mcp／mcp_events／mcpjson_choices 依此取第一個命中）；`settings.local.json` 標為 `local`，受 `OMMD_SETTING_SOURCES` 的 `local` 控制。
- `inspect_permission_rules`（`/permissions`）改列出所有層。
- `from_file` 拆為 `layer_merge::read_obj` ＋ `Settings::from_obj`。
- safe mode 維持現行規則（不讀任何設定檔，project／local 自然不載入）。
- 未動 `mcpjson_choices.rs`。
- settings.rs 1490 → 1414 行；`load_with_report` 移出 baseline；`scripts/module-baseline.json` 下修。

## 測試結果

- 新增 `settings/layer_merge/tests.rs` 9 項：user model＋project 只有 mcpEventSubscriptions → model 保留；permissions.allow 聯集；user<project<local<CLI 純量優先序；managed 最高（tools、deny 排序）；壞欄位不影響其他層；整檔損毀 fail-closed 但其他層仍合併；safe mode 不載入任何層；deep_merge／fallbackModel 取代。
- `cargo check --workspace --tests`：通過。
- `cargo test -p oh-my-moda-config --lib`：`test result: ok. 321 passed; 0 failed`。
- `cargo test --workspace --no-fail-fast`：passed=1752、failed=7，皆非本改動：
  - `d060_max_tokens`（cli 3、model 2）：在 main 714f52654 乾淨副本重跑同樣失敗（既有缺陷：ModaModel／CLI 測試未設 model）。
  - `sa201_non_bracketed_paste_5_lines_submitted_once`：本分支單跑一次 4/4 通過、一次失敗，PTY 時序不穩。
  - `plugin::install::tests::install_command_exit_zero_no_stderr_both_false`：本分支單跑兩次皆通過，全區平行負載下不穩。
- `python3 -I scripts/py/module_lint.py`：`MODULE-LINT OK 460`。

## 影響評估（`rg -l "settings.json" crates/*/tests tests/acceptance`）

### Rust 測試（22 檔）：全部仍成立
- 單層＋暫存 HOME（不受影響）：d058_permission_mode_names、permission_gate、auto_mode_settings、session_retention、common/mod.rs、sa221_auth_request_path、sa096_statusline、boot3_hooks、sa101_insights_copies、d064_default_model、sa118_interrupt、d052_mcp_session_load、permissions_rules、d056_interactive_model、sa124_denied_mcp_servers、import、d043_insights_cache、sa013_tool_allowlist、session_retention_startup、sa133_unchecked_action、permissions_noninteractive。
- 多層：`sa184_ommd_naming.rs` 的 `ommd_settings_file_preferred_over_claude_settings`、`ommd_settings_file_env_wins_over_user_files` 各層設定同三個純量，高層覆蓋後結果不變，全區測試已通過（第 8–9、298 行註解仍寫舊的「優先」措辭）。

### 驗收腳本（交 qa，本 PR 未修改）
- 確認仍成立：BOOT-3、D-009、D-021、D-033、D-035、D-038、D-039、D-043、D-044、D-048、D-050、D-051、D-052、D-056、D-057、D-058、D-059、D-060、D-063、D-064、D-066、D-076、REBRAND-oh-my-jet-1、SA-011、SA-016、SA-039、SA-065、SA-067、SA-073、SA-074、SA-076、SA-078、SA-079、SA-096、SA-097、SA-110、SA-113、SA-117、SA-124（AC-115-04 需要 project 存在時仍讀 user 層，與新語意一致）、SA-133、SA-203、SA-209、SA-221、SA-253、SA-254、SA-261、SA-267、SA-273。
- **可能受影響（未隔離 HOME，真實 `~/.ommd`／`~/.claude` 或 `$SB` 殘留檔現在會合併進來）**，請 qa 評估是否改為暫存 HOME：
  - SA-087：L9 只設 OMMD_SETTINGS_FILE；AC-067-01/02（L14–40）比對 auto-mode config 等於 defaults，若其他層有 autoMode 會串接。
  - SA-088（低）：HOME=$SB=cwd，`$SB/.claude/settings.json` 與 `$SB/.ommd/settings.json` 合併（L59–74）。
  - SA-095：L67 寫 settings.local.json；`$SB/.claude/settings.json` 可能是 SA-204 殘留 `{"tools":["Read"]}`，現在會合併，影響 AC-05（L127–130）。
  - SA-153：真實 HOME＋OMD_SETTINGS_FILE；AC-153-07（L128–131）、AC-153-09（L148+）原依賴單檔遮蔽真實 home 與 SA-204 殘留檔。
  - SA-172：`HOME=/home/ubuntu`＋OMD_SETTINGS_FILE（L40–42、L150、L170）；真實 home 的 additionalDirectories／allow／mode 會合併。
  - SA-204（低）：真實 HOME；L73 寫 `tools:["Read"]` 並斷言只剩 read（L74–84），home 層若有 tools 陣列會串接；且此檔殘留影響其他 $SB 腳本。
  - SA-245（低）：`HOME=/home/ubuntu`（L11），有明確 `--model`。
  - SA-272：未隔離 HOME，只寫專案檔（L11、L15）；真實 home 的 permissions 會合併，影響 L24–38「無規則／只有 RULE」檢查。

## 範圍外事項（交 lead）
- managed 層的一般純量（如 `model.name`）在 file 層存在時仍不覆蓋（`merge_and_validate` 現行行為，本單依「維持現行 managed 分層」未改）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
