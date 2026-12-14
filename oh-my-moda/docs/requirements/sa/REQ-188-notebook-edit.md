# 功能說明

Claude Code 提供內建 **NotebookEdit 工具**，針對 Jupyter Notebook（`.ipynb`）檔案的單一儲格（cell）進行修改。支援三種模式：`replace`（預設，覆寫儲格來源並清除執行計數與輸出）、`insert`（在目標儲格後插入新儲格；若未指定 `cell_id` 則插入至檔案開頭；需指定 `cell_type`）、`delete`（刪除指定儲格）。工具會拒絕非 UTF-8 編碼的 `.ipynb` 檔案，並需要 `Edit` 權限（權限規則採用 `Edit(...)` 路徑格式，例如 `Edit(notebooks/**)`）。

# Claude Code 行為要點（來源：https://code.claude.com/docs/en/tools-reference（2026-12-05 讀取））

- 作用於單一 `.ipynb` 檔案的單一儲格，透過 `cell_id` 定位目標儲格。
- 三種操作模式：
  - `replace`：預設行為，覆寫儲格的 `source` 欄位，並將 code cell 的 `execution_count` 設為 null、`outputs` 清空。
  - `insert`：在目標儲格之後插入新儲格；若未提供 `cell_id` 則插入至檔案開頭；必須指定 `cell_type`（如 `"code"`、`"markdown"`）。
  - `delete`：刪除指定 `cell_id` 對應的儲格。
- 拒絕非 UTF-8 編碼的 `.ipynb` 檔案。
- 權限：需要 `Edit` 權限，權限規則採用 glob 路徑格式（如 `Edit(notebooks/**)`）。
- ommd 目前未實作此工具，亦無 `.ipynb` 解析與儲格編輯能力。

# ommd 現況（2026-12-05 實測）

- `crates/oh-my-moda-agent/src/tool/` 無 NotebookEdit 相關實作。
- `permission_rules.rs` 的 `KNOWN_TOOLS` 已含 `notebookedit` / `notebookread` token，但無工具實作。
- 無 TUI 為 NotebookEdit 工具的呈現與結果渲染。
- 無法讀取或修改 `.ipynb` 檔案的內部結構。

# 本 REQ 規格化 ommd 對齊

內建 NotebookEdit 工具、支援 replace/insert/delete 三種模式、強制 UTF-8 檢查、依照 Edit 權限規則進行權限檢查、提供 TUI 呈現與結果回傳。

# 使用者故事

作為資料科學家，我希望在使用 Jupyter Notebook 進行探索性資料分析時，能透過 ommd 直接修改筆記本中的特定儲格（例如更改程式碼、更新說明文字），而不需要離開終端開啟外部編輯器或重新載入整個 notebook。

# 功能需求 (FR)

- FR-188-01（工具定義）：新增內建 `NotebookEditTool`（`crates/oh-my-moda-agent/src/tool/notebook_edit_tool.rs`）。輸入 schema：`cell_id`（string？）、`operation`（列舉：replace、insert、delete）、`source`（僅在 replace 時提供，字串）、`cell_type`（僅在 insert 時提供，如 "code"、"markdown"）。
- FR-188-02（讀取與寫入）：工具先讀取目標 `.ipynb` 檔案，驗證為有效 UTF-8 且符合 Jupyter notebook 格式（版本不限），然後依 operation 對儲格陣列進行修改，最後寫回同一檔案（覆寫）。
- FR-188-03（替換模式）：`operation: "replace"` 時，若提供 `cell_id` 並存在於 notebook 中，則覆寫該儲格的 `source` 欄位為輸入的 `source` 字串，並將 code cell 的 `execution_count` 設為 null、`outputs` 設為空陣列；若儲格非 code cell，則僅更新 `source`（markdown cell 的 source）。
- FR-188-04（插入模式）：`operation: "insert"` 時，若提供 `cell_id` 則在該儲格之後插入新儲格；若未提供 `cell_id` 則插入至檔案開頭；新儲格的 `cell_type` 必須由輸入的 `cell_type` 決定；`source` 可選（預設空字串）；其他欄位（如 `metadata`、`execution_count`、`outputs`）依 Jupyter 格式初始化為預設值。
- FR-188-05（刪除模式）：`operation: "delete"` 時，移除指定 `cell_id` 對應的儲格；若 `cell_id` 不存在則回 error result。
- FR-188-06（UTF-8 檢查）：在讀取檔案前先驗證為有效 UTF-8 位元組序列；若驗證失敗則回 error result，訊息含 “invalid UTF-8” 字樣。
- FR-188-07（權限檢查）：工具呼叫時依據目標檔案的路徑評估 `Edit` 權限規則（例如 `Edit(notebooks/**)`）；未通過則回 error result，訊息含權限被拒絕。
- FR-188-08（TUI 呈現）：工具呼叫結果顯示為 `● NotebookEditTool(<operation>)`（單行、截斷），結果以 `⎿` 縮排顯示前幾行＋`… +N lines`（例如顯示 modified 檔案的路徑與受影響的儲格數）。
- FR-188-09（結果結構）：回傳結構化 JSON，包含 `path`（檔案路徑）、`operation`、`cell_id`（若適用）、`success`（布林值）。
- FR-188-10（非互動模式）：`-p` 模式下，工具仍可執行並回傳結構化結果（JSON）。
- FR-188-11（權限）：`NotebookEditTool` 需要 `Edit` 權限（讀取類語意實際為讀取＋寫取）；`KNOWN_TOOLS` 新增 `notebookedit` token（已存在）；`deny` 規則可整體停用。
- FR-188-12（subagent）：subagent 內觸發 NotebookEdit 工具時，結果冒泡至主 session TUI 上呈現（與 permission prompt 同通道）。
- FR-188-13（hooks）：`PreToolUse` matcher 可匹配 `NotebookEditTool`（沿用現有 hook 機制）。

# 非功能需求

- NFR-188-01：不破壞對話流——工具執行期間，渲染不閃爍、不遺失已輸入內容；結果回傳後 TUI 狀態（status line、計畫等）完整恢復。
- NFR-188-02：效能——讀取與寫取普通大小的 `.ipynb` 檔案（少於 5MB）應在 1 秒內完成。
- NFR-188-03：不新增重依賴——僅使用標準庫的 JSON 解析（serde_json）或簡易自行解析，不依賴外部 notebook 庫。
- NFR-188-04：錯誤訊息明確：於驗證失敗、權限不足、儲格不存在等情況下，回傳 error result 並提供具體原因字串。

# 非目標（本 REQ 不做）

- 多重儲格一次性編輯（如批次替換所有 markdown 儲格）。
- Jupyter notebook 的執行與輸出捕獲（僅靜態編輯）。
- 複雜的 notebook 格式升級或降級（保留原始版本）。
- 協作編輯或即時共享功能。

# 驗收條件（可測試）

- AC-188-01：建立一個簡易的 `test.ipynb`，含一個 code cell（source: `"print('hello')"`）。呼叫 `NotebookEditTool({operation: "replace", cell_id: "<該 cell 的 id>", source: "print('world')"})` → TUI 顯示工具標題，結果以 `⎿` 縮排顯示檔案路徑與「已更新 1 個儲格」等訊息；檔案儲格 source 已變更為 `"print('world')"，execution_count 為 null，outputs 為空。
- AC-188-02：對同一 notebook 呼叫 `NotebookEditTool({operation: "insert", cell_type: "markdown", source: "# 新說明"})`（未提供 `cell_id`） → 新增一個 markdown 儲格於檔案開頭，source 為 `"# 新說明"`。
- AC-188-03：對不存在的 `cell_id` 呼叫 replace 操作 → 回傳 error result，訊息含 “cell not found” 字樣。
- AC-188-04：提供非 UTF-8 位元組序列的假 `.ipynb` 檔案 → 工具回傳 error result，訊息含 “invalid UTF-8” 字樣。
- AC-188-05：設定 `Edit` 權限規則為 `Edit(notebooks/**)` 並將目標檔案放外於此路徑 → 權限被拒絕，回傳 error result。
- AC-188-06：`-p` 模式下呼叫 NotebookEditTool → 回傳 JSON 結果（含 path、operation、success），無 panic、無掛起。
- AC-188-07：`Permission.deny` 加入 `NotebookEditTool` → 呼叫被拒（沿用 deny 路徑）；未 deny → 無 permission prompt。
- AC-188-08：subagent 內觸發 NotebookEditTool → 結果出現在主 session TUI；主 session 完成後 subagent 收到結果並繼續。

# 開放問題

- OQ-1【Lead】：是否應該支援同時修改多個儲格（例如提供儲格陣列與對應操作）？建議 v1 單一儲格，未來擴充。
- OQ-2【PM】：是否應該支援 `cell_id` 由正則表達式或範圍指定？建議暫不實作，僅支援具體 `cell_id`。
- OQ-3【Lead】：對於 markdown 儲格的 replace 操作，是否應該保留原有的 `metadata`？建議保留。

# 相依

- REQ-001（內建工具框架）
- REQ-154（互動 TUI／回合渲染）
- REQ-153（權限模式）
- REQ-116（deny 規則驗證）
- 程式碼：`crates/oh-my-moda-agent/src/tool/notebook_edit_tool.rs`（新）、`crates/oh-my-moda-cli`（TUI 呈現、檔案讀寫與 JSON 解析）、`crates/oh-my-moda-config`（無額外設定需求）、`crates/oh-my-moda-config/src/permission_rules.rs`（token 已存在）。

# 建議里程碑

待 PM 裁決（建議 M3，與 REQ-186／REQ-187 同批）。本 REQ 為規格，不構成實作授權；派工由 Lead 决定。

# 變更紀錄

- 2026-12-07：初版。來源：使用者指示巡檢並挑選未有 REQ 的功能區。CC 行為依 code.claude.com/docs/en/tools-reference（NotebookEdit 工具節：2026-12-05 讀取）。ommd 現況：無 NotebookEdit 工具實作、有 token 但無實作、無 .ipynb 解析能力。