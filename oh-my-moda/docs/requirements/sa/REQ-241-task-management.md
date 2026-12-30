# REQ-241：task management（任務管理：todo）

**狀態：** 草案（2026-12-12，SA）

## 功能描述
任務管理功能使 ommd 能在會話中維護待辦事項列表（todo），並根據對話進度自動更新，幫助使用者追蹤多步驟任務的完成狀態。

## Claude Code 行為（來源）
- 代理循環包含「gather context → take action → verify results」；模型自行將工作拆解步驟並執行【來源：https://code.claude.com/docs/en/how-claude-code-works（2026-12-12 讀取）】。
- 工具參考中出現 `TodoWrite` 工具名稱（子代理背景工具清單含 `TodoWrite`）【來源：https://code.claude.com/docs/en/tools-reference（2026-12-12 讀取）】。
- 官方文件未對「系統提示詞中保持待辦事項列表」作逐字規範（標註「未證實：是否於 system prompt 中維護 todo 列表」）。

## 使用者故事
作為開發者，我希望在執行多步驟任務時，ommd 能自動追蹤我已完成的步驟和尚未完成的步驟，減少我需要手動記住進度的負擔。

## 功能需求 (FR)
FR-241-01：ommd 必須提供一種機制來維護待辦事項列表（todo list），記錄待辦、進行中、已完成三種狀態。
FR-241-02：使用者必須能透過對話新增待辦事項（例如說「我需要先做 X」）。
FR-241-03：當使用者標記任務為完成時，ommd 必須更新待辦事項列表，將該項目標記為完成。
FR-241-04：ommd 必須在適當時主動建議使用者標記待辦事項為完成（例如在完成一個步驟後）。
FR-241-05（使用時機）：todowrite 只用於複雜的多步驟任務；單一步驟、簡單修改或純問答不要使用。
FR-241-06（呼叫方式）：更新清單的呼叫與下一步的工具呼叫放在同一次回應；`operation` 每次都要帶；`mark_complete`、`remove` 要帶 `create` 結果中的 `id`。

## 非功能需求 (NFR)
NFR-241-01：待辦事項列表的儲存不得依賴於外部服務，必須儲存在會話狀態中。
NFR-241-02：待辦事項列表的更新不得導致顯著延遲。
NFR-241-03：現有測試（`cargo test --workspace`）必須全綠；本 REQ 之實作不得破壞現有功能。

## 驗收條件（可測試）

每條 AC 分兩類：(i) 單元測試——送出的系統提示或工具說明文字含有該項指示（斷言提示/說明文本包含關鍵語句，不含 `REQ-` 內部單號）；(ii) 統計驗收——以同一批 6 個任務，改前與改後執行檔各跑 3 次，用 `docs/notes/model-call-stat.py` 比較（參照 handoff/OMMD-fewer-model-calls-lead.md「驗收」）。

AC-241-01：在互動會話中，使用者說「我需要先建立一個檔案」，ommd 必須在待辦事項列表中保留「建立一個檔案」項目。
AC-241-02：當使用者完成建立檔案後說「我已完成建立檔案」，ommd 必須更新待辦事項列表，將該項目標記為完成。
AC-241-03：當使用者完成一個步驟後，ommd 必須在合適時機建議使用者標記待辦事項為完成。
AC-241-04（使用時機）：(i) todowrite 工具說明文字含「只用於複雜的多步驟任務；單一步驟、簡單修改或純問答不要使用」；(ii) 改前改後同一批任務，只有 todowrite 的回應數不上升。
AC-241-05（呼叫方式）：(i) todowrite 工具說明文字含「更新清單的呼叫與下一步的工具呼叫放在同一次回應；`operation` 每次都要帶；`mark_complete`、`remove` 要帶 `create` 結果中的 `id`」；(ii) `mark_complete`/`remove` 缺少 `id` 與缺少 `operation` 的錯誤次數不上升。

## 相依
- REQ-010-session-resume.md（會話識別與 resume 行為，用於保持狀態）
- REQ-022-config.md（設定檔層級，可能用於儲存待辦事項）

## 建議里程碑
M2 — 屬於輔助開發流程的功能，建議在基礎會話管理完成後實作。

## 優先序與規模
- 優先序：P2
- 規模：S

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-010[REQ-010 session resume] --> REQ-241[REQ-241 task management]
    REQ-022[REQ-022 config] --> REQ-241
```

## 開放問題（待裁決）
- OQ-1：待辦事項列表應該以什麼格式顯示於系統提示詞或上下文中？
- OQ-2：是否應該提供一種手動方式讓使用者可以查看或編輯待辦事項列表？

## 變更紀錄
- 2026-12-12：重寫，以官方公開文件為來源（how-claude-code-works、tools-reference），標註「system prompt 中維護 todo 列表」為未證實，補充可測驗收條件與優先序。
- 2026-12-30：依 STUDY-cc-prompt-guidance（T-todo-01）補充 todowrite 使用時機與呼叫方式，新增 FR-241-05／06 與 AC-241-04／05（參照 handoff/OMMD-fewer-model-calls-lead.md 要點 e）。
