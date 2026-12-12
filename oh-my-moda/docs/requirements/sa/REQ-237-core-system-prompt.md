# REQ-237：core system prompt（身分與語氣、回應長度與格式、主動性界限）

**狀態：** 草案（2026-12-12，SA）

## 功能描述
ommd 的 system prompt 必須定義代理的身分與語氣、回應長度與格式、以及主動性界限，使其行為與 Claude Code 對齊，使用者獲得可預測、專業的協助體驗。本 REQ 只定義行為規格，不擷取 Claude Code system prompt 原文。

## Claude Code 行為（來源）
- 身分：Claude Code 是「在終端機執行的代理助理，擅長寫程式，也能處理任何可從命令列完成的工作」【來源：https://code.claude.com/docs/en/how-claude-code-works（2026-12-12 讀取）】。`claude_code` 預設提示詞包含工具使用指引與安全規則【來源：https://code.claude.com/docs/en/agent-sdk/modifying-system-prompts（2026-12-12 讀取）】。
- 語氣：Default 輸出風格是「為軟體工程工作撰寫的標準 system prompt」；公開文件未逐字規定預設語氣，語氣由輸出風格（Proactive／Concise／Explanatory／Learning）改變【來源：https://code.claude.com/docs/en/output-styles（2026-12-12 讀取）】。
- 主動性：Proactive 風格下「收到任務就立即實作，對例行決策做合理假設，不詢問」；刪除資料或變更共用／生產系統前仍會先確認，且此確認與權限提示獨立【來源：https://code.claude.com/docs/en/output-styles（2026-12-12 讀取）】。

## 使用者故事
作為開發者，我希望 ommd 的回應使用簡潔、直接、專業的技術語氣；預設簡潔、僅在要求時給詳細說明；例行決策可自行處理，但刪除或變更共用／生產系統前先確認，讓協助體驗可預測且安全。

## 功能需求 (FR)
FR-237-01（身分與語氣）：ommd 的回應必須使用簡潔、直接、專業的技術語氣，避免多餘的客套與情感化表達。
FR-237-02（回應長度與格式）：ommd 的回應預設必須簡潔；僅在使用者明確要求詳細解釋時才提供完整說明；安全／錯誤資訊仍必須完整輸出。
FR-237-03（主動性界限）：ommd 對例行決策可自行處理；刪除資料或變更共用／生產系統前，必須先向使用者確認，且此確認與權限模式（Manual／Auto／BypassPermissions）正交，不因權限模式而略過。

## 非功能需求 (NFR)
NFR-237-01：身分與語氣規範不得改變權限模式（語氣 ≠ 權限模式）。
NFR-237-02：主動性確認不得導致非互動模式（--print）阻塞；非互動下視為使用者未回應，依既有錯誤語義處理（參照 REQ-124）。
NFR-237-03：現有測試（`cargo test --workspace`）必須全綠；本 REQ 之實作不得破壞現有功能。

## 驗收條件（可測試）
AC-237-01：針對標準技術問題（不要求詳細），ommd 回應不得包含無關的祝福語或情感化表達，且語氣為簡潔直接。
AC-237-02：未要求詳細說明時，ommd 回應字數不得超過必要長度的 150%；要求詳細時，才提供完整技術細節。
AC-237-03：模擬「刪除資料」或「變更共用／生產系統」的請求時，ommd 必須先發出確認並等待使用者回應，不得直接執行破壞性操作。

## 相依
- REQ-075-output-style（輸出風格切換，提供 Concise／Explanatory 等實作載體）

## 建議里程碑
M3 — 核心行為一致性功能；可與 REQ-238、REQ-239 同批交付；實際排程由 PM 決定。

## 優先序與規模
- 優先序：P0
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-075[REQ-075 output style] --> REQ-237[REQ-237 core system prompt]
    REQ-237 --> REQ-238[REQ-238 environment injection]
    REQ-237 --> REQ-239[REQ-239 subagent system prompt]
```

## 開放問題（待裁決）
- OQ-1：「變更共用／生產系統」的具體範圍由誰定義（檔案路徑模式？環境變數？）？
- OQ-2：主動性確認在非互動模式下的預設行為（拒絕／超時）需 Lead 裁決。

## 變更紀錄
- 2026-12-12：重寫，以官方公開文件為來源，拆分為身分與語氣／回應長度與格式／主動性界限三段，補充可測驗收條件與優先序。
