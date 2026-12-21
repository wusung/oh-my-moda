# REQ-290：Connector 本地檔案傳輸（connector-downloads）

**狀態：** 草案（2026-12-22，SA）

## 功能描述
Claude Code 2.1.354 新增 connector 本地檔案傳輸：終端、VS Code、桌面 App 可將本地檔案傳送到支援的 connector（`-p` 非互動模式除外）；connector 提供的檔案可儲存至 `~/.claude/projects/connector-downloads`。首次傳送檔案到每個 connector 時，Claude 會向使用者確認；Team/Enterprise 下需由擁有者開啟 File transfers。

## Claude Code 行為（來源）
- Claude Code 2.1.354 changelog：「Added sending local files to connectors that support it (terminal, VS Code, desktop app; not `-p`). Claude asks before the first file to each. On Team and Enterprise, an owner turns on File transfers」【來源: https://code.claude.com/docs/en/changelog】
- Claude Code 2.1.354 changelog：「Added saving files that connectors offer, in `connector-downloads` under `~/.claude/projects` (terminal, VS Code, desktop app; not `-p`). On Team and Enterprise, an owner turns on File transfers」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為使用 connector 的開發者，我希望能將本地檔案傳送到 connector，並儲存 connector 提供的檔案，以便在 ommd 與 connector 之間交換檔案，不需手動複製。

## 功能需求 (FR)
FR-290-01：系統必須支援將本地檔案傳送到支援的 connector（終端互動模式）。
FR-290-02：系統必須支援將 connector 提供的檔案儲存至 `~/.claude/projects/connector-downloads`。
FR-290-03：首次向每個 connector 傳送檔案時，必須向使用者確認後才能執行。
FR-290-04：`-p` / `--print` 非互動模式不得支援 connector 檔案傳輸（僅以一般文字處理）。
FR-290-05：Team/Enterprise 模式下，File transfers 須由組織擁有者開啟後才生效。

## 非功能需求 (NFR)
NFR-290-01：connector 檔案傳輸不得影響既有 `-p` / 輸出格式行為（參見 REQ-012）。
NFR-290-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-290-01：終端互動模式可將本地檔案傳送到支援的 connector。
AC-290-02：connector 提供的檔案可儲存至 `~/.claude/projects/connector-downloads`。
AC-290-03：首次向 connector 傳送檔案時會向使用者詢問確認。
AC-290-04：`-p` 模式不執行 connector 檔案傳輸。

## 相依
- REQ-012-non-interactive（-p / 輸出格式）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P3
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-012[REQ-012 非互動模式] --> REQ-290[REQ-290 Connector 本地檔案傳輸]
```

## 開放問題（待裁決）
- OQ-1：ommd 是否有 connector 概念與 marketplace，由 lead 裁決；若無，本 REQ 可標不適用或改為「不採用」。
- OQ-2：File transfers 的開關（組織擁有者）在 ommd 如何表達，由 PM 裁決。

## 變更紀錄
- 2026-12-22：新建，根據 Claude Code 2.1.354 changelog，定義 Connector 本地檔案傳輸需求。
