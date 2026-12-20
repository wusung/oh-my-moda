> **2026-12-20 SA 核對（PM 指示：核對 `json_schema::validate_input`）：本 REQ 與 CC 不符，建議重寫（待 PM 裁決，OQ-A／OQ-B）。**
>
> **CC 2.1.353 實際行為**（`claude --help` 與黑箱實測，證據 `/tmp/cc019/out/`）
> - `--json-schema <schema>`：「JSON Schema for structured output validation (only works with --print)」。
> - 值是 **JSON 字串**，不是檔案路徑：給路徑 `/tmp/cc019/s.json` 時印 `Error: --json-schema is not valid JSON: JSON Parse error: Unrecognized token '/'`，exit 1。
> - 運作方式：CC 加入一個 `StructuredOutput` 工具，`input_schema` 就是給定的 schema；模型呼叫它來交出結構化結果。
>   - 符合時：result `structured_output` 為該物件，`result` 為其 JSON 字串。
>   - 不符時（例 `{"n":"x"}`）：tool_result `is_error: true`，內容為 `Output does not match required schema: /n: must be integer`，模型可以重試。
>   - 模型沒呼叫該工具時，CC 補一次 `[structured-output-enforce] You MUST call the StructuredOutput tool…` 提示；仍未取得時 `subtype: success`、`structured_output: null`。
> - **CC 不驗證輸入**：prompt `go`（非 JSON）照常送出、exit 0。
>
> **ommd 現況**
> - `--json-schema` 是檔案路徑（`crates/oh-my-moda-cli/src/args.rs:108`）。
> - `json_schema::validate_input`（`crates/oh-my-moda-cli/src/json_schema.rs:79`，呼叫點 `commands/default.rs:126`）用 schema 驗證 **prompt 輸入**，不符就以 mismatch 結束。這是依本 REQ 舊 FR-019-02 做的，CC 沒有這個行為，屬非 CC 功能。
> - `validate_output`（`json_schema.rs:87`，`default.rs:222`）事後驗證最終文字，不符就結束；CC 是用工具回饋讓模型修正，不會直接結束。
>
> **SA 建議**
> - OQ-A（PM）：移除 `validate_input`（非 CC）。建議直接移除，因為任何帶 `--json-schema` 且 prompt 不是 JSON 的呼叫都會被它擋下。若要過渡，可保留一版並印 deprecation。
> - OQ-B（PM）：本 REQ 依 CC 重寫（JSON 字串參數、StructuredOutput 工具、`structured_output` 結果欄位、不符時以工具錯誤回饋）。建議由 SA 重寫並另排程；路徑形式是否保留一版別名，一併裁決。
> - 以下保留原文作為紀錄，待重寫。

# 功能說明
`--json-schema <path>` 允許使用者提供一個 JSON Schema 檔案，用於驗證 CLI 輸入/輸出資料的結構與型別。

# Claude Code 行為（來源）
根據 `claude --help` 文件說明：
- `--json-schema <json-schema>`: 指定 JSON Schema 以驗證指令的參數與回應。{: .claude-help}

# 使用者故事
作為開發者，我希望在執行 CLI 時能以 JSON Schema 來驗證傳入的參數，以保證資料完整性並防止錯誤的輸入。

# 功能需求 (FR)
- FR-019-01: 系統必須接受 `--json-schema` 參數，並在執行指令前載入指定的 JSON Schema 檔案。
- FR-019-02: 若提供的資料不符合 schema，系統必須回報錯誤訊息 `Error: input does not match JSON schema`，並以非零退出碼結束。
- FR-019-03: 若未提供 `--json-schema`，系統應使用預設的寬鬆驗證或不做驗證。

# 非功能需求 (NFR)
- NFR-019-01: 讀取與驗證 schema 的延遲不得超過 30ms。
- NFR-019-02: 錯誤訊息必須以可機器解析的 JSON 格式回傳。

# 驗收條件（可測試）
- AC-019-01: 執行 `ommd --json-schema schema.json --print "test"`，若 `schema.json` 定義正確，系統正常輸出 `test`，退出碼 0。
- AC-019-02: 若 `schema.json` 定義的欄位缺失或類型錯誤，系統回報 `Error: input does not match JSON schema`，退出碼非 0。

# 變更紀錄
- 2026-12-20：SA 核對（PM 指示，REQ-031 OQ 裁決 d5db65cdf）：CC `--json-schema` 為 JSON 字串＋StructuredOutput 工具、只驗輸出；ommd `validate_input` 驗 prompt 輸入屬非 CC 功能；建議移除並重寫本 REQ（OQ-A／OQ-B 待 PM）。
