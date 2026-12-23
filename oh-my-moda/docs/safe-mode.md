# Safe Mode（`--safe-mode`）

規格：`docs/requirements/sa/REQ-051-safe-mode.md`。使用說明：repo 根目錄 `docs/usage.md`「safe mode 停用與保留的設定」。

safe mode 停用自訂項目，用來判斷問題是否由自訂項目造成。managed 政策、權限規則與一般設定照常生效，不能用它繞過限制。

## 實作

- 與一般模式共用同一條設定載入流程（`Settings::load_with_report`）。各層解析前，由 `crates/oh-my-moda-config/src/settings/safe_mode.rs` 移除停用的鍵。新增自訂類設定時，在該檔加上對應的鍵。
- 外掛、狀態列重讀、`cleanupPeriodDays` 清理由各自的入口判斷 `safe_mode`。
- 啟動提示在 `crates/oh-my-moda-cli/src/setup/safe_mode_notice.rs`，改動停用範圍時須同步。
- managed 檔位置由 `crates/oh-my-moda-config/src/managed_path.rs` 決定，兩種模式相同。

## 停用的設定鍵

| 鍵 | 使用者、專案、local、`--settings` | managed |
|---|---|---|
| `hooks`、`statusLine` | 停用 | 保留 |
| `disableAllHooks`、`allowManagedHooksOnly`（v0.11.0 起，尚未出版） | `disableAllHooks` 照計，只影響 `/goal`；`allowManagedHooksOnly` 沒有作用 | 保留 |
| `skills`、`keybindings`、自訂的 `outputStyle` | 停用 | 停用 |
| `permissions.allow`、`allowedTools` | 專案與 local 停用並警告，其餘保留 | 保留 |
| 其他 | 保留 | 保留 |

專案層的 allow 一律停用，是因為設定載入目前沒有資料夾信任判定（D-113）。

## 測試

- 端到端：`crates/oh-my-moda-cli/tests/d174_safe_mode_policy.rs`、`tests/safe_mode.rs`
- 單元：`settings/safe_mode/tests.rs`、`settings/managed_file_tests.rs`、`managed_path/tests.rs`
