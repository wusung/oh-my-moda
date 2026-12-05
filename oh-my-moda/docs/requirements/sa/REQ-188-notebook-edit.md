# 功能說明

Claude Code 提供內建 **`NotebookEdit` 工具**：一次修改一個 Jupyter notebook（`.ipynb`）cell，以 `cell_id` 定位目標 cell；三種編輯模式：

- `replace`（預設）：覆寫 cell source；
- `insert`：在目標 cell 之後插入新 cell；未給 `cell_id` 時插到 notebook 開頭；須指定 `cell_type`（`code` 或 `markdown`）；
- `delete`：移除目標 cell。

行為要點（【來源: https://code.claude.com/docs/en/tools-reference（2026-12-05 讀取）】）：

- `replace` code cell 時，該 cell 的 execution count 與已存 outputs 會被清除（需重跑才有輸出）。
- 非 UTF-8 檔案（如 Windows-1252 儲存的 notebook）拒絕修改。
- 權限規則使用 `Edit(...)` path 格式：`Edit(notebooks/**)` 涵蓋該目錄下的 NotebookEdit；工具本身需權限（Yes）。

ommd 現況：`permission_rules.rs` 的 `KNOWN_TOOLS` 已保留 `notebookedit`、`notebookread` token，且單元測試出現 `NotebookEdit(cell-1)`／`NotebookRead(nb.ipynb)` 規則樣本；但**無 NotebookEdit 工具實作、無 .ipynb 解析、無 cell 編輯能力**。

本 REQ 規格化 ommd 對齊：內建 `NotebookEdit` 工具（replace／insert／delete），權限沿用 `Edit(...)` 路徑規則與現有 permission 模式。

# 使用者故事

作為 ommd 使用者（資料分析師／Python 開發者），我希望直接以對話方式修改 .ipynb 的特定 cell（改一段分析程式、插入說明 cell、刪除失敗的實驗 cell），而不必手動開 Jupyter 或來回複製貼上；且修改後不會殘留過期的 cell 輸出誤導我判讀結果。

# 功能需求 (FR)

- FR-188-01（工具定義）：新增內建 `NotebookEdit` 工具（`crates/oh-my-moda-agent/src/tool/notebookedit.rs`）。輸入 schema：`notebook_path`（必填，絕對路徑，須存在且為 `.ipynb`）、`cell_id`（目標 cell id；`insert` 模式可省略→插入開頭；其餘模式必填）、`new_source`（`replace`／`insert` 必填）、`edit_mode`（`replace`｜`insert`｜`delete`，預設 `replace`）、`cell_type`（`insert` 必填：`code`｜`markdown`；其他模式忽略）。
- FR-188-02（定位）：優先以 `.ipynb` `cell.id` 比對（nbformat ≥ 4.5）；無 `id` 之 cell 以 `cell-<index>`（0-based）作為臨時識別；比對不到 → error result 並列出可用的 cell id／index 清單（截斷至前 20 筆）。
- FR-188-03（replace）：覆寫目標 cell 的 `source`；若為 code cell，寫入時清空 `outputs`（`[]`）並設 `execution_count: null`；markdown cell 照常覆寫 `source`。檔案其他部分逐位元組保留（見 FR-188-07、NFR-188-02）。
- FR-188-04（insert）：新 cell（`cell_type`、`source`）插入目標 cell 之後；無 `cell_id` → 插入索引 0；新 cell 指派新 `cell.id`（UUID v4）。
- FR-188-05（delete）：移除目標 cell；其餘 cell 順序不變。
- FR-188-06（檔案安全）：拒絕非 UTF-8／非 UTF-16LE(BOM) 檔案；寫入前完整 parse JSON 並驗證 `cells` 為陣列、`nbformat` 存在；失敗即拒絕且**檔案不變**；寫入採 tmp file + rename 原子替換；失敗不留 tmp 殘檔。
- FR-188-07（round-trip 保真）：未知的頂層欄位（`metadata` 等）、未知的 cell 欄位、cell 順序與 `outputs` 結構（非目標 cell）一律原樣保留；不強制重新格式化 JSON（保留原縮排風格僅在可行時；無法保證時以 1-space 重序列化並於文件註明——見 OQ-5）。
- FR-188-08（權限）：NotebookEdit 為寫入類工具，permission 模式（default／acceptEdits／plan／bypass）照常適用；`Edit(<path-glob>)` 規則涵蓋 NotebookEdit（對齊 CC）；`deny` 規則優先；plan 模式下拒絕執行（僅規劃）。
- FR-188-09（結果結構）：回傳 JSON：`{notebook_path, edit_mode, cell_id, cell_index, cells_total, outputs_cleared?: bool}`；`outputs_cleared` 於 code cell replace 時為 true。
- FR-188-10（TUI 呈現）：沿用 Edit 工具的 diff 呈現：cell source 變更以 unified diff 顯示；insert／delete 顯示整 cell 增刪；頂部標示 cell 定位（id／index、cell_type）。
- FR-188-11（NotebookRead）：本 REQ 不含 NotebookRead（ommd 亦無實作）；AC 以手工構造的 .ipynb 驗證。NotebookRead 另立 REQ（見 OQ-2）。

# 非功能需求

- NFR-188-01（原子性）：任何失敗路徑不得使 notebook 部分寫入；rename 失敗回滾為原檔內容。
- NFR-188-02（保真）：目標 cell 以外的位元組內容語意等價（JSON 解析後深度相等；允許的差異僅限目標 cell 與新增 cell）。
- NFR-188-03（效能）：≤10 MB notebook 的單次編輯 < 500 ms（純 JSON 處理，不啟動 Python/Jupyter）。
- NFR-188-04（不新增重依賴）：沿用 `serde_json`（或 ommd 現有 JSON 設施）；不依賴 Python、jupyter_client、nbformat 套件。
- NFR-188-05（錯誤訊息可行動）：錯誤訊息含：失敗原因、檔案路徑、可用 cell 清單（index／id／cell_type／首行 60 字元）。

# 非目標（本 REQ 不做）

- cell 的執行、kernel 管理、Jupyter server 通訊、輸出即時串流。
- NotebookRead 工具（另立 REQ，OQ-2）。
- VS Code／JupyterLab 整合、side-by-side diff、.ipynb 轉其他格式。
- nbformat < 4.0 支援；notebook 內嵌圖片/大輸出的二進位處理（僅隨 JSON 原樣搬移）。
- 自動重跑被 replace 的 cell 或其下游 cell。

# 驗收條件（可測試）

- AC-188-01（replace code cell）：fixture notebook（3 cells：markdown／code（含 outputs 與 execution_count=3）／markdown）→ replace 中間 cell → 該 cell `source` 更新、`outputs == []`、`execution_count == null`；其餘 cell 深度相等。
- AC-188-02（insert 無 cell_id）：insert markdown cell → 新 cell 位於 index 0；markdown cell `cell_type` 正確；其餘 cell index 全部 +1。
- AC-188-03（insert 有 cell_id）：insert code cell 於指定 cell 之後；新 cell 具唯一 UUID id；`cell_type=code`。
- AC-188-04（delete）：delete 中間 cell → 該 cell 消失，其餘順序不變；`cells_total` 正確。
- AC-188-05（缺少 cell_id／未知 cell_id）：error result；錯誤訊息含可用 cell 清單；檔案不變（byte-compare）。
- AC-188-06（非 UTF-8）：Windows-1252 編碼的 .ipynb → 拒絕執行；檔案 byte-identical。
- AC-188-07（非法 JSON／缺 `cells`）：error result；檔案不變。
- AC-188-08（權限）：default 模式 → 出現 permission prompt；`Edit(**/*.ipynb)` allow → 不提示；`deny` → 拒絕。
- AC-188-09（replace markdown cell）：source 更新；無 outputs 欄位異動。
- AC-188-10（round-trip）：notebook 含未知頂層 key（如 `metadata.custom_x`）與 cell 未知 key → 編輯後這些 key 仍存在且值相等。
- AC-188-11（原子性）：以唯讀目錄或 rename 失敗注入（測試 hook）模擬寫入失敗 → 原檔內容不變、無 tmp 殘檔。
- AC-188-12：寫入後 `python3 -c "import json,sys; json.load(open(sys.argv[1]))" <file>` 成功（合法 JSON）。

# 開放問題

- OQ-1【Lead】：cell 定位策略——建議：nbformat ≥ 4.5 用 `cell.id`；無 id 時以 `cell-<index>`（0-based）定位且僅在該次呼叫內有效；是否同時支援 1-based 別名（對齊 CC 文件未載明之實作）？
- OQ-2【PM】：`NotebookRead` 是否併入本 REQ 或另立 REQ？建議另立（範圍切割，M3 可並行）。
- OQ-3【PM/Lead】：權限語法——除 `Edit(...)` 外，是否額外接受 `NotebookEdit(...)` 作為別名（`permission_rules.rs` 既有測試樣本暗示）？建議接受兩者且語意相同，與 REQ-116 一致。
- OQ-4【Lead】：`replace` 清 outputs 時，是否在 tool_result 明確回報 `outputs_cleared: true` 並於 TUI 提示「需重跑該 cell」？建議是。
- OQ-5【Lead】：JSON 重序列化是否維持原縮排（偵測 1-space/2-space/compact）？建議：偵測原檔縮排；失敗時 fallback 1-space 並於文件註明（CC 未公開此行為）。
- OQ-6【PM】：`.ipynb` 以外的副檔名（`.ipynb.json`?）是否接受？建議僅 `.ipynb`。

# 相依

- REQ-001（內建工具框架）、REQ-116（permission 規則）、REQ-153（permission 模式矩陣）、REQ-154（TUI diff 渲染）、REQ-172（圍欄）、REQ-172 系 read 類圍欄（Read 側）。
- 程式碼：`crates/oh-my-moda-agent/src/tool/notebookedit.rs`（新）、`crates/oh-my-moda-config/src/permission_rules.rs`（`notebookedit` 已在 KNOWN_TOOLS；如需 `NotebookEdit(...)` 別名見 OQ-3）、`crates/oh-my-moda-cli`（diff 呈現）。

# 建議里程碑

待 PM 裁決（建議 M3，與 REQ-186／REQ-187 同批）。本 REQ 為規格，不構成實作授權；派工由 Lead 決定。

# 變更紀錄

- 2026-12-05：初版。來源：使用者指示巡檢並挑選未有 REQ 的功能區。CC 行為依 code.claude.com/docs/en/tools-reference（NotebookEdit tool behavior 節：cell_id 定位、replace／insert／delete、insert 無 cell_id 置於開頭且需 cell_type、replace code cell 清除 execution count 與 outputs、拒絕非 UTF-8、權限 Yes、權限規則採 `Edit(...)` path 格式、read 類 256KB／100MB 限制僅供參考）2026-12-05 讀取。ommd 現況：`KNOWN_TOOLS` 保留 `notebookedit`／`notebookread`，無工具實作、無 .ipynb 解析。
