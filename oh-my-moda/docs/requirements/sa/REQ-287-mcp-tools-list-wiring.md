# REQ-287：MCP tools/list 接線（`mcp__<server>__<tool>` 個別工具）

**狀態：** 草案（2026-12-20，SA；backlog SA-305，PM 87e8638a5）

## 功能描述
連上每個 MCP server 後呼叫 `tools/list`，把該 server 的每個工具以 `mcp__<server>__<tool>` 的個別工具提供給模型：名稱、description、inputSchema 都取自 `tools/list`，呼叫走 D-036 的 stdio transport。server 啟動失敗或 `tools/list` 失敗時，不註冊該 server 的工具，並在 `--debug` 與錯誤輸出寫明 server 與原因。權限規則以 `mcp__<server>__<tool>` 比對，對標 Claude Code。

本 REQ 引用 REQ-005（MCP 本體）並補其缺口：REQ-005 FR-005-03 只規定一個通用 `mcp` 工具，模型看不到各 server 的工具清單。`tools/list` 接線原列在 REQ-183（tool search，SA-183，Deferred）的前提中，改由本 REQ（SA-305）負責；REQ-183 只保留 deferred 載入與 `ToolSearch`。

## 現況（依據）
`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-036.md` PM 判定（2026-12-20 11:18，rc.8 00525cb26）：
- D-036 stdio transport 驗收 PASS（spawn、initialize、tools/call、resources/read、結束收子程序）。
- #1b-list ⏭：`tools/list` 沒有呼叫者。
- #5 疑點：真實模型 7 次中 5 次成功；失敗時模型說看不到 server `t`。原因是 ommd 只給模型一個通用 `mcp` 工具、沒有列出各 server 的工具；Claude Code 會把 `tools/list` 結果以 `mcp__<server>__<tool>` 個別工具提供給模型。

## Claude Code 行為（來源）
https://code.claude.com/docs/en/permissions（2026-12-20 擷取，逐字）：
- 「To match every tool from an MCP server, write `mcp__<server>__*`. To match one tool, write its full name, `mcp__<server>__<tool>`.」
  - 「`mcp__puppeteer` matches any tool provided by the `puppeteer` server」
  - 「`mcp__puppeteer__*` uses wildcard syntax and also matches all tools from the `puppeteer` server」
  - 「`mcp__puppeteer__puppeteer_navigate` matches the `puppeteer_navigate` tool provided by the `puppeteer` server」
- 「Names with characters such as `.` or spaces: those characters become `_`, so for a server you configured as `my.server`, write `mcp__my_server__*`」
- 「A `<server>` that contains `__` or ends in `_`: write the wildcard form, `mcp__<server>__*`, with the whole name… The bare `mcp__reports__v2` and the shorter `mcp__reports` don't match its tools as allow rules, because Claude Code reads both as rules for a server named `reports`. As a deny or ask rule, though, each of those two names also covers every tool of the `reports__v2` server.」
- 「Deny and ask rules also accept glob patterns in the tool-name position… `"mcp__*"` matches every MCP tool across all servers. A tool matched by a bare-name glob deny rule is removed from Claude's context」
- 「Allow rules accept tool-name globs only after a literal `mcp__<server>__` prefix… An unanchored allow glob such as `"*"`, `"B*"`, or `"mcp__*"` is skipped and doesn't auto-approve anything.」
- 「Write allow rules for MCP tools without a specifier… If you add one to allow only some of a tool's calls, the rule doesn't match any call.」

https://code.claude.com/docs/en/mcp（2026-12-20 擷取）：
- plugin 形式：「`mcp__plugin_<plugin-name>_<server-name>__<tool-name>`, where any character outside `A-Z`, `a-z`, `0-9`, `_`, and `-` is replaced with `_`.」
- 「`claude -p` run, first connection fails: The run continues without the server's tools.」
- 「Interactive session, stdio server exits or fails to start: Claude Code marks the server as failed.」
- `list_changed`：「In non-interactive mode with the `-p` flag… Claude Code refreshes only the tool list on these notifications… If a refresh request fails, Claude Code keeps the server's previously discovered tools」

## 使用者故事
作為設定了 MCP server 的使用者，我希望模型直接看到每個 MCP 工具的名稱、說明與參數，像內建工具一樣呼叫，而不是透過一個通用 `mcp` 工具猜 server 與工具名稱；同時能用 `mcp__<server>__<tool>` 寫 allow／deny 規則。

## 功能需求 (FR)
- FR-287-01（tools/list）：每個 server 完成 initialize 後呼叫 `tools/list`（支援 `nextCursor` 分頁直到取完）。
- FR-287-02（命名）：工具名 `mcp__<server>__<tool>`；`<server>`、`<tool>` 中 `A-Z a-z 0-9 _ -` 以外的字元換成 `_`（對標 CC）。plugin 提供的 server 用 `mcp__plugin_<plugin>_<server>__<tool>`（plugin MCP 落地時適用）。
- FR-287-03（工具定義）：送給模型的工具定義中，description 取 `tools/list` 的 `description`（缺漏時空字串），input schema 取 `inputSchema` 原樣；不得改寫或截掉欄位（例外只有 FR-287-12、13；長度上限另見 NFR-287-03）。
- FR-287-04（呼叫）：模型呼叫 `mcp__<server>__<tool>` 時，以原始（未正規化）工具名對該 server 送 `tools/call`，走 D-036 stdio transport；結果轉為 tool_result。`isError` 判定依 D-038，不在本 REQ。
- FR-287-05（失敗不註冊）：server 啟動失敗、initialize 失敗、`tools/list` 失敗或逾時（`MCP_TIMEOUT`），該 server 的工具一律不註冊；其他 server 照常。`-p` 執行繼續、不因單一 server 失敗而結束（對標 CC）。
- FR-287-06（錯誤輸出）：FR-287-05 的每次失敗必須在 stderr 輸出一行，含 server 名稱與原因（例：`ommd: MCP server "t" failed: tools/list timed out after 10000ms`）；`--debug` 另輸出完整細節（spawn 指令、JSON-RPC 錯誤碼與訊息）。stdout 與 `--output-format json` 的結果不得混入這些訊息。
- FR-287-07（名稱衝突）：正規化後兩個工具同名時（同 server 內或跨 server），兩者都不註冊並依 FR-287-06 輸出衝突訊息；不得默默覆蓋。
- FR-287-08（通用 `mcp` 工具）：個別工具註冊後，REQ-005 FR-005-03 的通用 `mcp` 工具不再提供給模型做 tools/call（resources 讀取仍可保留，Lead 定）；`/mcp` 與 `ommd mcp` 命令不受影響。
- FR-287-09（權限規則比對）：allow／ask／deny 以工具全名比對，規則語法對標 CC：
  - `mcp__<server>` 與 `mcp__<server>__*`：該 server 全部工具。
  - `mcp__<server>__<tool>`：單一工具；`mcp__<server>__<prefix>*`：該 server 的部分工具。
  - deny／ask 可用 `mcp__*` 涵蓋所有 MCP 工具；allow 的 glob 必須以字面 `mcp__<server>__` 開頭，`*`、`mcp__*` 等未錨定的 allow glob 略過、不放行。
  - deny 命中的工具不送給模型（從 context 移除）。
  - allow 規則帶 specifier（括號）時不匹配任何呼叫。
  - 參數級 deny／ask（`mcp__<server>__<tool>(<param>:<pattern>)`）依 REQ-266／SA-272，本 REQ 只要求共用同一套工具名比對，不重寫參數語意。
  - server 名含 `__` 或以 `_` 結尾時的比對依 CC 上述規則。
- FR-287-10（預設權限）：MCP 工具視為需要核准的工具，沿用現行權限模式（REQ-152）；`-p` 未經 allow 的呼叫依現行非互動規則處理。
- FR-287-11（list_changed）：收到 `notifications/tools/list_changed` 時重新 `tools/list` 並更新該 server 的工具；失敗時保留先前的工具清單（對標 CC）。

## schema 相容（SA-417；sa 2026-12-31）

### CC 實測（2.1.358，非必要流量關閉）與文件

文件：https://code.claude.com/docs/en/mcp#tool-input-schemas-with-a-root-level-combinator 、`#tools-with-invalid-input-schemas`、`#tools-with-names-longer-than-128-characters`。輸出：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-417/out/`（`cc-2.txt`、`cc-3.txt`；ommd 0 為 `ommd-2.txt`）。

| 伺服器給的 `inputSchema` | CC 送出 | ommd 現況 |
|---|---|---|
| 頂層 `anyOf`／`oneOf`（根有 `type: object`） | 各分支 `properties` 併入根；根 `required` 保留、分支 `required` 不進 `required`（`required: []`）；加 `additionalProperties: true`；description 前面加 `Input constraint: Provide parameters for at least one of: (a) or (b).`（`oneOf` 為 `exactly one of`）加空行 | 原樣送出 |
| 頂層 `allOf` | `properties` 與 `required` 聯集；前置句 `Input constraint: all listed parameters apply together (flattened from a JSON Schema allOf).` | 原樣送出 |
| 兩分支同名不同型別 | 該屬性成為 `anyOf: [<型別1>, <型別2>]` | 原樣送出 |
| 分支為 `$ref` | 解開併入，保留 `$defs` | 原樣送出 |
| 分支不是物件（`string`／`integer`） | `properties: {}`，前置句改為 `...at least one of the documented parameter groups (flattened from a JSON Schema anyOf).` | 原樣送出 |
| `properties` 內層的 `anyOf` | 不改 | 相同 |
| 根沒有 `type: object`（只有 `anyOf`／`allOf`、只有 `properties`、`type: string`） | 不送出，沒有看到記錄〔實測；文件未寫〕 | 原樣送出 |
| 頂層屬性名不符 `^[a-zA-Z0-9_.-]{1,64}$` | 不送出 | 原樣送出 |
| 不符 JSON Schema 2020-12 meta-schema（沒有 `$schema` 或宣告 2020-12） | 不送出；宣告 draft-07 者照送 | 原樣送出 |
| 完整名稱 128／129 字元 | 送出／不送出 | 相同（FR-287-07 之後的長度檢查，`tool/mcp/naming.rs`） |

排除時 CC 記 log：`MCP server "s" Skipping tool "<名>": its input schema would be rejected by the Anthropic API (<原因>). Other tools from this server remain available.`；超長名稱記 `Tool "<全名>" is not sent to Claude: its name has <N> characters and the API accepts at most 128`。因 schema 被排除的工具（不含超長名稱）另以系統訊息 `# Unavailable MCP Tools` 告訴模型名稱、server 與原因，並聲明引號內是資料、不是指示。`-p` 的 stderr 沒有輸出。

ommd 現況：`crates/oh-my-moda-agent/src/tool/mcp/server_tool.rs:45` 直接回傳 `inputSchema`。一個頂層 `anyOf` 或壞 schema 的工具會讓整個模型請求 400〔文件；未對 moda 端點實測〕。

### 需求

- FR-287-12（攤平）：根為 `type: object` 且含 `anyOf`／`oneOf`／`allOf` 時，依上表攤平並加前置句；呼叫時把模型給的參數原樣交給 server，組合條件由 server 驗證。
- FR-287-13（排除）：根不是 `type: object`、頂層屬性名不合規、不符 2020-12 meta-schema（宣告其他版本者不檢查 meta-schema）、或攤平後仍不合規的工具不送給模型；同 server 其他工具照常。
- FR-287-14（告知）：每個排除的工具依 FR-287-06 輸出一行（含 server、工具名、原因），並讓模型知道被排除的工具與原因（比照 CC 的段落，原因字串視為資料）。stderr 一行是 ommd 沿用 FR-287-06 的自訂行為（CC 只寫 log）。
- FR-287-15（重新載入）：`list_changed` 或重連後重新判定；修好的工具回到清單。

### 驗收條件

- AC-287-14（FR-287-12）：stub server 給 `anyOf`、`oneOf`、`allOf` 三個工具 → 第一個請求的 schema 沒有根層組合關鍵字、屬性齊全、description 前置句如表。對照：內層 `anyOf` 逐字不變。
- AC-287-15（FR-287-13）：`bad key!`、65 字元屬性名、`type: "strin"`、根 `type: string` 各一個工具＋一個正常工具 → 只送出正常工具，請求成功。對照：同一個 `strin` 工具加 `$schema` draft-07 → 送出。
- AC-287-16（FR-287-14）：AC-287-15 的每個工具在 stderr 有一行，模型請求中有排除清單；全部合規時兩者都沒有。
- AC-287-17（FR-287-12）：模型呼叫攤平後的工具 → server 收到的 arguments 與模型給的相同。

### 待決事項（預設做法）

- OQ-4：非 Anthropic 端點（moda／OpenAI 相容）是否同樣攤平與排除。預設：同樣做（工具集合不隨模型改變；端點是否拒絕根層組合未實測）。
- OQ-5：根沒有 `type: object` 但只有 `properties` 時是否補上 `type`。預設：照 CC 實測排除。
- PM 裁決（2026-12-31）：OQ-4、OQ-5 照預設。

## 非功能需求 (NFR)
- NFR-287-01：工具註冊只在 `crates/oh-my-moda-agent/src/tool/builtin.rs` 的清單機制或其 MCP 擴充點登記一處，不在各模式重複 `register_tool`；MCP 工具轉接器放獨立檔。
- NFR-287-02：多個 server 平行 initialize＋`tools/list`，啟動總延遲不超過最慢 server 的時間加 10%。
- NFR-287-03：單一工具名全長超過 128 字元時不註冊並依 FR-287-06 輸出（CC 文件將超過 128 字元列為工具缺失原因）。
- NFR-287-04：`cargo test --workspace` 全綠；新增 stub stdio server 的整合測試。

## 驗收條件（可測試；自產 stdio stub server＋假 moda 端點，沿用 D-036.sh 手法）
- AC-287-01（個別工具）：stub server `t` 的 `tools/list` 回 `echo`（含 description 與 inputSchema）與 `slow`；`ommd -p` 對假端點的第一個請求中，tools 陣列含 `mcp__t__echo` 與 `mcp__t__slow`，description 與 input_schema 與 stub 回傳一致。
- AC-287-02（呼叫）：假端點回 tool_use `mcp__t__echo {"text":"hi"}` → stub 收到 `tools/call` name=`echo`、arguments=`{"text":"hi"}`；第二個請求含對應 tool_result。
- AC-287-03（正規化）：server 名 `my.srv`、工具名 `get data` → 工具名 `mcp__my_srv__get_data`；呼叫時 stub 收到原名 `get data`。
- AC-287-04（分頁）：stub 分兩頁（`nextCursor`）回 3 個工具 → 3 個都註冊。
- AC-287-05（啟動失敗）：設定 server `bad`（command 不存在）與 `t` → 請求中只有 `mcp__t__*`；stderr 含 `bad` 與原因；`ommd -p` 正常完成，exit 0；stdout 不含該錯誤。
- AC-287-06（tools/list 失敗）：stub 對 `tools/list` 回 JSON-RPC error → 該 server 無工具註冊，stderr 含 server 名與錯誤訊息；`--debug` 輸出含 JSON-RPC 錯誤碼。
- AC-287-07（tools/list 逾時）：stub 不回 `tools/list`，`MCP_TIMEOUT=1000` → 約 1 秒後放棄，該 server 無工具，stderr 寫明逾時。
- AC-287-08（deny）：settings deny `mcp__t__slow` → 請求 tools 陣列不含 `mcp__t__slow`、含 `mcp__t__echo`；deny `mcp__t` 或 `mcp__*` → 不含任何 `mcp__t__*`。
- AC-287-09（allow）：`-p` 下 allow `mcp__t__*` → `mcp__t__echo` 呼叫不需核准即執行；allow `mcp__*` → 不放行（依現行非互動規則拒絕或詢問）；allow `mcp__t__echo(text:hi)` → 不放行。
- AC-287-10（參數級規則一致）：只以 `--disallowedTools 'mcp__t__echo(text:secret*)'` 驗證（PM 2026-12-20 OQ-1(a)）：對 `mcp__t__echo {"text":"secret1"}` 拒絕（stub 未收到 tools/call，tool_result 為權限拒絕且 is_error），對 `{"text":"ok"}` 正常執行（依 SA-272 實作，驗證共用工具名比對）。設定檔來源的參數級規則依 REQ-266，不在本 AC。
- AC-287-11（名稱衝突）：stub 回 `a.b` 與 `a_b` 兩工具 → 兩者都不註冊，stderr 寫明衝突。
- AC-287-12（list_changed）：stub 在第一次 tools/call 後送 `notifications/tools/list_changed` 並新增 `extra` → 之後的模型請求含 `mcp__t__extra`。
- AC-287-13（D-036 #5 回歸）：以真實 moda 模型執行 D-036.sh Run A 的提示 10 次，模型都以 `mcp__t__echo` 成功呼叫（不再出現「看不到 server t」）。

## 相依
- REQ-005（MCP 本體；本 REQ 補 FR-005-03 的工具暴露方式）。
- D-036（stdio transport，驗收 PASS）；D-038（`isError` 判定）。
- REQ-152（權限模型）、REQ-266／SA-272（MCP 參數級 deny／ask）。
- 後續：REQ-183（tool search，SA-183）在本 REQ 之上做 deferred 載入；REQ-286 `/mcp`（SA-304 第二批）顯示 server 工具數與狀態。

## 建議里程碑
M2：D-036 已 PASS，可直接排。

## 優先序與規模
P1／M（PM 定優先序；D-036 #5 顯示目前模型呼叫 MCP 工具不穩定）。

## 依賴關係圖（Mermaid）
```mermaid
graph LR
  REQ-005[REQ-005 MCP] --> REQ-287[REQ-287 tools/list 接線 SA-305]
  D-036[D-036 stdio transport] --> REQ-287
  REQ-152[REQ-152 權限模型] --> REQ-287
  REQ-266[REQ-266 參數級規則 SA-272] --- REQ-287
  REQ-287 --> REQ-183[REQ-183 tool search SA-183]
  REQ-287 --> REQ-286[REQ-286 /mcp 選單]
```

## 開放問題（待裁決）
- OQ-1（PM 2026-12-20 裁決＋SA 實測）：(a) AC-287-10 改只用 `--disallowedTools` 驗證（已修訂）；(b) REQ-266／SA-272 暫不改；(c) SA 以 CC 2.1.353 黑箱實測：設定檔中帶括號的 `mcp__` 參數級 deny **實際生效**、互動啟動與 `claude doctor` 皆無無效設定提示，官方文件「略過」與實際不符，結果記於 REQ-266「CC 2.1.353 黑箱實測」節。
- OQ-2（Lead）：通用 `mcp` 工具的去留（FR-287-08：tools/call 部分移除；resources 讀取是否保留或另以 CC 的 resource 工具形式提供）。
- OQ-3（Lead）：MCP 工具名正規化後超過模型端點工具名限制（moda／OpenAI 相容端點常見 64 字元）時的處置；CC 文件只寫 128。

### Lead 裁決（2026-12-20）
- **OQ-2：通用 `mcp` 工具整個不再提供給模型**；resources 改以 CC 的兩個工具形式提供：`ListMcpResourcesTool`（輸入 `server` 選填；回各 server 的 `resources/list`）與 `ReadMcpResourceTool`（輸入 `server`、`uri`；走 D-036 的 `resources/read`）。兩者只在至少一個 server 連線成功時註冊，權限規則以這兩個工具名比對。現有通用工具的實作檔改為這兩個工具的轉接（不留兩套）；`/mcp`、`ommd mcp` 不受影響。理由：對標 CC 的工具面；保留通用工具會讓模型在個別工具與通用工具間二選一，正是 D-036 qa #5 不穩的來源。
- **OQ-3：依實際送出的端點套上限，超過就不註冊，不截斷、不雜湊。** Anthropic Messages 路徑上限 128（NFR-287-03）；moda／OpenAI 相容路徑上限 64。超過時依 FR-287-06 在 stderr 輸出一行，含 server、原始工具名、正規化後長度與該端點上限；其餘工具照常。理由：權限規則與使用者設定以全名比對，截斷或雜湊會讓名稱不可預測且可能撞名（FR-287-07）；明確不註冊＋訊息最可除錯。上限值放單一常數，與端點型別綁定，測試對兩種端點各驗一次。

## 變更紀錄
- 2026-12-20：初版（依 PM backlog 87e8638a5；依據 D-036.md PM 判定 #5 疑點）。
- 2026-12-20：PM 採用（backlog 758baa7c7，SA-305）；OQ-1 裁決：AC-287-10 改只用 `--disallowedTools` 驗證；CC 實測結果寫入 REQ-266。
- 2026-12-31：SA-417 新增 schema 相容（FR-287-12～15、AC-287-14～17、OQ-4、OQ-5），FR-287-03 加例外（sa，CC 2.1.358 實測）。

## CC 2.1.358 實測：`mcp__<server>` deny 與 resource 工具 （sa 2027-01-01，`docs/architecture/SA-3SHORT/`，bwrap 斷網、假 HOME 與假 managed 檔）

| deny | `mcp__srv__*` 工具 | `ListMcpResourcesTool`／`ReadMcpResourceTool` 讀 `srv` |
|---|---|---|
| `mcp__srv`、`mcp__srv__*`（user settings）、`--disallowedTools mcp__srv`、managed `mcp__srv` | 移除 | **仍可列出與讀取內容** |
| `ReadMcpResourceTool` | 保留 | 列出可、讀取回「No such tool available…disabled for this session」 |

ommd 是否比 CC 嚴格（deny 伺服器時一併擋 resource）待 pm 裁決。

**PM 裁決（2027-01-01）：照 CC，不擋 resource**（與 SA-352「deny 不擋 prompt」一致；要整台封鎖用 `deniedMcpServers`，寫入 `docs/usage.md`）。
