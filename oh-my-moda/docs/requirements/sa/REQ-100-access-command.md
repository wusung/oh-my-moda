# 功能說明
`/access` 顯示使用者目前參與的驗證計畫列表（如 Claude 網路驗證計畫），僅限於訂閱用戶且需要 Claude Code v2.1.334 或更新版本。

# Claude Code 行為（來源）
基於官方文件 commands（2026-12 擷取，原文摘錄）：
- `/access`：Open a read-only list of the verification programs your account is in, such as the Cyber Verification Program. Requires a Claude subscription and Claude Code v2.1.334 or later{: .doc}
- 可在回應進行中佇列執行（與其他指令相同的 queue 語義：Claude 回應完畢後執行）。{: .doc}

# 使用者故事
作為 Claude 訂閱使用者，我想快速查看自己所參與的驗證計畫，以確認我的帳號狀態和所獲得的功能，而不需要前往網頁或聯繫支援。

# 功能需求 (FR)
- FR-100-01：系統必須實作 `/access`：開唯讀列表顯示使用者參與的驗證計畫。
- FR-100-02：若使用者未訂閱或 Claude Code 版本過舊，系統應顯示適當的錯誤訊息。
- FR-100-03：`/access` 必須在 Claude 回應進行中立即執行（不排隊至回合結束）。
- FR-100-04：列表應該包含每個驗證計畫的名稱和簡短描述。

# 非功能需求 (NFR)
- NFR-100-01：顯示的驗證計畫資訊不得洩露超出必要範圍的帳號敏感資訊。
- NFR-100-02：介面應該易於閱讀，且不會中斷進行中的回合；關閉後 UI 完全恢復。

# 驗收條件（可測試）
- AC-100-01：在訂閱帳號且符合版本要求的環境下，執行 `/access` → 顯示驗證計畫列表（例如 Cyber Verification Program）。
- AC-100-02：在非訂閱帳號或版本過舊的環境下，執行 `/access` → 顯示錯誤訊息指出需要訂閱或更新 Claude Code。
- AC-100-03：Claude 回應進行中輸入 `/access` → 於回合結束後執行，顯示驗證計畫列表或錯誤訊息。

# 相依
- REQ-003-slash-commands（指令解析）
- REQ-012-non-interactive（非互動模式支援，雖然此指令可能不需要輸出格式）

# 建議里程碑
M3 — 小型查詢指令，與其他帳號資訊指令同批。

# 開放問題
- 是否應允許透過參數過濾或排序驗證計畫列表？需導入決策。
- 未來若有新增驗證計畫，系統是否會自動更新顯示？需設計。