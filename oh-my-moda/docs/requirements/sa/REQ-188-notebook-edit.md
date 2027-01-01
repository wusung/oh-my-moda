# 功能說明

Claude Code 提供內建 **NotebookEdit 工具**，針對 Jupyter Notebook（`.ipynb`）檔案的單一儲格（cell）進行修改。支援三種模式：`replace`（預設，覆寫儲格來源並清除執行計數與輸出）、`insert`（在目標儲格後插入新儲格；若未指定 `cell_id` 則插入至檔案開頭；需指定 `cell_type`）、`delete`（刪除指定儲格）。工具會拒絕非 UTF-8 編碼的 `.ipynb` 檔案，並需要 `Edit` 權限（權限規則採用 `Edit(...)` 路徑格式，例如 `Edit(notebooks/**)`；`NotebookEdit(...)` 規則視為 `Edit(...)` 的別名）。

# Claude Code 行為要點（來源：https://code.claude.com/docs/en/tools-reference，NotebookEdit tool behavior 節；2026-12-31 查證）

- 工具名稱：`NotebookEdit`（權限規則、subagent 工具清單、hook matcher 皆以此名稱）。
- 作用於單一 `.ipynb` 檔案的單一儲格，透過 `cell_id` 定位目標儲格；沒有 `cell_id` 的舊格式儲格以 `cell-<index>` 定位（index 從 0 起算，ommd 裁決，見 backlog SA-188）。
- 輸入參數：
  - `notebook_path`（string，檔案路徑，必填）：要編輯的 notebook 路徑。
  - `cell_id`（string，儲格 id）：目標儲格的 id；`insert` 時新儲格插在此儲格之後，省略則插至檔案開頭。
  - `new_source`（string，新內容）：`replace` 時為新的 cell source；`delete` 時忽略。
  - `cell_type`（列舉 `"code"`、`"markdown"`，儲格類型）：`insert` 時必須，否則忽略。
  - `edit_mode`（列舉 `replace`、`insert`、`delete`，編輯模式，預設 `replace`）。
- 必填條件：`notebook_path` 必填；`insert` 時 `cell_type` 必填；`replace` 時須提供 `new_source`（官方文件未列出具體 required 清單，以上依行為對應；參數名稱與 ommd SA-188-2-swe-ommd 試跑實作一致）。
- 三種操作模式：
  - `replace`：預設行為，覆寫儲格的 `source` 欄位，並將 code cell 的 `execution_count` 設為 null、`outputs` 清空。
  - `insert`：在目標儲格之後插入新儲格；若未提供 `cell_id` 則插入至檔案開頭；必須指定 `cell_type`（如 `"code"`、`"markdown"`）。
  - `delete`：刪除指定 `cell_id` 對應的儲格。
- 拒絕非 UTF-8 編碼的 `.ipynb` 檔案；只接受 `.ipynb` 副檔名。
- 權限：需要 `Edit` 權限，權限規則採用 glob 路徑格式（如 `Edit(notebooks/**)`）；`NotebookEdit(...)` 規則視為 `Edit(...)` 的別名，語意相同；permission 模式照常適用（需 Edit 權限、照權限模式詢問）；plan 模式拒絕。

# ommd 現況（2026-12-31，讀 main 的程式）

- 工具已實作：`oh-my-moda-agent/src/tool/notebook_edit.rs`、`notebook_edit/plan.rs`。
- PostToolUse hook 的 `updatedToolOutput` 對 `NotebookEdit` 不生效，只印出不支援的警告（`oh-my-moda-agent/src/loop_/post_tool_hook/rewrite.rs:104-112`），不符 FR-188-13（待實作，另立項目）。
- `replace` 沒有 `cell_id` 時回錯誤（`notebook_edit/plan.rs:117`），與 CC 一致。

# 原始現況（2026-12-05 實測，已過時）

- `crates/oh-my-moda-agent/src/tool/` 無 NotebookEdit 相關實作。
- `permission_rules.rs` 的 `KNOWN_TOOLS` 已含 `notebookedit` / `notebookread` token，但無工具實作。
- 無 TUI 為 NotebookEdit 工具的呈現與結果渲染。
- 無法讀取或修改 `.ipynb` 檔案的內部結構。

# 本 REQ 規格化 ommd 對齊

內建 NotebookEdit 工具、支援 replace/insert/delete 三種模式、強制 UTF-8 檢查、依照 Edit 權限規則進行權限檢查、提供 TUI 呈現與結果回傳。

# 使用者故事

作為資料科學家，我希望在使用 Jupyter Notebook 進行探索性資料分析時，能透過 ommd 直接修改筆記本中的特定儲格（例如更改程式碼、更新說明文字），而不需要離開終端開啟外部編輯器或重新載入整個 notebook。

# 功能需求 (FR)

- FR-188-01（工具定義）：新增內建 NotebookEdit 工具（`crates/oh-my-moda-agent/src/tool/notebook_edit.rs`）。工具名稱 `NotebookEdit`（與 Claude Code 相同）。輸入 schema：
  - `notebook_path`（string，檔案路徑，必填）：要編輯的 `.ipynb` 路徑。
  - `cell_id`（string，儲格 id）：目標儲格的 `cell_id`；`insert` 時新儲格插在此儲格之後，省略則插至檔案開頭；`cell-<index>`（index 從 0 起算）只能指向沒有 `id` 的舊格式儲格；有 `id` 的儲格不能用 `cell-<index>` 定位。
  - `new_source`（string，新內容）：`replace` 時為新的 cell source；`delete` 時忽略。
  - `cell_type`（列舉 `"code"`、`"markdown"`，儲格類型）：`insert` 時必填，否則忽略。
  - `edit_mode`（列舉 `replace`、`insert`、`delete`，編輯模式，預設 `replace`）。
  - 必填：`notebook_path`；`insert` 時 `cell_type` 亦必填；`replace` 時須提供 `new_source`（官方文件未列出具體 required 清單，以上依行為對應；參數名稱與 ommd SA-188-2-swe-ommd 試跑實作一致；來源：https://code.claude.com/docs/en/tools-reference，NotebookEdit tool behavior 節，2026-12-31 查證）。
- FR-188-02（讀取與寫入）：工具先讀取目標 `.ipynb` 檔案，驗證為有效 UTF-8 且符合 Jupyter notebook 格式（版本不限），只接受 `.ipynb` 副檔名，然後依 operation 對儲格陣列進行修改，最後以「寫入暫存檔＋改名（rename）」的原子方式寫回同一檔案，不直接覆寫原檔。
- FR-188-03（替換模式）：`edit_mode: "replace"` 必須提供 `cell_id`；省略時回錯誤、檔案不變（CC 2.1.357 訊息 `Cell ID must be specified when not inserting a new cell.`，省略 `edit_mode` 時相同；實測 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-rulings/out/nb_replace_nocell.txt`、`nb_nomode_nocell.txt`）。存在時覆寫該儲格的 `source`，寫成單一字串（不拆成行陣列）；code cell 的 `execution_count` 設為 null、`outputs` 設為空陣列。
- FR-188-04（插入模式）：`edit_mode: "insert"` 時，若提供 `cell_id` 則在該儲格之後插入新儲格；若未提供 `cell_id` 則插入至檔案開頭；新儲格的 `cell_type` 必須由輸入的 `cell_type` 決定；`new_source` 可選（預設空字串）；其他欄位（如 `metadata`、`execution_count`、`outputs`）依 Jupyter 格式初始化為預設值。
- FR-188-05（刪除模式）：`edit_mode: "delete"` 時，移除指定 `cell_id` 對應的儲格；若 `cell_id` 不存在則回 error result。
- FR-188-06（UTF-8 檢查）：在讀取檔案前先驗證為有效 UTF-8 位元組序列；若驗證失敗則回 error result，訊息含 “invalid UTF-8” 字樣。
- FR-188-07（權限檢查）：工具呼叫時依據目標檔案的路徑評估 `Edit` 權限規則（例如 `Edit(notebooks/**)`）；未通過則回 error result，訊息含權限被拒絕。
- FR-188-08（TUI 呈現）：工具呼叫結果顯示為 `● NotebookEdit(<notebook 路徑>)`（單行、截斷），結果以 `⎿` 縮排顯示前幾行＋`… +N lines`（例如顯示 modified 檔案的路徑與受影響的儲格數）。
- FR-188-09（結果結構）：回傳結構化 JSON，包含 `path`（檔案路徑）、`operation`、`cell_id`（若適用）、`success`（布林值）。
- FR-188-10（非互動模式）：`-p` 模式下，工具仍可執行並回傳結構化結果（JSON）。
- FR-188-11（權限）：`NotebookEdit` 需要 `Edit` 權限（讀取類語意實際為讀取＋寫取）；`KNOWN_TOOLS` 新增 `notebookedit` token（已存在）；`deny` 規則可整體停用。
- FR-188-12（subagent）：subagent 內觸發 NotebookEdit 工具時，結果冒泡至主 session TUI 上呈現（與 permission prompt 同通道）。
- FR-188-13（hooks）：`PreToolUse`、`PostToolUse` matcher 以 `NotebookEdit` 匹配。`PostToolUse` 的 `updatedToolOutput` 取代模型看到的結果（https://code.claude.com/docs/en/hooks ，2026-12-31 讀取）；**待實作**。
- FR-188-14（路徑圍欄與 hook 一致性）：NotebookEdit 對工作目錄圍欄（僅限工作目錄內路徑）、worktree 限制（worktree 內只能操作該 worktree 的檔案）、受保護路徑（如 `.git`、敏感設定檔）的檢查，以及 `PreToolUse`／`PostToolUse` hook 的觸發與輸入欄位，與 `Edit` 工具完全一致；不另建一套規則。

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

- AC-188-01：建立一個簡易的 `test.ipynb`，含一個 code cell（source: `"print('hello')"`）。呼叫 `NotebookEdit({edit_mode: "replace", cell_id: "<該 cell 的 id>", new_source: "print('world')"})` → TUI 顯示工具標題，結果以 `⎿` 縮排顯示檔案路徑與「已更新 1 個儲格」等訊息；檔案儲格 source 已變更為 `"print('world')"，execution_count 為 null，outputs 為空。
- AC-188-02：對同一 notebook 呼叫 `NotebookEdit({edit_mode: "insert", cell_type: "markdown", new_source: "# 新說明"})`（未提供 `cell_id`） → 新增一個 markdown 儲格於檔案開頭，new_source 為 `"# 新說明"`。
- AC-188-03：`replace` 指定不存在的 `cell_id` → error result，訊息含 “cell not found”；省略 `cell_id` → error result，檔案不變。
- AC-188-04：提供非 UTF-8 位元組序列的假 `.ipynb` 檔案 → 工具回傳 error result，訊息含 “invalid UTF-8” 字樣。
- AC-188-05：設定 `Edit` 權限規則為 `Edit(notebooks/**)` 並將目標檔案放外於此路徑 → 權限被拒絕，回傳 error result。
- AC-188-06：`-p` 模式下呼叫 NotebookEdit → 回傳 JSON 結果（含 path、operation、success），無 panic、無掛起。
- AC-188-07：`Permission.deny` 加入 `NotebookEdit`（或等價的 `NotebookEdit(...)`，視為 `Edit(...)` 別名） → 呼叫被拒（沿用 deny 路徑）。未 deny → **需要 Edit 權限，照權限模式詢問**（Manual 需核准，Auto/Plan/DontAsk 依各自模式規則），不得以「未 deny 即無 prompt」略過。
- AC-188-08：subagent 內觸發 NotebookEdit → 結果出現在主 session TUI；主 session 完成後 subagent 收到結果並繼續。
- AC-188-09：不提供 `cell_id` 且 notebook 內有舊格式儲格（無 id）→ 以 `cell-<index>`（index 從 0 起算）定位，操作正常。對照：同一儲格有 `id` 時用 `cell-<index>` → `cell not found`。
- AC-188-14：`replace` 多行 `new_source` 後，檔案中該儲格的 `source` 是字串。
- AC-188-15：PostToolUse hook 對 NotebookEdit 回結構符合的 `updatedToolOutput` → 模型收到取代後的內容。對照：不回該欄位 → 收到原結果。
- AC-188-10：目標副檔名非 `.ipynb` → 工具回 error result，訊息含「Not a .ipynb file」字樣，不寫入檔案。
- AC-188-11：寫入成功後 → 檢查原檔已被替換，且不殘留暫存檔（暫存檔＋改名原子寫入）。
- AC-188-12：`plan` 模式下呼叫 NotebookEdit → 拒絕，回 error result，不建立子代理／不執行編輯。
- AC-188-13：工作目錄圍檔、worktree 限制、受保護路徑、PreToolUse／PostToolUse hook → 與 Edit 工具行為一致（例如路徑在工作目錄外 → 權限提示；worktree 外路徑 → 拒絕；受保護路徑 → 拒絕；PreToolUse 以 `NotebookEdit` 匹配；只寫 `Edit` 的 matcher 不匹配）。

# 開放問題

- OQ-1【Lead】：是否應該支援同時修改多個儲格（例如提供儲格陣列與對應操作）？建議 v1 單一儲格，未來擴充。
- OQ-2【PM】：是否應該支援 `cell_id` 由正則表達式或範圍指定？建議暫不實作，僅支援具體 `cell_id`。
- OQ-3【Lead】：對於 markdown 儲格的 replace 操作，是否應該保留原有的 `metadata`？建議保留。

# 相依

- REQ-001（內建工具框架）
- REQ-154（互動 TUI／回合渲染）
- REQ-153（權限模式）
- REQ-116（deny 規則驗證）
- 程式碼：`crates/oh-my-moda-agent/src/tool/notebook_edit.rs`、`crates/oh-my-moda-cli`（TUI 呈現、檔案讀寫與 JSON 解析）、`crates/oh-my-moda-config`（無額外設定需求）、`crates/oh-my-moda-config/src/permission_rules.rs`（token 已存在）。

# 建議里程碑

待 PM 裁決（建議 M3，與 REQ-186／REQ-187 同批）。本 REQ 為規格，不構成實作授權；派工由 Lead 决定。

# 變更紀錄

- 2026-12-31：FR-188-03 依 CC 2.1.357 實測改為 `replace` 必須有 `cell_id`；`updatedToolOutput` 依 lead 裁決照 CC。
- 2026-12-07：初版。來源：使用者指示巡檢並挑選未有 REQ 的功能區。CC 行為依 code.claude.com/docs/en/tools-reference（NotebookEdit 工具節：2026-12-05 讀取）。ommd 現況：無 NotebookEdit 工具實作、有 token 但無實作、無 .ipynb 解析能力。
- 2026-12-31：依 lead 指示修訂。FR-188-01 輸入 schema 改為與 Claude Code 對齊（notebook_path/cell_id/new_source/cell_type/edit_mode，附來源與 2026-12-31 查證日期）；寫入 backlog SA-188 裁決（cell-<index> 0 起算、僅 .ipynb、暫存檔＋改名原子寫入、NotebookEdit(...) 視為 Edit(...) 別名、plan 模式拒絕）；AC-188-07 改為「需要 Edit 權限、照權限模式詢問」（移除「未 deny → 無 permission prompt」）；補 FR-188-14 與 AC-188-13（工作目錄圍欄、worktree 限制、受保護路徑、PreToolUse／PostToolUse hook 與 Edit 一致）。各裁決皆已於 backlog SA-188（oh-my-moda/docs/requirements/backlog.md）與 handoff/PM-2026-12-05-rulings.md 中對齊。
- 2026-12-31：依 main 實作回寫（SA）：工具名稱一律 `NotebookEdit`、`source` 寫字串、`cell-<index>` 只對沒有 id 的儲格、`updatedToolOutput` 列為待實作（lead 撤回「不支援」）；新增 AC-188-14、15。
- 2027-01-01（PM）：「`NotebookEdit(...)` 規則視為 `Edit(...)` 別名」作廢（本文與 AC-188-07 各處），改依 REQ-298 FR-298-05：`NotebookEdit(路徑)` 不比對路徑、啟動警告；限制路徑用 `Edit(...)`。
