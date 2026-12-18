**Task ID:** SA-098
**PR:** #360 https://github.com/wusung/oh-my-moda/pull/360
**分支：** SA-098-swe-20261780
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261780
**Head：** 92ae5f99ee1d20538a901d180af43347a15d1675
**標題：** SA-098 Keybindings (REQ-078)
**開立：** task_pr.py 2026-12-19 06:55:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## Task
- Task ID：SA-098
- 分支：SA-098-swe-20261780（從最新 main 76d815ef3 重開；舊分支 PR #277 已關閉）
- worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261780
- 需求：docs/requirements/sa/REQ-078-keybindings.md

## 本次修正與原因
main 已有 PR #313 的 keybindings 資料模型與 `ommd keybindings`。本 PR 只補 REQ-078 缺口，每個新功能一個檔，放在 `oh-my-moda-config::settings::keybindings`：

| 檔案 | 內容 | 對應 |
|---|---|---|
| `keybindings/actions.rs` | 已知 context（補 `PermissionPrompt`）與 action 目錄；未知 action 略過並警告、保留預設 | FR-078-03／06 |
| `keybindings/defaults.rs` | Claude Code 預設綁定表；`EffectiveBindings` = 預設 − 使用者 `null` + 使用者覆寫；O(1) 查表與 chord 前綴索引 | FR-078-04、NFR-078-01／03 |
| `keybindings/keys.rs` | 按鍵正規化（修飾鍵固定順序、`esc`／`return` 別名）、保留鍵（含 chord 任一段）、tmux／screen／SIGTSTP 衝突提示 | FR-078-05 |
| `keybindings/resolver.rs` | `KeyResolver`：保留鍵優先、chord 3 秒逾時取消並提示、文字欄位可列印字元優先、chord 第二擊仍觸發 | FR-078-07／08 |
| `keybindings/reload.rs` | mtime＋大小輪詢熱載入；檔案損壞退回預設並警告 | FR-078-06、NFR-078-02 |
| `keybindings/file.rs` | 建檔範本與逐條驗證報告，`ommd keybindings` 與互動模式 `/keybindings` 共用 | FR-078-02、AC-078-04 |

其他改動：`slash_commands.rs` 新增 `/keybindings` 分派一行與 help 一行；CLI `commands/keybindings.rs` 改為只呼叫 library。

### 與前一輪行為不同之處（依官方文件 https://code.claude.com/docs/en/keybindings 修正）
- `meta`：前一輪改成對應 `cmd`。官方文件寫 `alt`、`opt`、`option`、`meta` 都是 Alt，所以改回 `alt`；`cmd` 只含 `cmd`、`command`、`super`、`win`。依 AGENTS.md「對標 Claude Code」原則處理。
- `ctrl+ k`：前一輪去掉空白後當成 `ctrl+k`。官方行為是讀成 `ctrl+` 加 `k` 的 chord，永遠不會觸發，所以改為略過並警告（AC-078-06「解析為 chord 並警告」）。
- `null`：前一輪只記警告，沒有存下來，無法解除預設綁定。現在存入 `ValidationReport.unbound`，合併有效綁定時移除該預設。

## 未做項目與原因
- 互動模式按鍵觸發（AC-078-01／02／03／07 的實機按鍵）：ommd 互動模式目前逐行讀 stdin，沒有 raw-mode 按鍵迴圈，無處掛 `KeyResolver`。本 PR 交付可直接接上的 library（`KeybindingsWatcher::poll` 加 `KeyResolver::feed`／`tick`／`take_notice`），各 AC 的行為以單元測試驗證。實際接進 UI 需要另開 raw-mode TUI 輸入的需求。
- 以 `--debug` 在啟動時印出警告：ommd 沒有 `--debug` 旗標（屬其他 CLI 旗標需求）。現在用 `/keybindings` 或 `ommd keybindings` 查看逐條警告（AC-078-04 寫「啟動或 /keybindings」二擇一）。
- 與 vim 模式共同測試（REQ-077 相依）：vim 模式也沒有按鍵層可以對接，等 UI 接上 resolver 後再測。
- 開放問題：熱載入採 mtime 輪詢（只看單一檔案，開銷固定）；只支援使用者層 `~/.claude/keybindings.json`，不支援專案層，與官方一致。

## 驗證
- `cargo check --workspace --tests`：exit 0
- `cargo test --workspace --no-fail-fast`：exit 0，加總 1077 passed、0 failed；最後一行 `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`
- keybindings 測試 36 項全過（`cargo test -p oh-my-moda-config keybindings`）
- `python3 -I scripts/py/module_lint.py --base $(git merge-base main HEAD)`：`MODULE-LINT OK 283`

## 驗收條件對照（單元測試）
- AC-078-01：`resolver/tests.rs::custom_binding_fires_without_restart_ac_078_01`，熱載入見 `reload/tests.rs::poll_reports_initial_change_and_removal`
- AC-078-02：`null_unbinds_default_ac_078_02`、`test_effective_user_overrides_and_null_unbinds`
- AC-078-03：`chord_within_timeout_fires_ac_078_03`、`chord_after_timeout_cancelled_with_notice_ac_078_03`
- AC-078-04：`reserved_key_stays_reserved_ac_078_04`、`test_report_creates_file_then_reports_reserved`
- AC-078-05：`test_unknown_context_skips_block`
- AC-078-06：`test_modifier_typo_ignored`、`test_ctrl_space_k_parsed_as_chord`
- AC-078-07：`text_field_takes_printable_keys_ac_078_07`

## Commits
```
92ae5f99e SA-098: 補齊 Keybindings（REQ-078）：action 目錄、預設合併與 null 解除、chord 解析器、熱載入、/keybindings
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)
