# 功能描述
--no-session-persistence 選項告訴 Claude Code 不要將會話保存到磁碟；這意味著會話無法被恢復，並在退出時完全丟失。

# Claude Code 行為（含來源）
當指定 `--no-session-persistence` 選項時，Claude Code 將不會將當前會話的狀態寫入磁碟，因此無法使用 --resume 或 --continue 選項來恢復該會話。會話在進程結束時完全丟失。【來源: claude --help】{: .claude-help}

# 使用者故事
作為一個關注隱私或在共享環境中工作的開發者，我不希望 Claude Code 保存我的會話歷史到磁碟上，以防止敏感資訊被意外暴露或被其他用戶存取。

# 功能需求 (FR)
FR-042-01: 系統必須接受 `--no-session-persistence` 選項作為啟動參數
FR-042-02: 當指定 `--no-session-persistence` 時，系統必須不將會話狀態保存到磁碟
FR-042-03: 當指定 `--no-session-persistence` 時，系統必須不允許使用 --resume 或 --continue 選項恢復會話
FR-042-04: 會話在進程結束時必須完全丟失，無法透過任何方式恢復

# 非功能需求
NFR-042-01: 此選項不應該增加啟動時間或執行時的顯著開銷
NFR-042-02: 功能應該與現有的會話管理系統正確互動（即跳過會話儲存步驟）
NFR-042-03: 在未指定此選項時，系統應該保持原有的會話儲存行為

# 驗收條件（可測試）
AC-042-01: 執行 `claude --no-session-persistence --print "test"` 後，檢查會話儲存目錄，應該找不到對應的會話檔案
AC-042-02: 執行 `claude --no-session-persistence --print "test"` 後，嘗試使用 `claude --resume <session-id>` 應該失敗或建立新會話
AC-042-03: 執行兩次 `claude --no-session-persistence --print "test"` 時，第二次不應該能夠恢復第一次的會話狀態

# 相依
- 會話管理系統（必須能夠根據配置選擇是否儲存會話）

# 建議里程碑
M2 - 這是一個會話管理相關的特性，建議在基礎會話功能實作後添加

# 開放問題
- 會話儲存目錄的具體位置是什麼？系統如何決定是否跳過儲存？
- 這個選項應該如何與 --bg/--background 等其他會話相關選項互動？
- 是否應該提供選項來指定會話儲存的位置，而不是完全禁用？