# 功能說明
Claude Code 2.1.326 起，當一個外掛（plugin）的 `plugin.json` 含有格式錯誤的欄位（例如 `author` 或 `homepage`）而該欄位被忽略時，`/plugin` 與 `claude plugin list` 會顯示一則提示（note），告知使用者該欄位被忽略了。本 REQ 規範 ommd 對應的「manifest 欄位被忽略時的提示」行為。

# Claude Code 行為（來源）
Claude Code 2.1.326（2026-11-16）changelog，Added 節，逐字原文（行內 code 的換行已正規化）：

> Added a note in
> /plugin
> and
> claude plugin list
> when a malformed
> plugin.json
> field such as
> author
> or
> homepage
> is ignored

【來源: https://code.claude.com/docs/en/changelog（2.1.326, 2026-11-16）】

補充脈絡（不改寫來源語意）：
- 來源只明示：(1) 觸發條件是 `plugin.json` 中有格式錯誤的欄位；(2) 該欄位被忽略（ignored，而非讓整個 plugin 載入失敗）；(3) 提示出現在兩個位置：`/plugin` 與 `claude plugin list`；(4) 來源點名 `author`、`homepage` 為「such as」類型的例子，非窮舉。
- 來源未說明：「malformed」的判定標準（型別錯誤？缺必填子欄位？值不符 schema？）、哪些欄位屬於「可被忽略」的集合（與哪些欄位錯誤會導致整個 manifest 拒載、即 REQ-063 `validate` 的行為如何切分）、提示的呈現形式（一行？分組？）、提示是一次性還是常駐、是否出現在 `plugin validate` 或 `plugin install` 輸出中。這些列為開放問題，不自行發明。
- 本 REQ 處理的是「載入時忽略壞欄位＋提示」，與 REQ-063 `plugin validate` 的「驗證並回報」、REQ-135／REQ-136 的 validate 輸出擴充是不同介面：本 REQ 不要求 `validate` 改變其行為。
- 本 REQ 不涉及 marketplace manifest（`marketplace.json`）；若同一行為適用於 marketplace manifest，列為開放問題。

# 使用者故事
作為外掛作者／使用者，我希望當 `plugin.json` 裡某個選填欄位寫壞了、被系統忽略時，`/plugin` 與 `plugin list` 直接告訴我哪個欄位被忽略，而不是靜默吞掉——這樣我能修正 manifest，而不必等到功能不正常才去懷疑設定。

# 功能需求 (FR)
- FR-139-01：載入外掛 manifest 時，若某個欄位格式錯誤且該欄位屬於「可忽略」集合，系統必須忽略該欄位（不中止載入），並記錄一筆「欄位被忽略」事件，包含：plugin 名稱、欄位名、檔案路徑、錯誤摘要。
- FR-139-02：`/plugin`（TUI 的外掛清單／詳情列）必須對有被忽略欄位的外掛顯示提示，指出被忽略的欄位；提示不得遮蔽或取代外掛的正常資訊。
- FR-139-03：`claude plugin list`（ommd 對應命令）必須對同一外掛顯示一致的提示（相同的欄位集合與錯誤摘要），確保 TUI 與 CLI 兩個介面不會一個講有一個不講。
- FR-139-04：提示必須能指出具體欄位（如 `author`、`homepage`）與檔案路徑；不得只顯示「manifest 有問題」這類無法定位的訊息。
- FR-139-05：提示的產生必須是確定性的：同一 manifest 每次載入產生相同的被忽略欄位集合（跨次執行一致），不得因快取狀態而出現/消失差異（快取可以，但內容必須等效）。
- FR-139-06：被忽略欄位不得影響其餘合法欄位的生效（作者名壞掉不應讓 version、dependencies 等合法欄位失效）。

# 非功能需求
- NFR-139-01：壞欄位的偵測與提示產生不得顯著增加外掛載入時間；解析為單次掃描、O(欄位數)。
- NFR-139-02：提示訊息不得包含 manifest 中與錯誤欄位無關的內容；若錯誤訊息引用欄位值，須避免原樣回顯過長的值（截斷至合理長度，如 200 字元）。
- NFR-139-03：提示不得改變外掛的載入判定與任何退出碼；本功能為純資訊性輸出。

# 驗收條件（可測試）
- AC-139-01：fixture plugin 的 manifest 含格式錯誤的 `author`（例如 `author` 為非預期型別）且其餘欄位合法 → 外掛正常載入；`/plugin` 與 `plugin list` 皆顯示該 plugin 的提示，指出 `author` 被忽略。
- AC-139-02：同一 fixture 錯誤擴大為 `author` 與 `homepage` 皆錯誤 → 兩個欄位皆被列入提示。
- AC-139-03：fixture 的 manifest 完全合法 → 兩處介面皆不顯示此類提示。
- AC-139-04：被忽略欄位所在 plugin 的其他合法欄位（如 `version`）行為不受影響（例如 `plugin list` 顯示正確版本）。
- AC-139-05：`/plugin` 與 `plugin list` 對同一 fixture 顯示的被忽略欄位集合一致。
- AC-139-06：壞欄位的提示不洩漏無關欄位值；過長的欄位值被截斷顯示。

# 開放問題（待確認，不自行決定）
- 「malformed」的判定標準：型別不符、缺少必要子欄位、列舉值不符、還是 JSON Schema 驗證失敗？判定依據為何？
- 「可忽略欄位」與「致命欄位」的切分：哪些欄位壞掉只忽略+提示（如 `author`、`homepage`），哪些導致整個 manifest 被拒絕（走 `plugin validate`／安裝失敗路徑）？切分規則由誰維護？
- 提示的呈現形式：一行文字、獨立區塊、或併入既有 warning 區？TUI 與 CLI 是否同一格式？
- 提示是每次啟動/每次列出都顯示，還是僅首次出現後標記為已見？是否需要「已讀」狀態？
- marketplace manifest（若 ommd 有）的同名欄位是否適用相同提示？
- 提示是否也應出現在 `plugin validate`、`plugin install`、`plugin list --json`（機器可讀形式）？若 `list --json` 增加欄位，欄位命名為何？
- 與 REQ-063 `validate` 的錯誤分級（error vs warning）如何對齊；本提示是否等於 validate 的 warning 等級？

# 相依
- REQ-063-plugin-command.md（plugin 載入與 `plugin list`／`/plugin` 主體；本 REQ 的提示掛載點）
- REQ-132-plugin-validate-ts-hooks.md、REQ-133-plugin-validate-bin-warning.md（同屬 plugin 載入/驗證面的提示家族，須一致的措辭與分級）
- REQ-135-plugin-optional-dependencies.md（同樣涉及 manifest 解析的錯誤路徑）
- REQ-138-plugin-builtin-tab.md（同批 plugin 面）

# 建議里程碑
M2 — 隨外掛管理面（REQ-063／REQ-131／REQ-132／REQ-133／REQ-135／REQ-136／REQ-138）同批實作；實際排程由 PM 依 backlog 決定。
