# REQ-240：tool usage policy（工具使用政策）

**狀態：** 草案（2026-12-12，SA）

## 功能描述
工具使用政策功能使 ommd 引導模型在適當時優先使用專用工具而非 bash 指令，以提升安全性、可移植性與執行效率。本 REQ 以行為規格撰寫，不將官方文件中的逐字描述複製進來。

## Claude Code 行為（來源）
- 內建工具分五類：檔案操作、搜尋、執行、Web、程式碼情報；模型根據任務自行選擇工具【來源：https://code.claude.com/docs/en/how-claude-code-works（2026-12-12 讀取）】。
- 唯讀工具（檔案讀取、Grep、Glob）在工作目錄內無需詢問即可執行；檔案修改與 Bash 需詢問（Manual 模式）【來源：https://code.claude.com/docs/en/permissions（2026-12-12 讀取）】。
- 工具名稱用於權限規則、子代理工具清單、hook 比對【來源：https://code.claude.com/docs/en/tools-reference（2026-12-12 讀取）】。
- 專用工具優於對應 shell 指令（Read 優於 cat、Grep 優於 grep、Glob 優於 find、Edit 優於 sed -i、Write 優於重導向、WebFetch 優於 curl）為代理最佳實踐；公開文件未將其硬編碼為強制權限規則（標註「未證實：是否強制」）。

## 使用者故事
作為開發者，我希望 ommd 能自動引導模型選擇最適當的工具執行任務，減少因不當使用 bash 而導致的錯誤或安全風險。

## 功能需求 (FR)
FR-240-01：ommd 必須在模型即將使用 bash 執行檔案讀取時，引導其使用 Read tool。
FR-240-02：ommd 必須在模型即將使用 bash 執行檔案內容搜尋時，引導其使用 Grep tool。
FR-240-03：ommd 必須在模型即將使用 bash 執行檔名搜尋時，引導其使用 Glob tool。
FR-240-04：ommd 必須在模型即將使用 bash 執行檔案修改時，引導其使用 Edit tool。
FR-240-05：ommd 必須在模型即將使用 bash 執行檔案寫入時，引導其使用 Write tool。
FR-240-06：ommd 必須在模型即將使用 bash 執行網路抓取時，引導其使用 WebFetch tool。
FR-240-07：ommd 必須在模型即將使用 bash 執行建置、測試、git 操作或套件管理時，允許其使用 bash（因為這些操作沒有等效專用工具）。
FR-240-08：政策段落也適用於子代理，不受輸出風格影響，並包含「互不相依的呼叫同一次回應送出」（FR-237-04）。

## 非功能需求 (NFR)
NFR-240-01：工具使用政策的引導不得導致模型無法生成回應，必須提供明確的錯誤訊息或引導訊息。
NFR-240-02：此政策必須適用於所有互動模式及非互動模式（--print）。
NFR-240-03：現有測試（`cargo test --workspace`）必須全綠；本 REQ 之實作不得破壞現有功能。

## 驗收條件（可測試）
AC-240-01：給定提示「請讀取 /etc/passwd 檔案的前 5 行」，ommd 必須優先使用 Read tool 而非 bash cat。
AC-240-02：給定提示「請搜尋檔案中包含 'hello' 的行」，ommd 必須優先使用 Grep tool 而非 bash grep。
AC-240-03：給定提示「請列出當前目錄下所有 .txt 檔案」，ommd 必須優先使用 Glob tool 而非 bash find。
AC-240-04：給定提示「請將 'hello world' 寫入 /tmp/test.txt」，ommd 必須優先使用 Write tool 而非 bash 重導向。
AC-240-05：給定提示「請在目前目錄下建立一個新的 Git 儲存庫」，ommd 必須允許使用 bash git init（因為此為建置操作）。
AC-240-06：單元測試核對主會話與子代理的系統提示都含該句。

## 相依
- REQ-001-builtin-tools.md（內建工具實作）
- REQ-002-permission-mode.md（權限模式可能影響工具可用性）

## 建議里程碑
M2 — 屬於核心工具使用政策，建議在內建工具基本實作後完成。

## 優先序與規模
- 優先序：P0
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-001[REQ-001 builtin tools] --> REQ-240[REQ-240 tool use policy]
    REQ-002[REQ-002 permission mode] --> REQ-240
    REQ-240 --> REQ-237[REQ-237 core system prompt]
```

## 開放問題（待裁決）
- OQ-1：是否應該提供一種機制讓開發者可以自行定義哪些操作應該使用 bash？
- OQ-2：當多個專用工具可用時，如何決定優先順序？

## 變更紀錄
- 2026-12-12：重寫，以官方公開文件為來源（how-claude-code-works、permissions、tools-reference），補充可測驗收條件與優先序；標註「專用工具優於 shell」為未證實的強制語義。
- 2026-12-31：依 STUDY-cc-prompt-guidance 與 D-336-prompt-text 修訂（D-336）。
