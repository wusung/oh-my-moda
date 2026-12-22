# REQ-294：工具輸出上限（Bash、MCP、Read）

**狀態：** 已採用（PM 2026-12-22）。ommd 自訂值已核准。實作拆為 SA-313（Read）、SA-314（Bash）、SA-315（MCP）。

# 功能說明

工具輸出超過上限時，完整內容存成檔案，模型只收到預覽與檔案路徑。避免一次大量輸出就占滿上下文、使請求失敗或增加費用。

# 現況（ommd 0.9.0-rc.4，stub 實測）

- bash 輸出 200,000 字元時，模型收到的 tool_result 為 200,036 字元，完全沒有截斷。命令以結束碼 3 失敗時也相同。
- 設定 `BASH_MAX_OUTPUT_LENGTH=5000` 沒有作用。
- 讀碼：`tool/bash.rs`、`tool/mcp.rs` 都沒有輸出上限；`tool/read.rs` 只接受 `path`，整份檔案一次讀入，也沒有大小上限。

# Claude Code 行為（來源）

官方文件（2026-12-22 擷取）：tools-reference「Output limits」「Large files」、settings-reference `bashOutputMaxChars`、env-vars、mcp「MCP output limits and warnings」。

**Bash**

| 結果 | 模型收到的內容 |
|---|---|
| 有效 | 預設最多約 30,000 字元。超過時為檔案路徑與最多 2,000 字元的開頭預覽；檔案存於 session 目錄，超過 64 MiB 的部分截斷 |
| 失敗 | 最多約 10,000 字元。超過時保留頭尾，不提供檔案路徑 |

- 結束碼 1 只有在這些命令視為有效：`grep`、`rg`、`egrep`、`fgrep`、`find`、`diff`、`test`、`[`、`git diff`、`git grep`。
- 輸出邊執行邊寫入工作檔；超過 5 GB 時終止命令。
- `BASH_MAX_OUTPUT_LENGTH`：從工作檔開頭讀回的字元數，預設 30,000，上限 150,000。失敗結果的摘錄取自這個範圍。
- `bashOutputMaxChars`（設定檔）：同時決定有效結果的上限與讀回範圍，夾在 4,000～128,000。有設定時忽略 `BASH_MAX_OUTPUT_LENGTH`。

**MCP**

- `MAX_MCP_OUTPUT_TOKENS` 預設 25,000 tokens。成功且不含圖片的結果超過時，存成檔案並以含路徑的訊息取代。
- 沒有宣告 `anthropic/maxResultSizeChars` 的工具，文字超過 50,000 字元就存檔，不受上述變數影響。
- 工具在 `tools/list` 的 `_meta["anthropic/maxResultSizeChars"]` 可提高自己的上限，最高 500,000 字元。
- `isError: true` 的文字超過約 11,000 字元時，只留前後各 5,000 字元，中間標示移除的字數。

**Read**

- 單次讀取有 token 上限，至少 25,000，以 `CLAUDE_CODE_FILE_READ_MAX_OUTPUT_TOKENS` 調整。
- 整份檔案超過 token 上限：回傳第一頁與 `PARTIAL view` 提示，說明收到多少、如何用 `offset`、`limit` 續讀。
- 整份檔案超過 256 KB，或以 `offset`／`limit` 讀取仍超過 token 上限：報錯，要求縮小範圍或改用 Grep。

**訊息格式**：官方未載明。CC 2.1.355 實際顯示為：

```
Output too large (31.3KB). Full output saved to: <路徑>

Preview (first 2KB):
<開頭內容>
...
```

# 使用者故事

作為讓 ommd 執行建置與測試的使用者，我希望冗長的輸出不會占滿上下文，而模型需要時仍找得到完整內容。

# 功能需求 (FR)

- **FR-294-01 Bash 有效結果**：stdout 與 stderr 合計超過上限（預設 30,000 字元）時，完整輸出存成檔案，模型只收到大小、檔案絕對路徑與開頭最多 2,000 字元的預覽，格式比照 CC。未超過時維持現有內容。
- **FR-294-02 Bash 失敗結果**：超過 10,000 字元時，保留開頭與結尾各 5,000 字元，中間標示移除的字數，不存檔。結束碼 0 為有效；結束碼 1 依上列命令清單判定；其餘為失敗。管線與複合命令以最後一個命令判定（ommd 自訂）。
- **FR-294-03 Bash 設定**：
  - `bashOutputMaxChars` 可寫在任何一層設定檔，夾在 4,000～128,000；不是正整數時忽略並警告。
  - 沒有設定時才讀 `BASH_MAX_OUTPUT_LENGTH`，上限 150,000。調高只擴大失敗摘錄的取材範圍，不提高有效結果的 30,000 上限；調低於 30,000 時，有效結果的上限也隨之降低（後半為 ommd 自訂）。
- **FR-294-04 MCP 成功結果**：文字超過 50,000 字元，或估計超過 `MAX_MCP_OUTPUT_TOKENS`（預設 25,000）時，依 FR-294-01 的方式存檔。工具宣告 `anthropic/maxResultSizeChars` 時，文字改用該值，最高 500,000。
- **FR-294-05 MCP 錯誤結果**：`isError: true` 的文字超過 11,000 字元時，保留前後各 5,000 字元並標示移除的字數。
- **FR-294-06 Read 上限**：
  - 沒有指定範圍且超過 25,000 tokens：回傳第一頁與 `PARTIAL view` 提示，包含已回傳的行數、總行數與續讀方式。
  - 沒有指定範圍且檔案超過 256 KB，或指定範圍後仍超過 token 上限：報錯，提示使用 `offset`、`limit` 或 Grep。
  - `CLAUDE_CODE_FILE_READ_MAX_OUTPUT_TOKENS` 可調整 token 上限。
  - 單行就超過上限時同樣報錯，不得靜默截斷。
- **FR-294-07 存檔位置**：`<sessions 目錄>/<session-id>/tool-results/`，檔名不得重複（ommd 自訂）。
  - 目錄權限 0700，檔案權限 0600。超過 64 MiB 的部分截斷，並在訊息中註明。
  - 模型以 `read` 或 `grep` 讀取自己工作階段的這些檔案時，不需另外核准，也不受工作目錄限制；明確的 deny 規則仍優先。
  - 判斷前先解析實際路徑，包含 `..` 與符號連結。解析結果不在自己工作階段的 `tool-results` 目錄內時，依一般規則處理。
  - 隨 session 依 `cleanupPeriodDays` 清除（REQ-176）。不保存 session 時改存暫存目錄，結束時刪除。
- **FR-294-08 存檔失敗**：磁碟滿或無法寫入時，工具結果仍為成功，改給頭尾摘錄，並註明完整輸出未能保存（ommd 自訂）。不得因此把完整輸出送給模型。
- **FR-294-09 一致性**：送給模型、對話紀錄、`stream-json` 事件中的 tool_result 都是替換後的內容。
- **FR-294-10 token 估算**：以現有的上下文估算方式計算，不為此呼叫端點。

# 非功能需求 (NFR)

- NFR-294-01：截斷以 Unicode 字元為單位，不得切斷多位元組字元。
- NFR-294-02：Bash 輸出邊執行邊寫入檔案。輸出 1 GB 時，ommd 記憶體增加不超過 200 MB。工作檔超過 5 GB 時終止整個行程群組並報錯。
- NFR-294-03：未超過上限時，結果內容與現行版本完全相同。不適用於 Read：SA-313 會依 REQ-250 FR-250-01-03 加上行號。

# 驗收條件（可測試）

以 stub 端點記錄 tool_result，使用隔離的 HOME。

- AC-294-01：`head -c 200000 /dev/zero | tr '\0' a` → tool_result 不超過 3,000 字元，含檔案路徑與預覽；檔案恰為 200,000 字元，權限 0600。
- AC-294-02：輸出 29,000 字元 → 完整送出，沒有建立檔案。
- AC-294-03：輸出 200,000 字元後以結束碼 3 結束 → tool_result 約 10,000 字元，含開頭、結尾與移除字數，沒有檔案路徑。
- AC-294-04：輸出都是 20,000 字元、結束碼都是 1：`diff` 比較兩個不同的檔案 → 視為有效，完整送出；`sh -c` 腳本 → 視為失敗，約 10,000 字元的頭尾摘錄。
- AC-294-05：`bashOutputMaxChars: 100000`，輸出 90,000 字元 → 完整送出，且同時設定 `BASH_MAX_OUTPUT_LENGTH=5000` 也不影響。設為 `1000` → 以 4,000 為上限。
- AC-294-06：只設 `BASH_MAX_OUTPUT_LENGTH=5000`，輸出 20,000 字元 → 存檔並給預覽。設為 `150000`，輸出 60,000 字元 → 仍存檔。
- AC-294-07：stub MCP 工具回傳 60,000 字元 → 存檔。宣告 `maxResultSizeChars: 200000` 後 → 完整送出。回傳 `isError: true` 與 60,000 字元 → 頭尾各 5,000 字元。
- AC-294-08：`read` 200 KB、超過 25,000 tokens 的文字檔 → 第一頁與 `PARTIAL view`；以提示的 `offset` 續讀可取得下一頁。`read` 300 KB 檔案 → 報錯。
- AC-294-09：Manual 模式下，模型以 `read` 讀取 AC-294-01 的檔案（指定範圍）→ 不詢問，成功。讀取另一個工作階段的 `tool-results` → 依一般規則處理。
- AC-294-10：`tool-results` 目錄不可寫 → 工具結果為頭尾摘錄，註明未能保存，ommd 繼續執行。
- AC-294-11：輸出為 200,000 個中文字 → 預覽與頭尾摘錄都是合法 UTF-8，沒有替代字元。
- AC-294-12：session 超過 `cleanupPeriodDays` → 對應的 `tool-results` 目錄一併刪除，其他 session 的保留。
- AC-294-13：Manual 模式下，模型以 `read` 讀取下列路徑 → 都不得免核准，依一般規則處理：`<自己的 tool-results>/../../<其他 session-id>/tool-results/<檔案>`；自己的 `tool-results` 內指向工作目錄外檔案的符號連結。以 `grep` 重做，結果相同。

# 相依

- REQ-250 FR-250-01-01（Read 的 `offset`、`limit`）：**FR-294-01 的前置條件**。沒有分頁時，模型讀取存檔會再次取得全部內容。
- REQ-287（MCP 個別工具與 `tools/list`）、REQ-176（保留期限）、REQ-191（背景命令的輸出檔）、REQ-172（工作目錄限制）。
- CC 的 `taskOutputMaxChars`、`TASK_MAX_OUTPUT_LENGTH` 已於 v2.1.277 移除，不實作。`allow_large` 與 MCP 的 16 MiB 回應上限不在本 REQ 範圍。

# 建議里程碑

開放線，High。建議依序：Read 分頁與上限（FR-294-06）→ Bash（FR-294-01～03）→ MCP（FR-294-04、05）。

# 開放問題

無。

# 變更紀錄

- 2026-12-22：初版（SA）。
- 2026-12-22：PM 採用。FR-294-07 補實際路徑解析與 AC-294-13；FR-294-09 刪除 PostToolUse（目前沒有此 hook，日後加入時再定）；NFR-294-03 註明不適用於 Read。
