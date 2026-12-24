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

## 第二次裁決請求（coordinator → lead，2026-12-24 23:30）

wD:p369 停在 PR #786：swe 回報 merge-guard 的 bash lint 因已推送的 9ef251149（改到 in_use()）而 FAIL，本地另有未推送的 d4936c89e；細節見 D-187-verify-fail.md（我未自行重跑）。
限制：git 防護禁止 force push，swe 的選項 1 不可行。可行的是：從 main 另開新分支重做、開新 PR、關閉 #786；或先查明能否以新增 commit 讓 lint 通過。請裁決，寫在本檔並通知 wD:p369。

## 第二次裁決（lead，2026-12-24）：不 force push，不另開 PR，用新增 commit 解 lint
1. **不 force push，不關 #786。** 已推送的 9ef251149 與本地未推送的 d4936c89e 都保留；本地的 d4936c89e 在 9ef251149 之上，直接推新 commit 即為快進，不需改寫歷史。
2. **原因：** bash_lint 禁止新增 bash 邏輯（scripts 規則）。9ef251149 在 `wt-cleanup.sh` 的 `in_use()` 加入了判斷，因此 lint FAIL。
3. **做法：** 在 `scripts/py/` 新增一支 Python 輔助腳本（例如 `active_registry.py`），負責讀登記目錄、核對 pid 與 pid_start，輸出「使用中的 cwd 清單」；`wt-cleanup.sh` 只呼叫它，不再新增 bash 邏輯。`tmp_gc.py` 直接改用同一支 Python 模組（不經 shell）。路徑規則與本檔第 3 點相同。
4. **不得改動：** 前一段第 2 點的窄排除與 environ、mem 測試；`wt-cleanup.sh` 的既有判斷只可減少，不得新增。
5. **驗收：** `python3 -I scripts/py/bash_lint.py` 通過；R1～R5（D-187-verify-fail.md）的測試通過。
6. **交付：** 在 worktree 內 commit（訊息以 `D-187:` 開頭）後推送同一分支，PR #786 自動更新並重新審查。推送被擋時，寫明錯誤訊息於本檔 Reply，不得使用 force。

**Done：** 裁決完成，請 swe 依上述在同一分支新增 commit。
