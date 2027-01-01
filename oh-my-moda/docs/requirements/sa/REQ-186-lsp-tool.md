# REQ-186：`LSP` 工具與編輯後診斷

## 功能說明
外掛提供語言伺服器時，模型可用 `LSP` 工具查定義、參考、懸停、符號與呼叫階層；Write／Edit 之後伺服器推送的診斷附給模型。**工具名稱、參數、結果格式照 Claude Code 2.1.358。**

證據：`docs/architecture/SA-186/design.md` §2、§3 與 `cc-2.1.358/`（斷網沙盒、假語言伺服器）。未以真的語言伺服器測過。

## ommd 現況
沒有 `LSP` 工具、沒有 LSP client、沒有診斷回報（2026-12-05 盤點；設計基準 main `b61b6a74f`，未重查）。

## 功能需求（FR）

- **FR-186-01 工具定義**：名稱 `LSP`。參數 `operation`、`filePath`、`line`、`character`（必填；行列皆 1-based 正整數）與 `query`（選填，只給 `workspaceSymbol`）；`additionalProperties: false`。`filePath` 可為絕對或相對路徑。
  - `operation`：`goToDefinition`、`findReferences`、`hover`、`documentSymbol`、`workspaceSymbol`、`goToImplementation`、`prepareCallHierarchy`、`incomingCalls`、`outgoingCalls`。
  - 送給伺服器時行列各減 1，不換算編碼（`positionEncodings` 只宣告 `utf-16`）。
- **FR-186-02 何時提供**：只有啟用中的外掛提供伺服器時才有 `LSP` 工具；`--safe-mode`、`--bare` 沒有。
- **FR-186-03 結果**：純文字，不是 JSON。
  - 定義／實作：`Found 3 definitions:\n  a.foo:1:5`（實作為 `implementations`）。
  - 參考：`Found 3 references across 3 files:\n\na.foo:\n  Line 1:5`。
  - 懸停：`Hover info at 1:5:\n\n<內容>`。
  - 文件符號：`Document symbols:\nfoo (Function) - Line 1\n  bar (Variable) - Line 1`。
  - 工作區符號：`Found N symbols in workspace:\n\na.foo:\n  sym0 (Function) - Line 1`。沒有 100 筆上限，用一般工具輸出上限。
  - 呼叫階層：`Call hierarchy item: foo (Function) - a.foo:1`、`Found 1 incoming call:…[calls at: 1:5]`、`Found 1 outgoing call:…[called from: 1:5]`。
  - 沒有對應伺服器：`No LSP server available for file type: .txt`（非錯誤）。檔案不存在：`<tool_use_error>File does not exist: <路徑></tool_use_error>`。
- **FR-186-04 設定**：**只來自外掛**（`.lsp.json` 或 manifest 的 `lspServers`）。`settings.json` 的 `lspServers` 與專案 `.lsp.json` 不生效。欄位 `command`、`args`、`env`、`extensionToLanguage`、`transport`、`requestTimeout`（預設 60 秒）、`restartOnCrash`、`maxRestarts`。`args`、`env` 展開 `${VAR}`。v1 只支援 `stdio`，其他值略過該伺服器並警告。
- **FR-186-05 啟動與文件同步**：第一次 `LSP` 呼叫或第一次編輯對應檔案時才啟動；`LSP` 呼叫等待啟動完成，編輯不等。工作目錄與根目錄為會話目錄。超過 10 MB 的檔案不處理。
- **FR-186-06 診斷**：伺服器推送的診斷在**之後的請求**以一段提醒附給模型（不放進工具結果），開頭 `The following new diagnostic issues were detected:`，逐檔列 `✘|⚠|★ [Line L:C] <訊息> [代碼] (來源)`。每檔最多 10 項、整次最多 30 項（其餘寫 `… +N more`），每項訊息上限 500 字元。子代理編輯造成的診斷交給主會話。畫面顯示一行 `Found N new diagnostic issues in M files`（此行文字取自文件，未實測）。deny `Read` 的檔案不附（ommd 較嚴格）。
- **FR-186-07 權限**：讀取類，目錄內不詢問；目錄外要詢問；deny `Read` 命中 → `Permission to read <路徑> has been denied.`。plan 模式可用。`PreToolUse`／`PostToolUse` matcher 比 `LSP`。
- **FR-186-08 錯誤與重啟**：伺服器當掉 → 該次回錯誤，下一次呼叫立即重啟（不退避）；連續 `maxRestarts`（預設 3）次沒有成功回答即停用到會話結束；`restartOnCrash:false` 不重啟。逾時 → 錯誤。`-p` 在未受信任資料夾照常啟動。

### ommd 與 CC 的差異（ommd 自訂；PM 2027-01-01 採用 SA-186 設計）
- 沙箱啟用時語言伺服器也在沙箱內執行（比 CC 嚴）。理由：否則寫入建置腳本再觸發伺服器，即可在沙箱外執行程式。
- 不把 ommd 的金鑰傳給伺服器（CC 會傳 `ANTHROPIC_API_KEY`）；外掛設定明列的 `env` 照給。
- `LSP` 呼叫前重讀檔案、內容不同先同步（CC 在 `Bash` 改檔後用舊內容）。
- 結束時 `shutdown` 後仍存活者送 SIGTERM／SIGKILL（CC 會留下）。
- `LSP` 結果略過 deny `Read` 檔案的位置並註明（CC 會列出）。
- 伺服器文字移除控制字元、診斷內容轉義（CC 不轉義）。

## 非功能需求
- NFR-186-01：伺服器未啟動、當掉或逾時不得讓回合或畫面卡住。
- NFR-186-02：單一訊息上限 64 MiB，超過即停止該伺服器；`workspace/applyEdit`、`window/showDocument` 一律回不支援。

## 驗收條件（假語言伺服器；每條對照只改一項）
- AC-186-01：外掛提供伺服器 → 工具清單有 `LSP`、schema 如 FR-186-01。對照：只把同樣內容放 `settings.json` 的 `lspServers` → 沒有工具、伺服器沒啟動。
- AC-186-02：`goToDefinition` → 純文字如 FR-186-03、假伺服器收到的位置為 line−1、character−1、無權限詢問。
- AC-186-03：`.txt`（無對應伺服器）→ `No LSP server available for file type: .txt`。
- AC-186-04：`Edit` 對應副檔名後伺服器推送診斷 → 之後的請求含提醒段落，`Edit` 的工具結果不含。對照：伺服器不推送 → 沒有段落。
- AC-186-05：`-p` 呼叫 `LSP` → 純文字結果、結束碼 0、無掛起。
- AC-186-06：deny `Read(denied.foo)` → 對它呼叫回拒絕訊息。對照：移除規則 → 有結果。
- AC-186-07：子代理 `Edit` → 診斷出現在主會話的下一個請求，子代理的請求沒有。
- AC-186-08：`requestTimeout` 500、伺服器延遲 1000 ms → 逾時錯誤、回合繼續。對照：延遲 100 ms → 成功。
- AC-186-09：伺服器每次當掉 → 第 4 次呼叫起回停用錯誤、不再啟動。
- AC-186-10：`--bare` → 沒有 `LSP` 工具。

## PM 裁決（2027-01-01，依 `docs/architecture/SA-186/design.md` §3）
1. `workspaceSymbol` 不設 100 筆上限，用現有工具輸出上限。
2. 診斷另附提醒、不放進工具結果；畫面仍顯示一行 `Found N new diagnostic issues in M files`。
3. v1 只做 stdio，其他 `transport` 略過該伺服器並警告。

已採用的設計（lead）：沙箱啟用時伺服器進沙箱；`lspServers` 只來自外掛。2026-12-05 裁決中與本節衝突者（前 10 條內嵌工具結果、上限 100）作廢。

## 非目標
安裝語言伺服器；rename 等改碼操作；`tcp`／`ws`。

## 相依
REQ-116（deny）、REQ-153（權限）、SA-384（外掛 `${VAR}` 展開）。

## 變更紀錄
- 2026-12-07：初版（依官方文件）。
- 2027-01-01：依 `SA-186/design.md` §2、§3 改寫（lead 指示）。取代原 FR-186-01～10：工具名 `LSP`、新參數、純文字結果、設定只來自外掛、取消去抖與退避；原 OQ-1～4 以上列內容定案。
