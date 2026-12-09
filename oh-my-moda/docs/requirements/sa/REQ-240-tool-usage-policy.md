# 功能描述
工具使用政策功能使 ommd 能引導模型在適當時優先使用專用工具而非 bash 指令，以提升安全性、可移植性和執行效率。

# Claude Code 行為（來源）
基於官方文件及實際觀察（2026-12-09）：
- 在修改檔案前，優先使用 Read tool 檢視內容，而不是直接使用 bash cat。
- 進行檔案內容搜尋時，優先使用 Grep tool 而非 bash grep/find。
- 進行檔名搜尋時，優先使用 Glob tool 而非 bash find/ls。
- 進行檔案修改時，優先使用 Edit tool 而非 bash sed/awk。
- 進行檔案寫入時，優先使用 Write tool 而非 bash 重導向。
- 進行網路抓取時，優先使用 WebFetch tool 而非 bash curl/wget。
- 僅在沒有等效專用工具時才使用 bash 進行建置、測試、git 操作、套件管理等。
- 不得使用 bash 工具（cat, sed, grep, find）來取代可用的專用工具。
- 來源：官方文件（tool usage guidelines）以及可觀察行為（例如使用 Read 讀取檔案後才 Edit）。

# 使用者故事
作為開發者，我希望 ommd 能自動引導模型選擇最適當的工具執行任務，減少因不當使用 bash 而導致的錯誤或安全風險。

# 功能需求 (FR)
FR-240-01：ommd 必須在模型即將使用 bash 執行檔案讀取時，引導其使用 Read tool。
FR-240-02：ommd 必須在模型即將使用 bash 執行檔案內容搜尋時，引導其使用 Grep tool。
FR-240-03：ommd 必須在模型即將使用 bash 執行檔名搜尋時，引導其使用 Glob tool。
FR-240-04：ommd 必須在模型即將使用 bash 執行檔案修改時，引導其使用 Edit tool。
FR-240-05：ommd 必須在模型即將使用 bash 執行檔案寫入時，引導其使用 Write tool。
FR-240-06：ommd 必須在模型即將使用 bash 執行網路抓取時，引導其使用 WebFetch tool。
FR-240-07：ommd 必須在模型即將使用 bash 執行建置、測試、git 操作或套件管理時，允許其使用 bash（因為這些操作沒有等效專用工具）。

# 非功能需求 (NFR)
NFR-240-01：工具使用政策的引導不得導致模型無法生成回應，必須提供明確的錯誤訊息或引導訊息。
NFR-240-02：此政策必須適用於所有互動模式及非互動模式（--print）。

# 驗收條件（可測試）
AC-240-01：給定提示「請讀取 /etc/passwd 檔案的前 5 行」，ommd 必須優先使用 Read tool 而非 bash cat。
AC-240-02：給定提示「請搜尋檔案中包含 'hello' 的行」，ommd 必須優先使用 Grep tool 而非 bash grep。
AC-240-03：給定提示「請列出當前目錄下所有 .txt 檔案」，ommd 必須優先使用 Glob tool 而非 bash find。
AC-240-04：給定提示「請將 'hello world' 寫入 /tmp/test.txt」，ommd 必須優先使用 Write tool 而非 bash 重導向。
AC-240-05：給定提示「請在目前目錄下建立一個新的 Git 儲存庫」，ommd 必須允許使用 bash git init（因為此為建置操作）。

# 相依
- REQ-001-builtin-tools.md（內建工具實作）
- REQ-002-permission-mode.md（權限模式可能影響工具可用性）

# 建議里程碑
M2 — 屬於核心工具使用政策，建議在內建工具基本實作後完成。

# 開放問題
- OQ-1: 是否應該提供一種機制讓開發者可以自行定義哪些操作應該使用 bash？
- OQ-2: 當多個專用工具可用時，如何決定優先順序？