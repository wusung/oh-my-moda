# 功能說明
`--agents-file` 選項讓 `--agents` 參數所提供的值被解讀為檔案路徑，而非直接的 JSON 字串，系統會讀取該檔案的內容作為自定義代理類型的定義。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/tools-reference（2026-12-05 讀取）：
- `--agents`：接受 JSON 字串或檔案路徑（經 `--agents-file` 標旗修改）來載入自定義代理類型。
- `--agents-file`：當此標旗存在時，`--agents` 所指的字串被視為檔案路徑，系統會讀取該檔案的內容作為 JSON 來註冊自定義代理。

# 使用者故事
作為進階使用者，我希望能將較長或複雜的自定義代理定義放置於獨立檔案中，透過 `--agents-file` 與 `--agents <path>` 來載入，避免在命令列上寫下冗長的 JSON 陣列。

# 功能需求 (FR)
- FR-213-01：當同時指定 `--agents-file` 與 `--agents <path>` 時，系統必須將 `<path>` 視為檔案路徑，讀取其內容並解析為 JSON 陣列，用於註冊自定義代理類型。
- FR-213-02：未指定 `--agents-file` 時，`--agents` 仍應直接解讀為 JSON 字串（與原始行為相容）。
- FR-213-03：被讀取的檔案必須為有效的 JSON，格式為陣列，每個元素描述一個代理類型（`name`、`description`、`prompt` 必填，缺少時報錯並指出欄位；其餘欄位依據 ommd 代理框架）。
- FR-213-04：檔案讀取失敗（不存在、權限不足）或 JSON 無效時，ommd 在 stderr 輸出錯誤並以 1 結束，不送模型請求（CC 2.1.358 `--agents <檔案>` 實測；行內 JSON 在接回會話時的例外見 REQ-035 OQ-6）。
- FR-213-05：載入的自定義代理必須與一般代理享有同等權限與生命週期，可透過 `--agent` 或 subagent 系統使用。

# 非功能需求 (NFR)
- NFR-213-01：檔案讀取必須在啟動早期完成，增加開銷不超過 20ms（視檔案大小而定，但合理上限為 1MB）。
- NFR-213-02：自定義代理的註冊不得影響 ommd 內建工具或核心流程的效能。

# 驗收條件（可測試）
- AC-213-01：建立一個包含有效自定義代理定義的 JSON 檔案（例如 `[{"name":"test-agent","description":"a test agent","prompt":"You are a test agent."}]`），執行 `ommd --agents-file --agents /path/to/file.json --print "test"` → 應成功載入該代理並能正常執行 print 指令（代理不影響主要流程）。
- AC-213-02：`--agents-file --agents <不存在的路徑> -p x` → stderr `Error: --agents file not found: <絕對路徑> (a value that is not a JSON object is read as a file path)`，exit 1（與 CC 2.1.358 `--agents <路徑>` 逐字相同）。
- AC-213-03：指定的檔案含無效 JSON（例如 `{ invalid`）→ stderr 首行 `Error: Invalid --agents configuration:`、次行以 `invalid JSON: ` 開頭，exit 1。冒號後的解析器細節不要求與 CC 相同。
- AC-213-04：未指定 `--agents-file` 但提供 `--agents '[{"name":"direct","description":"direct agent","prompt":"You are a direct agent."}]'` 時，應仍能直接載入 JSON 字串所描述的代理。

# 相依
- REQ-014-custom-agents.md（自定義代理 (--agents)）
- REQ-001-builtin-tools.md（內建工具框架，代理需依賴）

# 建議里程碑
M2 — 與自定義代理功能同步實作。

# 開放問題
- 是否應該允許 `--agents-file` 接受多個檔案（例如以逗號分離）？需 PM 裁決。
- 載入的自定義代理檔案是否應該支援熱重載（即在會話中途變更）？目前設計為僅在啟動時載入。

# 變更紀錄
- 2026-12-06：初版。依據 ommd --help 中 `--agents-file` 說明撰寫。
- 2026-12-23：依 PM 派工（/home/ubuntu/Workspace/oh-my-moda/handoff/V080-spec-clarify-sa.md 第 8 項）更正 AC-213-01、AC-213-04 範例並補 FR-213-03 必填欄位。CC 2.1.356 實測同樣要求 `description`、`prompt`（缺少時 exit 1）。`--agents-file` 與陣列格式依 REQ-035 OQ-1 為過渡相容，CC 格式見 REQ-035。
- 2027-01-01（`/home/ubuntu/Workspace/oh-my-moda/handoff/REQ-cleanup-sa.md` 第 2 項）：FR-213-04、AC-213-02、AC-213-03 依 CC 2.1.358 實測更正。CC 沒有 `--agents-file`（`unknown option`）。已部署 ommd `g9004fe5a0` 實測訊息與 exit code 相符。
