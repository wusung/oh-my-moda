# REQ-250：/eval-builder 指令（Beta）

**狀態：** 草案（2026-12-15，SA）

## 功能描述
`/eval-builder`（Beta，付費 Claude 方案）允許使用者對過去的 Pull Request 執行 `/code-review`，並檢查 `REVIEW.md` 的變更是否有助於評審品質。

## Claude Code 行為（來源）
- Claude Code 2.1.347 changelog：「Added `/eval-builder` (beta on paid Claude plans) to test `/code-review` on your past pull requests and see if a `REVIEW.md` change helps」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為開發者，我希望能對過去的 PR 執行程式碼評審並驗證 `REVIEW.md` 變更是否有助於評審品質，以改善評審流程。

## 功能需求 (FR)
FR-250-01：系統必須實作 `/eval-builder` 指令（Beta）。
FR-250-02：`/eval-builder` 必須能對指定的過去 Pull Request 執行 `/code-review`。
FR-250-03：`/eval-builder` 必須能顯示 `REVIEW.md` 變更對評審品質的影響。
FR-250-04：`/eval-builder` 僅在付費 Claude 方案下啟用（Beta）。

## 非功能需求 (NFR)
NFR-250-01：Beta 功能不得影響現有穩定功能。
NFR-250-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-250-01：`/eval-builder` 指令應能被識別並執行（Beta 標記顯示）。
AC-250-02：對過去 PR 執行 `/eval-builder` 後，應能輸出評審結果與 `REVIEW.md` 影響分析。

## 相依
- REQ-110-code-review-review-md.md（`/code-review` 支援 REVIEW.md）

## 建議里程碑
M3 —— Beta 功能，實際排程由 PM 決定。

## 優先序與規模
- 優先序：P2
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-110[REQ-110 code-review REVIEW.md] --> REQ-250[REQ-250 /eval-builder]
```

## 開放問題（待裁決）
- OQ-1：ommd 是否有對應的付費方案／Beta 旗標機制？
- OQ-2：`/eval-builder` 的 Beta 範圍與付費方案門檻由誰定義？

## 變更紀錄
- 2026-12-15：新建，根據 Claude Code 2.1.347 changelog，定義 `/eval-builder` 指令需求。