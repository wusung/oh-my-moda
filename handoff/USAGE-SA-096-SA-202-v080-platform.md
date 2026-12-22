**Task ID:** USAGE-SA-096-SA-202-v080
**From:** rel-pm（2026-12-23）
**To:** platform
**優先序：** 中（第 4 項是安全提醒，請先做）
**Background:** PM 更正：SA-096、SA-202、SA-013 在 v0.8.0 沒有交付，v0.9.0 起才可用；changelog 已更正（a59532f69）。usage.md 沒有標明版本，v0.8.0 使用者會以為可用。另補 D-174、D-177 兩項三線都有的問題。
**Scope:** 只改 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md ，在下列小節開頭加上附上的文字，小節標題不要改。行號為目前 main，僅供定位。

1. 「statusline 設定區段（對應 SA-096 / REQ-076）」（約 1261）：

> v0.8.0 候選版可以寫入 `statusLine` 設定，但不會執行命令，畫面也不會顯示狀態列。v0.9.0 起可用（SA-096）。

2. 「agent loop 對齊（對應 SA-202）」（約 1224）：

> v0.8.0 候選版的 `-p` 會接受 `--append-system-prompt`，但內容不會送給模型，也沒有提示。v0.9.0 起可用（SA-202）。

3. 「--allowed-tools／--disallowed-tools 與 settings allowedTools／disallowedTools（SA-013）」（約 2133）；前面「權限提示與自動允許清單」（約 19）提到這兩個旗標的地方加一句「v0.9.0 起提供」：

> v0.8.0 候選版沒有 `--allowed-tools`、`--disallowed-tools`，使用時會顯示參數錯誤並結束。v0.9.0 起提供（SA-013）。

4. 「預設拒絕系統破壞指令；deny 規則在所有模式生效（SA-254）」（約 2524）與「managed settings 優先於使用者與專案設定（D-100）」（約 2167）：

> **安全提醒：使用 `--safe-mode` 時，權限的 deny 規則與組織管理層的權限限制不會生效。** 需要這些限制時，不要使用這個旗標。尚無修正版（D-174）。

5. 「ommd hooks 指令與 Interrupt hook 事件（對應 SA-118 / REQ-109）」（約 1462）：

> 已知限制：組織管理層與使用者都設定 hooks 時，只有一邊會執行。v0.8.0、v0.9.0 只執行使用者的 hooks；v0.10.0 只執行組織的 hooks，使用者與專案的 hooks 不執行。預計 v0.11.0 修正（D-177）。

**Acceptance Criteria:** `rg -n 'D-174|D-177' /home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 兩個 ID 都有；第 1～3 項都寫明 v0.9.0 起可用；Reply 附輸出與 commit hash。
**Notes:** 不擋出版，不必重送公告。第 4 項只寫影響與建議，不要補充其他啟用方式或繞過方式。第 1～3 項已用 v0.8.0-rc.20 執行檔實測，v0.9.0-rc.9 對照：第 1 項的顯示與刪除、第 2 項通過；第 4、5 項依 PM 實測。

## Reply
