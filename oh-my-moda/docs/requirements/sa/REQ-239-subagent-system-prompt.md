# REQ-239：subagent system prompt（子代理 system prompt 差異）

**狀態：** 草案（2026-12-12，SA）

## 功能描述
ommd 的子代理（subagent）system prompt 必須與主代理保持核心行為一致，但需明確標示為子代理，且預設不自動繼承使用者的記憶體上下文（除非另行傳遞）。

## Claude Code 行為（來源）
- 子代理在「獨立的內容視窗」中執行，有「自訂 system prompt、特定工具存取、與你的權限規則」；子代理「收到這個 system prompt 加上基本環境細節（如工作目錄），而非 Claude Code system prompt」【來源：https://code.claude.com/docs/en/sub-agents（2026-12-12 讀取）】。
- 子代理前景／背景工具集不同（背景僅保留縮減集）；fork 子代理繼承父對話與 system prompt；非 fork 子代理不看對話歷史、已載入技能、已讀檔案【來源：https://code.claude.com/docs/en/sub-agents（2026-12-12 讀取）】。

## 使用者故事
作為開發者，我希望當 ommd 使用子代理執行專門任務時，子代理能保持與主代理一致的專業行為標準（語氣、簡潔度、工具使用政策），同時明確標示為子代理身份，並避免不適當的記憶體上下文洩漏。

## 功能需求 (FR)
FR-239-01（行為一致性）：ommd 的子代理 system prompt 必須與主代理 system prompt 在核心行為規範上保持一致（語氣、簡潔度、工具使用政策）。
FR-239-02（明確標示）：ommd 必須在子代理的 system prompt 中明確標示其為「子代理」身份，以區別於主代理。
FR-239-03（記憶體隔離）：ommd 的子代理預設不得自動繼承使用者在主代理會話中的記憶體內容；除非在建立子代理時明確傳遞特定上下文，否則子代理應從乾淨的記憶體狀態開始。
FR-239-04（工具與權限繼承）：子代理必須繼承主會話的工具存取與權限規則（受子代理 `tools`／`disallowedTools` 過濾後）。

## 非功能需求 (NFR)
NFR-239-01：子代理 system prompt 不得複製主代理 system prompt 原文，僅需行為一致（避免整段複製 Claude Code 或 ommd system prompt）。
NFR-239-02：現有測試（`cargo test --workspace`）必須全綠；本 REQ 之實作不得破壞現有功能。

## 驗收條件（可測試）
AC-239-01：建立子代理後，比較主代理與子代理在處理相同標準任務時的回應語氣、長度與專業程度，應基本一致。
AC-239-02：透過除錯或內部機制擷取子代理 system prompt，必須能找到明確標示其為「子代理」的內容。
AC-239-03：在主代理會話中設定特定記憶體內容後，建立子代理執行無關任務，子代理不應主動顯示或使用該記憶體內容；僅在明確傳遞特定上下文時才使用。

## 相依
- REQ-237-core-system-prompt.md（主代理核心行為規範，子代理須與之一致）

## 建議里程碑
M3 — 子代理行為規範功能；可與 REQ-237、REQ-238 同批交付；實際排程由 PM 決定。

## 優先序與規模
- 優先序：P1
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-237[REQ-237 core system prompt] --> REQ-239[REQ-239 subagent system prompt]
    REQ-239 --> REQ-240[REQ-240 tool use policy]
```

## 開放問題（待裁決）
- OQ-1：子代理是否應預設繼承主會話的 AGENTS.md 注入內容（參照 REQ-008）？
- OQ-2：非 fork 子代理是否應可存取主會話已讀檔案（官方文件規定不看，但 ommd 可能有不同需求）？

## 變更紀錄
- 2026-12-12：重寫，以官方公開文件為來源，定義子代理行為一致性／明確標示／記憶體隔離／工具權限繼承，補充可測驗收條件與優先序。
