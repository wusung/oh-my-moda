# 功能描述
權限模型對齊功能使 ommd 的權限系統與 Claude Code 的 permissions／permission-modes／sandboxing 官方文件保持一致，包括：`--print` 的 auto-approve 語意、模式×allow/deny/ask 矩陣、settings 解析失敗 fail-closed 行為、Bash 沙盒評估、`--permission-prompts` 對應表等。

# Claude Code 行為（來源）
BOOT-PROBE 3c27af4 新・安全 #1／#2、新・相容 #3：
> `--print` 無權限閘門、Bash 無沙盒邊界、settings 解析失敗整檔略過使 hooks／權限規則靜默失效。
對齊 Claude Code permissions／permission-modes／sandboxing 官方文件（2026-12-05 讀取）。

# 使用者故事
作為安全 conscious 的用戶或系統管理員，我希望 ommd 的權限系統能夠與 Claude Code 的官方文件保持一致，這樣我就可以依賴已知的權限行為來預測和控制 ommd 的操作，確保系統的安全性和可預測性。

# 功能需求 (FR)
- FR-152-01：ommd 必须实現 `--print` 模式下的 auto-approve 語意，使得在 `--print` 模式下某些操作不觸發權限閘門。
- FR-152-02：ommd 必须实現 Bash 沙盒評估，為 Bash 操作提供適當的沙盒邊界保護。
- FR-152-03：ommd 必许实现 settings 解析失敗時的 fail-closed 行為，使得當 settings 解析失敗時，hooks 和 權限規則不應該靜默失效，而是應該失敗安全。
- FR-152-04：ommd 必须实现 模式×allow/deny/ask 矩陣，正確處理不同權限模式（Manual、Ask、Auto、BypassPermissions等）與 allow/deny/ask 設定的組合。
- FR-152-05：ommd 必须提供 `--permission-prompts` 旗標的對應表行為，使得用戶能夠透過此旗標控制權限提示的顯示頻率和方式。

# 非功能需求
- NFR-152-01：權限模型對齊不應該降低 ommd 的整體安全性，應該保持或增強與 Claude Code 相同的安全標準。
- NFR-152-02：對齊後的行為應該與 Claude Code 的官方文件和參考實現保持一致。
- NFR-152-03：變更應該是向後相容的，或提供清晰的遷移路徑給現有用戶。

# 驗收條件（可測試）
- AC-152-01：在 `--print` 模式下執行應該觸發 auto-approve 的操作（具體操作需根據Claude Code文件確認），應該不會彈出權限提示。
- AC-152-02：Bash 操作應該受到適當的沙盒邊界限制，無法訪問系統關鍵資源或執行危險操作。
- AC-152-03：當故意破壞 settings 檔案使其無法解析時，ommd 應該失敗安全而不是靜默繼續使用舊配置或忽略錯誤。
- AC-152-04：不同組合的權限模式和 allow/deny/ask 設定應該產生根據官方文件預期的權限行為。
- AC-152-05：調整 `--permission-prompts` 旗標應該會影響權限提示的顯示方式和頻率，符合預期的對應表行為。
- AC-152-06：所有與權限相關的 hooks 和規則在 settings 解析失敗時應該適當地處理失敗情況，而不是靜默失效。

# 開放問題（待確認，不自行決定）
- `--print` 模式下 auto-approve 語意的具體範圍是什麼（哪些操作被認為是安全的）？
- Bash 沙盒評估應該實現什麼樣的具體限制和允許的操作？
- settings 解析失敗時的 fail-closed 行為具體應該表現為什麼（退出代碼、錯誤訊息，還是其他方式）？
- 模式×allow/deny/ask 矩陣的完整規則是什麼，特別是邊界情況和特殊組合？
- `--permission-prompts` 旗標應該接受什麼樣的值，以及每個值具體應該如何影響權限提示行為？

# 依賴
- REQ-002-permission-mode.md（permission mode 基礎功能）
- REQ-004-hooks.md（hooks 基礎功能）
- 可能需要 Bash 沙盒實現或整合

# 建議里程碑
M2 — 範圍聚焦於權限模型的對齊和實作，依賴現有權限系統；實際排程由PM依backlog決定。

# 變更紀錄
- 2026-12-06：初始版本，根據BOOT-PROBE報告和Claude Code官方文件撰寫。