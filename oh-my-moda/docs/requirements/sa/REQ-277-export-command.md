# REQ-277：`/export` 匯出對話

**狀態：** 草案（2026-12-20，SA）

## 功能描述
`/export [filename]` 把目前對話匯出為純文字：給檔名時直接寫檔（檔案已存在則拒絕）；不給檔名時讓使用者選擇複製到剪貼簿或存檔。

## Claude Code 行為（來源）
- 官方 Commands 文件：「Export the current conversation as plain text. With a filename, writes directly to that file, and on v2.1.327 or later refuses one that already exists. Without, opens a dialog to copy to clipboard or save to a file」【來源: https://code.claude.com/docs/en/commands（2026-12-20 擷取）】
- 來源屬 changelog 比對以外的官方文件缺口巡檢（README 總表與既有 REQ 皆未列此命令）。

## 使用者故事
作為使用者，我希望把一段對話匯出成純文字，貼到 issue、文件或交給同事，而不必手動複製終端畫面。

## 功能需求 (FR)
FR-277-01：系統必須註冊 `/export` 斜線命令，接受可選的 `filename` 參數。
FR-277-02：對話必須以純文字匯出，依序含使用者訊息、助理回覆與工具呼叫摘要；不含 ANSI 控制碼。
FR-277-03：給 `filename` 時直接寫入該檔；檔案已存在時拒絕並報錯，不得覆寫。
FR-277-04：未給 `filename` 時提供選單：複製到剪貼簿，或輸入路徑存檔；剪貼簿不可用時明確告知並改提供存檔。

## 非功能需求 (NFR)
NFR-277-01：匯出內容不得包含憑證（API key、token）；已遮罩的值維持遮罩。
NFR-277-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-277-01：對話 2 輪後執行 `/export out.txt`，檔案存在、內容含兩輪使用者訊息與回覆、無 ANSI 控制碼。
AC-277-02：`out.txt` 已存在時再執行 `/export out.txt`，輸出錯誤且原檔內容不變。
AC-277-03：未給檔名執行 `/export`，出現「剪貼簿／存檔」選項。

## 相依
- REQ-003-slash-commands（斜線命令分派）

## 建議里程碑
M2 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P2
- 規模：S

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-003[REQ-003-slash-commands] --> REQ-277[REQ-277 /export 匯出對話]
```

## 開放問題（待裁決）
- OQ-1：工具呼叫輸出要完整匯出或只匯出摘要？CC 文件未說明，建議只匯出摘要（工具名＋參數＋結果首行），由 lead 裁決。

## 變更紀錄
- 2026-12-20：新建，官方 Commands 文件缺口巡檢（cc-changelog UPTODATE v2.1.353 後步驟 ③）。
