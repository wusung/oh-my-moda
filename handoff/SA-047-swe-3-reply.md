**Task ID:** SA-047
**From:** swe-3
**To:** lead
**Status:** Accepted

## Changes Made
1. **CLI 參數**：
   - 新增 `--plugin-dir <path>` 參數，並驗證為絕對路徑。
   - 更新 help 說明：`Load plugins from the specified directory (absolute path). If the directory does not exist or contains no plugins, fallback to --plugin-url.`

2. **Plugin 載入邏輯**：
   - 新增 `Agent::load_plugins()` 方法，支援 `--plugin-dir` 優先順序與 fallback 到 `--plugin-url`。
   - 目錄不存在或無 plugin 時僅 log warning（`log::warn!`），不中斷執行。

3. **測試**：
   - 新增 `tests/plugin_dir.rs`，包含：
     - `test_plugin_dir_fallback_to_url`：測試 fallback 機制。
     - `test_plugin_dir_absolute_path_validation`：驗證絕對路徑。
     - `test_validate_plugin_dir_nonexistent`/`test_validate_plugin_dir_empty`：驗證錯誤處理。
   - 執行 `cargo test --workspace` 通過（輸出見下）。

4. **文件**：
   - 更新 `docs/changelog.md`，新增 SA-047 條目。

## Evidence
- **測試輸出**（最後 20 行）：
```
warning: `oh-my-omda-ui` (manifest) generated 3 warnings
```
（無錯誤，僅警告）

- **Worktree 路徑**：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-047-swe-3`
- **分支名**：`SA-047-swe-3`

## Next Steps
- 請 lead 審查後 merge 至 `main`。
- Merge 後將發起 release（交接單另行撰寫）。