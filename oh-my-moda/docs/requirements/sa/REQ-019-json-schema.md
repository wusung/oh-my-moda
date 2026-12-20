# REQ-019：`--json-schema <schema>`（結構化輸出）

**狀態：** PM 已採用（2026-12-20，backlog SA-310，5ea8d037a；OQ-A 移除 validate_input、OQ-B 依 CC 重寫）

## 功能描述
`-p` 執行時以 `--json-schema` 指定 JSON Schema，要求模型交出符合該 schema 的結構化結果。

做法對標 Claude Code：
- 參數值是 JSON 字串。
- ommd 加一個 `StructuredOutput` 工具，工具的輸入 schema 就是使用者給的 schema。
- 模型呼叫這個工具交出結果。不符 schema 時，以工具錯誤回給模型重試。
- 最終結果放在 result 的 `structured_output` 欄位。

**ommd 不驗證 prompt 輸入。**

## 現況（ommd）
- `crates/oh-my-moda-cli/src/args.rs:106-108`：`--json-schema <PATH>`，值是檔案路徑。說明寫「validate CLI input/output」。
- `crates/oh-my-moda-cli/src/json_schema.rs:79` `validate_input`（呼叫點 `commands/default.rs:126`）用 schema 驗證 prompt 輸入。不符時 stderr 印 `Error: input does not match JSON schema`（JSON 形式）並 exit 1（`json_schema.rs:55-61`）。**這不是 CC 行為。**
- `json_schema.rs:87` `validate_output`（`default.rs:222`）事後驗證最終回答文字，不符就直接結束。CC 的做法是以工具錯誤讓模型修正。
- 沒有 `StructuredOutput` 工具，result 也沒有 `structured_output` 欄位。

## Claude Code 行為（來源）

### `claude --help`（2.1.353，逐字）
```
  --json-schema <schema>                JSON Schema for structured output
                                        validation (only works with --print).
                                        Example:
                                        {"type":"object","properties":{"name":{"type":"string"}},"required":["name"]}
```

### CC 2.1.353 黑箱實測（2026-12-20，SA）

**環境**
- 本機假 Messages API：主模型依 `SEQ` 依序呼叫指定工具，之後回文字 `DONE`。
- 隔離的 `CLAUDE_CONFIG_DIR`、假金鑰。
- schema `S` = `{"type":"object","properties":{"n":{"type":"integer"}},"required":["n"]}`。
- 證據：`/tmp/cc019/out/<情境>/`，暫存、未進 repo。

| # | 指令／模型行為 | 結果 |
|---|---|---|
| J1 | `-p go --json-schema "$S"`，模型呼叫 `StructuredOutput {"n":1}` | exit 0；result `subtype: success`、`result: "{\"n\":1}"`、`structured_output: {"n":1}` |
| J2 | 同上，模型不呼叫工具、只回文字 | CC 自動再呼叫模型一次，最後一則 user 訊息為 `[structured-output-enforce] You MUST call the StructuredOutput tool to complete this request. Call this tool now.`；仍未呼叫時 `subtype: success`、`structured_output: null`、`result: "DONE"`，exit 0 |
| J3 | 模型呼叫 `StructuredOutput {"n":"x"}` | tool_result `is_error: true`，內容 `Output does not match required schema: /n: must be integer`；模型可再試 |
| J4 | 先送不符、再送 `{"n":2}` | exit 0；`structured_output: {"n":2}`、`num_turns: 3` |
| J5 | 模型連續送不符 | 第 5 次失敗後停止，主模型共被呼叫 5 次；result `subtype: error_max_structured_output_retries`、`is_error: true`、`structured_output: null`、`errors: ["Failed to provide valid structured output after 5 attempts — last StructuredOutput error: Output does not match required schema: /n: must be integer"]`；**exit 1** |
| J6 | `--output-format text`（預設），模型呼叫 `{"n":3}` | stdout 為 `{"n":3}`（結構化結果的 JSON 字串），exit 0 |
| J7 | `--output-format json`，同上 | result 物件含 `result: "{\"n\":3}"` 與 `structured_output: {"n":3}` |
| J8 | 工具清單 | 主請求多一個 `StructuredOutput` 工具。description：`Use this tool to return your final response in the requested structured format. You MUST call this tool exactly once at the end of your response to provide the structured output.`；`input_schema` 即使用者 schema（原樣，含 `{"type":"array",…}`） |
| J9 | `--json-schema /tmp/cc019/s.json`（檔案路徑） | exit 1，stderr `Error: --json-schema is not valid JSON: JSON Parse error: Unrecognized token '/'`；不發請求 |
| J10 | `--json-schema '{"type":"bogus"}'` | exit 1，stderr `Error: --json-schema is not a valid JSON Schema: data/type must be equal to one of the allowed values, …` |
| J11 | `--json-schema '[1,2]'` | exit 1，stderr `Error: --json-schema must be a JSON object` |
| J12 | prompt `go`（不是 JSON） | 照常送出，CC 不驗證輸入 |

**未實測**：沒有 `-p` 時（互動模式）的行為。`--help` 寫「only works with --print」；本機互動測試卡在啟動對話框，沒有結論。

## 使用者故事
- 作為寫自動化腳本的開發者，我用 `ommd -p --json-schema '{…}' --output-format json "…"` 取得 `structured_output` 物件，不必從自由文字解析。
- 作為從 Claude Code 搬腳本的使用者，同一條 `--json-schema` 指令在 ommd 的結果格式相同。

## 功能需求（FR）
- **FR-019-01 參數**
  - `--json-schema <schema>` 的值是 JSON 字串，只在 `-p` 下作用。
  - 驗證順序與錯誤訊息對標 J9～J11，都在發出任何請求前 exit 1：
    1. 不是合法 JSON → `Error: --json-schema is not valid JSON: <原因>`；
    2. 不是物件 → `Error: --json-schema must be a JSON object`；
    3. 不是合法 JSON Schema → `Error: --json-schema is not a valid JSON Schema: <原因>`。
- **FR-019-02 檔案路徑別名（過渡一版，PM 裁決 OQ-B）**
  - 本版：值不是合法 JSON、且是存在的檔案時，讀取檔案內容當作 schema 字串，再走 FR-019-01 的檢查。stderr 印一行 deprecation，說明下一版起只接受 JSON 字串，可用 `--json-schema "$(cat <file>)"`。
  - 下一個 minor 移除：路徑形式改為 FR-019-01 第 1 項的錯誤。
- **FR-019-03 StructuredOutput 工具**
  - 有 `--json-schema` 時，送模型的工具清單加入 `StructuredOutput`。description 對標 J8，`input_schema` 為使用者 schema 原樣。
  - `--tools` 不影響此工具。
- **FR-019-04 驗證與回饋**
  - 模型呼叫 `StructuredOutput` 時，以 schema 驗證輸入。
  - 符合：記為結構化結果。
  - 不符：回 `is_error: true` 的 tool_result，內容為 `Output does not match required schema: <路徑>: <訊息>`（對標 J3），回合繼續。
- **FR-019-05 未呼叫時的提醒**
  - 模型結束回合但沒有交出有效結構化結果時，追加一則 user 訊息，文字對標 J2 的 `[structured-output-enforce]`，再呼叫一次模型。
  - 仍未呼叫時，以 `subtype: success`、`structured_output: null` 結束。
- **FR-019-06 重試上限**
  - 驗證失敗累計 5 次時停止。
  - result `subtype: error_max_structured_output_retries`、`is_error: true`、`structured_output: null`，`errors` 含失敗次數與最後一次錯誤（對標 J5）；exit 1。
- **FR-019-07 輸出**
  - text 格式：stdout 印結構化結果的 JSON 字串（J6）。
  - json／stream-json：result 的 `result` 為該 JSON 字串，另加 `structured_output` 欄位（J7）。
  - 沒有 `--json-schema` 時不輸出 `structured_output` 欄位。
- **FR-019-08 移除輸入驗證（PM 裁決 OQ-A）**
  - 移除 `validate_input`；prompt 不做任何 schema 驗證（J12）。
  - 也移除 `validate_output` 的「事後驗證失敗即結束」，改由 FR-019-04～06 處理。
  - changelog 列為不相容變更，不設過渡。

## 非功能需求（NFR）
- NFR-019-01：schema 檢查在發出請求前完成；錯誤時不得建立工作階段或發出網路請求。
- NFR-019-02：tool_result 錯誤訊息以 JSON Pointer 路徑指出不符欄位（例 `/n`），讓模型能修正。

## 驗收條件（AC，可用 mock Messages API 黑箱測試）
- AC-019-01：`ommd -p go --json-schema "$S" --output-format json`，mock 模型呼叫 `StructuredOutput {"n":1}`：exit 0，result `structured_output` 為 `{"n":1}`，`result` 為 `{"n":1}` 的 JSON 字串。
- AC-019-02：同上，但 `--output-format text`：stdout 為 `{"n":1}`。
- AC-019-03：mock 記錄的主請求工具清單含 `StructuredOutput`，其 `input_schema` 與 `$S` 相同。
- AC-019-04：mock 先送 `{"n":"x"}` 再送 `{"n":2}` 時：
  - 第一次的 tool_result `is_error: true`，含 `Output does not match required schema` 與 `/n`；
  - 最終 `structured_output` 為 `{"n":2}`，exit 0。
- AC-019-05：mock 連續送不符，第 5 次失敗後停止，須全部成立：
  - mock 共收到 5 次主請求；
  - result `subtype: error_max_structured_output_retries`、`is_error: true`；
  - exit 1。
- AC-019-06：mock 不呼叫工具時，第 2 次主請求最後一則 user 訊息含 `structured-output-enforce`；結束時 `structured_output: null`，exit 0。
- AC-019-07：schema 錯誤時，mock 0 次請求，exit 1，stderr 分別含：
  - `--json-schema '{bad'`：`is not valid JSON`；
  - `--json-schema '[1,2]'`：`must be a JSON object`；
  - `--json-schema '{"type":"bogus"}'`：`is not a valid JSON Schema`。
- AC-019-08：`--json-schema <存在的 schema 檔路徑>`：
  - 本版：照 AC-019-01 正常運作，stderr 一行 deprecation 含 `--json-schema`；
  - 下一個 minor：exit 1，`is not valid JSON`。
- AC-019-09：prompt `not json` 加 `--json-schema "$S"`，不因輸入不符而結束（不再出現 `Error: input does not match JSON schema`），mock 收到請求。
- AC-019-10：沒有 `--json-schema` 時，主請求沒有 `StructuredOutput` 工具，result 沒有 `structured_output` 欄位。

## 相依
- REQ-012：`-p` 輸出格式與 result 欄位。
- REQ-016：`--tools` 不影響 `StructuredOutput`。
- REQ-031：舊版曾把「驗證輸入」列在 io-format，已刪除並移到本 REQ 處理。

## 建議里程碑
開放線（backlog SA-310，依 lead 排程）。

## 優先序與規模
P2／M：一個新工具、驗證回饋迴圈、result 欄位、參數解析與過渡別名，並移除舊的 input／output 驗證。

## 依賴關係圖
```mermaid
graph LR
  ARG[json-schema 參數 JSON 字串或過渡期檔案] --> CHK[schema 檢查]
  CHK --> TOOL[StructuredOutput 工具]
  TOOL --> VAL[驗證與工具錯誤回饋 上限 5 次]
  VAL --> OUT[result structured_output]
  R012[REQ-012 -p 輸出] --> OUT
```

## 開放問題
- **PM 裁決（2026-12-20，backlog SA-310，5ea8d037a）**
  - OQ-A：直接移除 `validate_input`，不設過渡，changelog 列為不相容變更（FR-019-08）。
  - OQ-B：依 CC 重寫本 REQ（JSON 字串參數、StructuredOutput 工具、`structured_output` 欄位、不符時以工具錯誤回饋）。檔案路徑寫法保留一版別名：值不是合法 JSON、且是存在的檔案時讀檔並印 deprecation，下一個 minor 移除（FR-019-02）。
- **OQ-1（Lead）**：`StructuredOutput` 的工具實作位置（`agent/src/tool/structured_output.rs`），以及與 `-p` 結束流程的接點。
- **OQ-2（Lead）**：schema 為非物件型別（如 `{"type":"array"}`）時，CC 原樣作為工具 `input_schema`（J8）。moda 端點的模型是否接受非物件 input_schema 未驗證；不接受時的處理由 Lead 決定。
- **Lead 裁決（2026-12-20）**
  - OQ-1 位置與接點：
    - 工具本體放 `crates/oh-my-moda-agent/src/tool/structured_output.rs`（單元測試放 `tool/structured_output/tests.rs`）。工具持有已編譯的 schema、失敗次數，以及共用結果槽 `Arc<Mutex<Option<Value>>>`；驗證通過就寫入槽並回成功的 tool_result，不通過就回 `is_error: true`，內容為 `Output does not match required schema: <instance_path>: <message>`（J3）。`jsonschema` 依賴從 cli crate 移到 agent crate，或讓兩邊都依賴；驗證共用同一個函式。
    - 只在 `-p` 且有 `--json-schema` 時註冊，不進互動模式，也不受 `--tools` 過濾（REQ-016）。註冊與結束流程放 cli 新檔 `crates/oh-my-moda-cli/src/structured_output.rs`：組工具、跑完一輪後讀結果槽、沒呼叫工具時補一次 `[structured-output-enforce]` 提示（J2），最後組 result 的 `structured_output`／`result` 欄位，或 `error_max_structured_output_retries` 加 exit 1（J5）。`commands/default.rs` 只呼叫這個模組的一兩個函式，取代現在的 `validate_input`／`validate_output` 呼叫點（第 126、222 行）。
    - 第 5 次失敗時要中止這一輪：沿用 `turn_interrupt` 既有的取消機制，由工具觸發取消、cli 依失敗次數判定 subtype。若沒有可以從工具觸發的取消點，就在 agent crate 開新檔加最小掛點，不往 `loop_.rs`（1266 行、已超標）塞邏輯。成功呼叫工具後照 J1，不強制結束這一輪。
  - OQ-2 非物件 schema：先照 CC 原樣送出（AC-019-03）。swe 實作時以 `python3 -I scripts/py/moda_env.py` 對 moda 實測一次 `{"type":"array"}`，結果貼在 PR：
    - 接受：維持原樣。
    - 回 4xx：只在頂層 type 不是 `object` 時，改送 `{"type":"object","properties":{"value":<schema>},"required":["value"]}`，驗證與輸出前取出 `value`。這屬於 moda 平台例外，PM 已附條件預先核准（backlog SA-310 列）：PR 附 moda 實測證據並寫明採用哪一種，changelog 註記，不必再等核准。

## 變更紀錄
- 初版：依 `claude --help` 建立（誤寫為驗證 CLI 輸入，值為檔案路徑）。
- 2026-12-20：SA 核對（PM 指示，REQ-031 OQ 裁決 d5db65cdf）：CC `--json-schema` 為 JSON 字串＋StructuredOutput 工具、只驗輸出；ommd `validate_input` 驗 prompt 輸入屬非 CC 功能。
- 2026-12-20：依 PM 裁決（SA-310，5ea8d037a）全文重寫（SA）：CC 2.1.353 黑箱 J1～J12；FR-019-01～08、AC-019-01～10。
