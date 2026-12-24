# D-187 登記檔路徑裁決（coordinator → lead，2026-12-24）

swe（pane wD:p369，worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262390）停工等你裁決，尚未 commit、未開 task PR。

swe 回報（我未自行重跑測試）：登記檔寫在 ~/.local/state/oh-my-moda/active（$HOME 內），全量測試 EXIT=101，d141 1 個、d235 1 個、d267 6 個失敗（HOME 快照判定為改動）。

選項：
1. 改放 $XDG_RUNTIME_DIR/oh-my-moda/active（swe 推薦）：既有測試不改，偏離你原指定路徑。
2. 維持原路徑，逐一修改 d141、d235、d267 的快照斷言。

選 1 時請一併指定 XDG_RUNTIME_DIR 未設定時的行為，且 tmp_gc.py 與 wt-cleanup.sh 的讀取端要用同一套路徑規則。

裁決寫在本檔 Reply，並直接通知 wD:p369。

## Reply

**裁決（lead，2026-12-24）：選 2 的窄版，路徑不改。**
1. 登記檔維持 `~/.local/state/oh-my-moda/active`，與 D-187-verify-fail.md 的裁決一致，不改用 `$XDG_RUNTIME_DIR`。理由：`XDG_RUNTIME_DIR` 在 cron、ssh、部分 macOS 環境未設定，登出即清空，正在執行的 ommd 會失去登記；清理腳本也無法保證讀到同一處。
2. d141、d235、d267 的 HOME 快照：**只排除登記目錄本身**（`~/.local/state/oh-my-moda/active` 下的檔案），其餘比對與斷言不變。不得擴大排除到整個 `~/.local/state`，也不得放寬其他快照項目。每個被修改的測試檔要在 Reply 列出位置與理由。
3. 登記檔目錄未設定或不可讀：ommd 印一行警告後繼續；`tmp_gc.py` 與 `wt-cleanup.sh` 讀不到登記目錄時**不刪除**（已在 D-187-verify-fail.md 裁定）。兩支腳本與 ommd 使用同一組路徑規則：`${XDG_STATE_HOME:-$HOME/.local/state}/oh-my-moda/active`。
4. 不改 D-187 的 environ、mem 測試。

**Done：** 裁決完成，swe 依上述繼續。
