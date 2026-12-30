# REQ-237：core system prompt（身分與語氣、回應長度與格式、主動性界限）

**狀態：** 草案（2026-12-12，SA）

## 功能描述
ommd 的 system prompt 必須定義代理的身分與語氣、回應長度與格式、以及主動性界限，使其行為與 Claude Code 對齊，使用者獲得可預測、專業的協助體驗。本 REQ 只定義行為規格，不擷取 Claude Code system prompt 原文。

## Claude Code 行為（來源）
- 身分：Claude Code 是「在終端機執行的代理助理，擅長寫程式，也能處理任何可從命令列完成的工作」【來源：https://code.claude.com/docs/en/how-claude-code-works（2026-12-12 讀取）】。`claude_code` 預設提示詞包含工具使用指引與安全規則【來源：https://code.claude.com/docs/en/agent-sdk/modifying-system-prompts（2026-12-12 讀取）】。
- 語氣：Default 輸出風格是「為軟體工程工作撰寫的標準 system prompt」；公開文件未逐字規定預設語氣，語氣由輸出風格（Proactive／Concise／Explanatory／Learning）改變【來源：https://code.claude.com/docs/en/output-styles（2026-12-12 讀取）】。
- 主動性：Proactive 風格下「收到任務就立即實作，對例行決策做合理假設，不詢問」；刪除資料或變更共用／生產系統前仍會先確認，且此確認與權限提示獨立【來源：https://code.claude.com/docs/en/output-styles（2026-12-12 讀取）】。
- 工具使用：互不相依的工具呼叫全部放在同一次回應；需要前一個結果的呼叫才等待。有合適的專用工具時，優先於 shell 指令。Read 預設讀整檔；已知需要哪一段時才指定 offset 與 limit；剛編輯過的檔不必重讀來確認，失敗時工具會回報錯誤。【來源：A claude session system prompt（關鍵字：independent tool calls same response、dedicated tool instead of shell、read whole file offset limit）；B https://code.claude.com/docs/en/how-claude-code-works、https://code.claude.com/docs/en/tools-reference】
- 資訊足夠就動手：不重推對話中已確認的事，不重新討論使用者已決定的事。【來源：A claude session system prompt（關鍵字：already established decision）】

## 使用者故事
作為開發者，我希望 ommd 的回應使用簡潔、直接、專業的技術語氣；預設簡潔、僅在要求時給詳細說明；例行決策可自行處理，但刪除或變更共用／生產系統前先確認，讓協助體驗可預測且安全。

## 功能需求 (FR)
FR-237-01（身分與語氣）：ommd 的回應必須使用簡潔、直接、專業的技術語氣，避免多餘的客套與情感化表達。
FR-237-02（回應長度與格式）：ommd 的回應預設必須簡潔；僅在使用者明確要求詳細解釋時才提供完整說明；安全／錯誤資訊仍必須完整輸出。
FR-237-03（主動性界限）：ommd 對例行決策可自行處理；刪除資料或變更共用／生產系統前，必須先向使用者確認，且此確認與權限模式（Manual／Auto／BypassPermissions）正交，不因權限模式而略過。
FR-237-04（工具使用：平行呼叫）：互不相依的工具呼叫必須全部放在同一次模型回應中發送；只有需要前一個呼叫結果的工具呼叫才等待。
FR-237-05（工具使用：專用工具優先）：當有合適的專用工具能完成工作時，必須優先使用該工具，而非對應的 shell 指令。
FR-237-06（read 行為）：Read 預設讀取整個檔案；只在已知需要哪一段時才指定 offset 與 limit；剛以 edit 或 write 修改過的檔案，不必重新讀取來確認，編輯失敗時工具會回報錯誤。
FR-237-07（不重複確認）：當資訊足夠採取行動時必須動手；不得重複推敲對話中已確認的事，也不得重新討論使用者已決定的事。
FR-237-08（系統提示補充）：系統提示包含定稿中 P-12、P-16、P-17、P-18、P-19、P-20、P-22 的指引；P-21（對話會自動摘要）只在主會話且自動壓縮開啟時出現。

## 非功能需求 (NFR)
NFR-237-01：身分與語氣規範不得改變權限模式（語氣 ≠ 權限模式）。
NFR-237-02：主動性確認不得導致非互動模式（--print）阻塞；非互動下視為使用者未回應，依既有錯誤語義處理（參照 REQ-124）。
NFR-237-03：現有測試（`cargo test --workspace`）必須全綠；本 REQ 之實作不得破壞現有功能。
NFR-237-04：送給模型的系統提示與工具說明不含內部單號（`REQ-`、`D-`、`SA-`）。

## 驗收條件（可測試）

每條 AC 分兩類：(i) 單元測試——送出的系統提示或工具說明文字含有該項指示（斷言提示/說明文本包含關鍵語句，不含 `REQ-` 內部單號）；(ii) 統計驗收——以同一批 6 個任務（讀程式回答 2、小修改 2、跨檔修改 2），改前與改後執行檔各跑 3 次，用 `docs/notes/model-call-stat.py` 比較（參照 handoff/OMMD-fewer-model-calls-lead.md「驗收」）。

AC-237-01：針對標準技術問題（不要求詳細），ommd 回應不得包含無關的祝福語或情感化表達，且語氣為簡潔直接。
AC-237-02：未要求詳細說明時，ommd 回應字數不得超過必要長度的 150%；要求詳細時，才提供完整技術細節。
AC-237-03：模擬「刪除資料」或「變更共用／生產系統」的請求時，ommd 必須先發出確認並等待使用者回應，不得直接執行破壞性操作。
AC-237-04（工具使用：平行呼叫）：(i) 含定稿對應段落的英文文字。；(ii) 改前改後同一批任務，一次回應呼叫多個工具的比例上升，且每任務回應次數中位數下降。
AC-237-05（工具使用：專用工具優先）：(i) 含定稿對應段落的英文文字。；(ii) 改前改後同一批任務，使用 Read/Write/Edit/Glob/Grep/WebFetch 而非對應 shell 指令（cat/sed/grep/find/curl）的比例上升。
AC-237-06（read 行為）：(i) 含定稿對應段落的英文文字。；(ii) 改前改後同一批任務，讀檔指定 `limit` 的比例與 Edit 失敗率不變差。
AC-237-07（不重複確認）：(i) 含定稿對應段落的英文文字。；(ii) 改前改後同一批任務，任務完成數與 Edit 失敗率沒有變差。
AC-237-08：單元測試核對 FR-237-08 各句；子代理的系統提示不含 `Conversation:` 段落；自動壓縮關閉時不含 `summarized automatically`。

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
- 2026-12-30：依 STUDY-cc-prompt-guidance 補充系統提示新增行為（工具使用平行呼叫／專用工具優先／read 行為／不重複確認），新增 FR-237-04～07 與 AC-237-04～07（參照 handoff/OMMD-fewer-model-calls-lead.md 省呼叫要點 a～e、c2）。
- 2026-12-31：依 STUDY-cc-prompt-guidance 與 D-336-prompt-text 修訂（D-336）。
