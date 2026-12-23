# REFAC-003：拆分 `settings.rs`（純搬移）

## 2026-12-24 swe-20262363

**切法**：`settings.rs` 1,285 行 → 305 行，只留 `mod`／`use`、`Settings` 結構與預設值、`load*` 進入點。其餘依行號搬到 `settings/` 下 11 個新檔。

| 檔案 | 內容 |
|---|---|
| `claude_env.rs` | `claude_settings_env`、`env_or_claude` |
| `fallback.rs` | `FallbackParse` 與 `fallbackModel`／`--fallback-model` 解析 |
| `from_file.rs` | `ParsedSettings`、`from_file`、`from_obj`、工具清單解析、`sanitize_parse_error` |
| `hooks_settings.rs` | `HooksSettings`、`HookMatcher` |
| `inspect.rs` | 候選路徑、`inspect_permission_rules` |
| `keybindings_settings.rs` | `KeybindingsSettings` |
| `merge.rs` | `merge_and_validate` |
| `model_settings.rs` | `DEFAULT_MODEL_ENDPOINT`、`ModelSettings`、`resolve_model_alias`、`Settings` 的模型判定方法 |
| `permissions_settings.rs` | `PermissionsSettings` |
| `policy_layers.rs` | `PolicyRaw` 與各個 `resolve_*` |
| `report.rs` | `SettingsSource`、`SettingsReport`、已印警告的紀錄 |

**與交接單建議的差異**：多出 `claude_env.rs`、`keybindings_settings.rs`、`merge.rs`，模型判定方法併入 `model_settings.rs`。只照建議的 8 個檔切，`settings.rs` 會留下環境變數查找、合併與模型判定，不符合「只留結構與 `load*`」的目標。

**教訓**：
- `impl` 區塊拆到兩個檔時，每個新檔必然多出 `impl Settings {` 與 `}` 兩行；逐行核對要把這類外殼列為已知差異。
- 測試以 `use super::*` 取得父模組的私有 `use`。搬走程式後，只剩測試使用的匯入改為 `#[cfg(test)] use`，不必改測試。
- 切檔腳本以「行號＋首行文字」核對，main 改動來源檔時會中止，不會切錯位置。
