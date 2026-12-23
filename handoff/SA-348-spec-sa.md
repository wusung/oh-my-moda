**Task ID:** SA-348（規格：執行外掛附的 hook）
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**Priority:** High，不擋 v0.11.0。實作等 D-196 合入，條文可先寫。
**Background:** lead 轉報 D-201 的 swe 查證：ommd 不執行外掛附的 hook，連 `PreToolUse` 也不會。PM 已實測（隔離 HOME、本機 stub、假金鑰，`-p` bypassPermissions，探針 `/home/ubuntu/Workspace/ommd-sandbox/pa/plhook.py`）。外掛含一個技能與一個以 exit 2 擋下 Bash 的 `PreToolUse` hook，命令使用 `${CLAUDE_PLUGIN_ROOT}`：

| 執行檔 | 載入方式 | 技能 | hook | 命令 |
|---|---|---|---|---|
| main（SA-314 分支建置） | `--plugin-dir`（`hooks/hooks.json`、manifest 的 `hooks` 各一次）、`plugin install` | 已載入 | **沒有執行** | 執行了 |
| CC 2.1.357 | `--plugin-dir`，兩種寫法 | 已載入 | 執行 | 被擋下 |
| v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.6 | 同上 | 外掛無法載入（D-131，標準技能目錄） | 無法判定 | 無法判定 |

REQ-309、REQ-167、REQ-021、REQ-051 都假設外掛 hook 會執行，但沒有條文規定如何載入與執行，backlog 也沒有任務。

**Scope（新 REQ-311，或併入你認為合適的 REQ）：**
1. **來源：** `hooks/hooks.json`、manifest 的 `hooks`（物件、路徑、陣列）、兩者並存時的合併；`--plugin-dir`、`--plugin-url`、已安裝外掛、專案層啟用的外掛。
2. **執行：** `${CLAUDE_PLUGIN_ROOT}`、`${CLAUDE_PLUGIN_DATA}` 等變數與環境變數、工作目錄、路徑含空白時的處理、與設定檔 hook 的順序與合併、事件與類型（command、HTTP；其他類型與不支援的事件沿用 D-201 的警告）、錯誤訊息中的 `[plugin:<名稱>]` 標示。
3. **生效時機：** 安裝、啟用、停用、移除、更新後，同一會話與下次啟動各如何。
4. **信任與政策：** 資料夾信任（REQ-293）前不得執行；安裝時是否告知使用者外掛含有 hook；`allowManagedHooksOnly`、`disableAllHooks`（REQ-167）、safe mode（REQ-051）、`--bare`（REQ-021）、`onFailure`（REQ-145）的關係。這項功能會讓原本不執行的命令開始執行，須說明已安裝外掛的使用者升級時如何得知。
5. **失敗處理：** `hooks.json` 解析失敗、檔案不存在或沒有執行權限、路徑指到外掛目錄以外。
6. 依 CC 實測附可測的 AC，與 D-196 的判定順序一致，並核對上面四個 REQ。

**Constraints:** 以 Claude Code 為目標，安全方向不得比 CC 寬。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；指令用 Bash tool 實際執行並貼真實輸出；改 repo 檔用 Edit／Write；隔離 HOME、本機 stub、假金鑰，不安裝真實外掛；測試檔放磁碟，不放 /tmp；不讀不印 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*。
**Done when:** 條文已 commit，Reply 附實測對照、commit 與待裁決事項，並通知 pm。

## Reply
