**Task ID:** SA-273
**PR:** #431 https://github.com/wusung/oh-my-moda/pull/431
**分支：** SA-273-swe-20261893
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-273-swe-20261893
**Head：** 19551e72d3c92165785c457955d3a9ed0df40e6f
**標題：** Redo 導向後停用來源外掛並只讀受管理層 pluginRedirects
**開立：** task_pr.py 2026-12-20 04:24:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-273（Redo：驗收失敗退回）
**Branch:** SA-273-swe-20261893
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-273-swe-20261893
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-273-swe-20261893.md
**REQ:** docs/requirements/sa/REQ-267-plugin-redirects-managed-setting.md；驗收檔 docs/acceptance/SA-273.md

## Commits（main..HEAD）
```
19551e72d SA-273: Redo 導向後停用來源外掛並只讀受管理層 pluginRedirects
```

## 逐條對應退回原因
| 驗收 # | 退回原文 | 修正 |
|---|---|---|
| #1b | 「來源外掛 legacy-plugin 仍在 registry 且 enabled=true」 | `state.rs` `apply_plugin_redirects`：導向後來源 `enabled=false`、新增 `redirected_to` 記錄目標（保留該筆、不刪除，可回復）。已導向且仍停用的來源不重複套用，避免重跑把副本改成停用；使用者手動重新啟用來源時，下次再導向。 |
| #5（PM 計入） | 「使用者層 ommd.json 的 pluginRedirects 亦生效」 | `settings.rs` `merge_and_validate`：`pluginRedirects` 只取 managed 層，移除 file 層後備（FR-267-01）。 |

`InstalledPlugin` 新欄位 `redirected_to` 為 `#[serde(default, skip_serializing_if = "Option::is_none")]`，既有 registry.json 相容。

## 補測
- `apply_plugin_redirects_inherits_enabled_and_options`：改斷言來源停用＋`redirected_to`，只有副本啟用（#1b）
- `apply_plugin_redirects_is_idempotent_and_keeps_target_enabled`、`apply_plugin_redirects_reenabled_source_is_moved_again`
- `plugin_redirects_ignored_when_only_user_layer_sets_it`（#5）、`plugin_redirects_managed_layer_wins_and_user_layer_dropped`

## 未做（PM 判定不計入本輪）
- #1a 副本 version 空、未從市集實際安裝：PM 裁決另由 SA 開新 REQ。
- #2a 機密／非機密選項區分：registry 無機密選項概念，PM 裁決不擋本單。

## 本機驗證
- `cargo check --workspace --tests`：Finished（exit 0）
- `cargo test --workspace --no-fail-fast`：76 個 target `test result: ok`；2 個 target 失敗，皆與本改動無關（本分支未改 agent crate、未改 TTY）：
  - `oh-my-moda-agent --lib` `tool::todo::tests::create_then_list_returns_pending_item`：測試以 `env::set_var` 設 `OMMD_SESSIONS_DIR`，並行競態；`--test-threads=1` 重跑 `test result: ok. 6 passed`
  - `oh-my-moda-cli --test d018_input_echo`（PTY）：全量並行負載下逾時；單跑 `test result: ok. 4 passed`
- 本單相關：`plugin::state` 5 passed、`plugin_redirects` 5 passed
- `scripts/py/module_lint.py`：`MODULE-LINT OK 333`

## 驗收條件
- AC-267-01：設定 managed `pluginRedirects` 後，副本出現且來源外掛 `enabled=false`；`plugin list` 只見副本為 enabled。
- AC-267-02：副本保留來源啟用狀態與 options；副本已存在時覆寫不重複。
- FR-267-01：只有使用者／專案層設 `pluginRedirects`（無 managed）時 registry 不變。
- NFR-267-01：未列入的外掛不受影響。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #431 73406f62c411c92bef796d11576422ef6647efa6（pr_merge.py）
