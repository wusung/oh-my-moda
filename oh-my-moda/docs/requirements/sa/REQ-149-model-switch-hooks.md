> **狀態：已併入 REQ-141（PM 2026-12-20）** —— 正本為 REQ-141-model-switch-hooks.md；本檔獨有條文已搬入 REQ-141（NFR-141-06／07、AC-141-08、開放問題兩則），不另立任務。

# 功能描述
Model 切換 hooks（PreModelSwitch／PostModelSwitch）是一對 hook 事件，在模型切換發生前和發生後被觸發，允許對模型切換進行攔截、註解或阻擋。

# Claude Code 行為（來源）
Claude Code 2.1.251 changelog：
> 新增 `PreModelSwitch` 與 `PostModelSwitch` hook events（block／confirm／annotate 模型切換）；SessionStart resume hooks 現在收到 session staleness 與 estimated re-cache cost。

# 使用者故事
作為開發者或進階用戶，我希望能夠在模型切換發生前和發生後執行自定義邏輯，這樣我就可以在模型切換時進行日誌記錄、效能監控、或者根據特定條件阻擋不適當的模型切換。

# 功能需求 (FR)
- FR-149-01：ommd 必须实现 `PreModelSwitch` hook event，在模型切換決策被做出但尚未切換新模型時被觸發。
- FR-149-02：ommd 必须实现 `PostModelSwitch` hook event，在模型切換完成並且新模型已經被激活後被觸發。
- FR-149-03：這兩個 hook event 必须支援 `block` 操作，允許 hook 阻擋模型切換。
- FR-149-04：這兩個 hook event 必须支援 `confirm` 操作，允許 hook 請求用戶確認是否進行模型切換。
- FR-149-05：這兩個 hook event 必须支援 `annotate` 操作，允許 hook 添加註解或元數據到模型切換過程中。
- FR-149-06：SessionStart resume hooks 必须現在收到 session staleness 資訊。
- FR-149-07：SessionStart resume hooks 必须現在收到 estimated re-cache cost 資訊。

# 非功能需求
- NFR-149-01：hook 的執行不應該顯著增加模型切換的延遲。
- NFR-149-02：多個 hook 的組合執行應該是確定性的，有明確的優先級規則。
- NFR-149-03：hook 應該能夠訪問足夠的上下文資訊來做出有意義的決策（如當前模型、目標模型、切換原因等）。

# 驗收條件（可測試）
- AC-149-01：當嘗試切換模型時，配置了 `PreModelSwitch` hook 並設置為 `block` 的情況下，模型切換應該被阻擋。
- AC-149-02：當嘗試切換模型時，配置了 `PostModelSwitch` hook 並設置為 `block` 的情況下，如果 hook 執行成功，模型切換應該被允許；但如果 hook 返回 block，則切換應該被阻擋（注意：PostModelSwitch 在切換後執行，所以實際阻擋可能需要在下次切換時生效）。
- AC-149-03：配置了 `PreModelSwitch` 或 `PostModelSwitch` hook 為 `confirm` 時，模型切換應該暫停並提示用戶確認。
- AC-149-04：配置了 `PreModelSwitch` 或 `PostModelSwitch` hook 為 `annotate` 時，適當的註解應該被添加到模型切換相關的日誌或事件中。
- AC-149-05：SessionStart resume hooks 應該現在收到並能夠處理 session staleness 資訊。
- AC-149-06：SessionStart resume hooks 應該現在收到並能夠處理 estimated re-cache cost 資訊。
- AC-149-07：hook 的執行順序應該符合預期：PreModelSwitch → 模型切換操作 → PostModelSwitch。

# 開放問題（待確認，不自行決定）
- PreModelSwitch hook 是否應該有機會讀取並可能修改目標模型的選擇？
- PostModelSwitch hook 能否訪問到切換前的模型資訊，還是只能訪問新激活的模型？
- 這些 hook event 是否應該提供標準化的輸入參數結構？
- 是否應該有全局預設的 hook 行為，當未配置具體 hook 時使用？
- 阻擋模型切換具體應該表現為什麼（返回錯誤、保持當前模型，還是其他方式）？

# 依賴
- REQ-004-hooks.md（hooks基礎功能）

# 建議里程碑
M3 — 範圍聚焦於特定 hook event 的實作，依賴現有 hooks 系統；實際排程由PM依backlog決定。

# 變更紀錄
- 2026-12-06：初始版本，根據Claude Code changelog撰寫。
- 2026-12-20：標已併入 REQ-141（PM 2026-12-20）。
