# 功能說明
Claude Code 2.1.327 起，`/status` 新增一份診斷清單（diagnostics list）：列出損壞的 agent、skill、command、output style 檔案、keybinding 設定錯誤、不可用的沙箱、被忽略的 permission settings，以及永遠不會匹配的 hook matcher。本 REQ 規範 ommd `/status` 中對應的診斷區塊。

# Claude Code 行為（來源）
Claude Code 2.1.327（2026-11-17）changelog，Added 節，逐字原文：

> Added a list in /status of broken agent, skill, command and output style files, keybinding errors, an unavailable sandbox, ignored permission settings and hook matchers that never match

【來源: https://code.claude.com/docs/en/changelog（2.1.327, 2026-11-17）】

補充脈絡（不改寫來源語意）：
- 來源未規範診斷的觸發時機（開啟時即時跑 vs 背景快取）、各項檢查的失敗隔離行為、以及輸出的呈現格式；這些列為開放問題，不自行發明。
- 來源未說明「被忽略的 permission settings」的判定層級（managed／user／project 之間的覆蓋關係）；本 REQ 僅要求「能指出存在被忽略的項目」，判定細節列為開放問題。
- ommd 已有 `/status`（REQ-097）與 `ommd doctor` 相近概念的開放空間；本 REQ 只涵蓋 `/status` 診斷清單，不擴張到 CLI doctor 子命令。

# 使用者故事
作為 ommd 使用者，我希望 `/status` 直接告訴我「哪些設定檔壞了、哪些設定被忽略了、哪些 hook 永遠不會被觸發」，而不是等到功能莫名不生效時才逐檔排查，以便快速修復設定。

# 功能需求 (FR)
- FR-127-01：`/status` 必須新增診斷區塊（名稱不限，例如 `Diagnostics`），至少涵蓋下列八類問題，每類各自成列或分組：
  1. 損壞的 agent 定義檔（無法解析／缺必要欄位）
  2. 損壞的 skill 檔
  3. 損壞的 slash command 檔
  4. 損壞的 output style 檔
  5. keybinding 設定錯誤（無法解析、未知 context、衝突等可靜態判定者）
  6. 沙箱（sandbox）不可用（需求已啟用但環境不支援，或初始化失敗）
  7. 被忽略的 permission settings（設定檔存在但因層級覆蓋／格式錯誤而未生效者）
  8. 永遠不會匹配的 hook matcher（靜態比對：matcher 字串無法匹配任何已宣告的 hook 事件名或工具名）
- FR-127-02：每個列出的問題必須附帶：問題類別、來源檔案路徑（或設定層級）、錯誤摘要（一行）。不得只顯示「有錯誤」而無定位資訊。
- FR-127-03：八類檢查必須互相隔離——單一類別或單一檔案的檢查失敗，不得影響其他類別的結果顯示；失敗的檢查本身顯示為「檢查失敗」而非靜默略過。
- FR-127-04：診斷為唯讀操作：不得修改、修復或刪除任何被檢查的檔案或設定。
- FR-127-05：診斷輸出不得包含機密值：permission／env 類問題可顯示鍵名與來源層級，不得回顯 token、密碼、金鑰內容。
- FR-127-06：當全部檢查通過時，診斷區塊必須顯示明確的「無異常」訊息，不得留白或不顯示區塊。

# 非功能需求
- NFR-127-01：`/status` 開啟不得因診斷阻塞；診斷可於背景執行並漸進顯示，或以快取結果先顯示再更新；來源未保證時限，故僅要求「不阻塞 UI」，不寫死秒數。
- NFR-127-02：診斷不得在一般會話中持續輪詢；至少在 `/status` 開啟時計算（或採 TTL 快取），不得為此新增常駐背景行程。
- NFR-127-03：檢查邏輯必須容忍不存在/空的設定目錄（新安裝環境），不得拋致命錯誤。

# 驗收條件（可測試）
- AC-127-01：在 fixture 設定目錄放置一個語法錯誤的 agent 檔 → `/status` 診斷區列出該檔路徑與錯誤摘要。
- AC-127-02：放置無法解析的 keybindings 設定 → 列出 keybinding 錯誤；修復後該項消失。
- AC-127-03：宣告一個 matcher 為不可能匹配任何工具名的 hook（例如未包含於任何已知工具名的隨機字串）→ 列出該 matcher；將 matcher 改為 `*` 後消失。
- AC-127-04：permission settings 中放一個會被更高層級覆蓋的項目 → 列出「被忽略」及其來源層級。
- AC-127-05：所有類別皆無問題 → 顯示明確「無異常」訊息。
- AC-127-06：人為讓某一類檢查拋錯（如不可讀的目錄權限）→ 其他類別結果照常顯示，該類別顯示「檢查失敗」。
- AC-127-07：診斷執行前後，被檢查檔案的 mtime／內容不變（唯讀驗證）。

# 開放問題（待確認，不自行決定）
- 診斷結果的執行時機與快取策略（每次開啟即時算 vs TTL 快取）？
- 「被忽略的 permission settings」的判定層級與優先序規則以哪份規格為準（managed/project/user/local）？
- hook matcher 靜態不可匹配的判定邊界：正規表達式 matcher、MCP 工具名（動態）是否納入，或僅比對內建工具名？
- 診斷區與 `claude doctor`（2.1.331 新增 API connectivity 段）的分工：哪些屬於 `/status`、哪些屬於 doctor？ommd 是否實作 doctor 子命令？
- "sandbox 不可用" 的判定來源（OS 能力偵測 vs 設定請求 vs 實際啟動失敗）。

# 相依
- REQ-097-status-command.md（診斷區塊掛載點）
- REQ-078-keybindings.md（keybinding 檢查對象）
- REQ-004-hooks.md、REQ-030-hooks.md（hook matcher 檢查對象）
- REQ-011-config-layers.md（被忽略 permission settings 的層級判定）
- REQ-013-tool-allowlist.md（permission 設定面）

# 建議里程碑
M3 — 依附 REQ-097（/status）落地；純診斷性質，不阻塞核心功能。
