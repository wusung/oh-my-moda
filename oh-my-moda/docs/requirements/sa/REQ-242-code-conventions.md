# REQ-242：code conventions（程式碼慣例遵循）

**狀態：** 草案（2026-12-12，SA）

## 功能描述
程式碼慣例遵循功能使 ommd 在建議程式碼變更時，盡量符合專案的既有程式碼風格（例如縮排、命名慣例），而不需要使用者每次在提示中指定；不自動執行格式化（格式化交由 hook 或使用者專門指令處理）。

## Claude Code 行為（來源）
- CLAUDE.md 用於「儲存專案特定的指令、慣例與脈絡，讓 Claude 每個會話都知道」【來源：https://code.claude.com/docs/en/how-claude-code-works（2026-12-12 讀取）及 https://code.claude.com/docs/en/memory（2026-12-12 讀取）】。
- 自訂輸出風格可設 `keep-coding-instructions: true` 保留內建軟體工程指令【來源：https://code.claude.com/docs/en/output-styles（2026-12-12 讀取）】。
- 格式化（每次編輯後跑格式化）應由 hook 處理，而非輸出風格保證【來源：https://code.claude.com/docs/en/output-styles "Choose between an output style and other features"（2026-12-12 讀取）】。
- 公開文件未規定「自動偵測專案既有縮排／命名慣例」為強制能力（標註「未證實：是否強制自動偵測」）。

## 使用者故事
作為開發者，我希望 ommd 建議的程式碼變更能自動遵循專案的編碼風格，減少我需要手動調整格式的時間。

## 功能需求 (FR)
FR-242-01：ommd 在建議程式碼變更時，必須盡量符合偵測到的專案程式碼慣例（例如縮排類型、命名慣例）。
FR-242-02：ommd 不得自動執行程式碼格式化；格式化必須交由 hook 或使用者透過專門指令處理。
FR-242-03：若偵測不到專案的具體程式碼慣例，ommd 依周邊程式碼的風格撰寫，不為此詢問使用者。

## 非功能需求 (NFR)
NFR-242-01：程式碼慣例偵測不得導致顯著延遲；必須在合理時間內完成。
NFR-242-02：偵測結果必須準確反映專案的主要程式碼風格。
NFR-242-03：現有測試（`cargo test --workspace`）必須全綠；本 REQ 之實作不得破壞現有功能。

## 驗收條件（可測試）
AC-242-01：在一個專案中，所有現有檔案使用 2 空格縮排；當 ommd 建議新增一行程式碼時，該行必須使用 2 空格縮排。
AC-242-02：在一個專案中，現有函式命名使用 snake_case；當 ommd 建議新增一個函式時，該函式名必須使用 snake_case。
AC-242-03：ommd 必須不自動修改既有檔案的格式；所有格式化必須透過使用者指令或 hook 完成。
AC-242-04：單元測試核對 FR-242-03 的英文文字。

## 相依
- REQ-008-memory.md（AGENTS.md／指令注入，作為專案慣例來源）

## 建議里程碑
M2 — 屬於程式碼品質提升功能，建議在基礎工具使用政策完成後實作。

## 優先序與規模
- 優先序：P2
- 規模：S

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-008[REQ-008 memory AGENTS.md] --> REQ-242[REQ-242 code conventions]
```

## 開放問題（待裁決）
- OQ-1：如何處理專案中存在多種程式碼慣例的情況（例如有些檔案使用 2 空格，有些使用 4 空格）？
- OQ-2：是否應該提供一種機制讓開發者可以手動覆寫偵測到的程式碼慣例？

## 變更紀錄
- 2026-12-12：重寫，以官方公開文件為來源（how-claude-code-works、memory、output-styles），標註「自動偵測慣例」為未證實，補充可測驗收條件與優先序。
- 2026-12-31：依 STUDY-cc-prompt-guidance 與 D-336-prompt-text 修訂（D-336）。
