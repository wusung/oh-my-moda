# REQ-031：`-p` 輸入格式 `--input-format text|stream-json`（含 `--output-format` 值域核對）

**狀態：** PM 已採用（2026-12-20，backlog d5db65cdf；backlog SA-031）

## 功能描述
讓 `ommd -p` 對標 Claude Code 的 `--input-format`：

- `text`（預設）：prompt 來自位置參數及／或 stdin 純文字。
- `stream-json`：stdin 為 JSONL，每行一則 SDK user 訊息。程序逐則處理，每則各產生一個 `result`，stdin EOF 後結束。這是 SDK／host 程式長連線驅動 ommd 的輸入通道。

`--output-format` 本身的輸出規格屬 REQ-012。本 REQ 只核對舊 REQ-031 寫過的值域（移除 `yaml` 等非 CC 值），以及與 `--input-format` 的相依檢查。

### 範圍外（已有其他 REQ）
- `--json-schema`：REQ-019-json-schema。
- `--prompt-suggestions`：REQ-046／REQ-198。
- `--replay-user-messages`：REQ-049。
- `--include-partial-messages`：REQ-012。
- stream-json 輸入中的 control 協定（`control_request`／`can_use_tool` 等）：REQ-043 P11／P12。

## 現況（ommd，main bf2c1371e）
- **`--output-format`**
  - `crates/oh-my-moda-cli/src/args.rs:123-125`，`value_parser = ["text", "json", "stream-json"]`，值域與 CC 相同。
  - 輸出實作：`crates/oh-my-moda-cli/src/commands/default.rs:164-236`。
- **`--input-format`**：不存在（`args.rs` 無此欄位，rc.11 `unexpected argument`）。
- **text 輸入**
  - `default.rs:106-121`：有位置參數時**完全不讀 stdin**；只有沒有位置參數且 stdin 非 TTY 時才把 stdin 當 prompt。
  - CC 是「位置參數＋換行＋stdin」合併（實測 I2）。
- **與 CC 不一致的檢查**
  - `crates/oh-my-moda-cli/src/main.rs:126-129`：非 `-p` 給 `--output-format`（非 text）→ exit 2。CC 在互動模式靜默忽略（實測 O5）。
  - `--output-format stream-json` 不要求 `--verbose`。CC 在 `-p` 下要求（實測 O3）。屬 REQ-012 範圍，見 OQ-3。
  - 非法值：clap 預設 exit 2。CC 為 exit 1（實測 O4）。REQ-012 FR-012-09 寫 exit 2，見 OQ-3。
- `--replay-user-messages`（`default.rs:91-100`）把 stdin 原文印回 stdout，未解析 JSONL；正式行為須以 stream-json 輸入為前提（REQ-049）。

## Claude Code 行為（來源）

### 官方文件與 `--help`（2026-12-20 讀取，逐字引用）
- https://code.claude.com/docs/en/cli-reference
  - `--input-format`：「Specify input format for print mode (options: `text`, `stream-json`)」，範例 `claude -p --input-format stream-json --output-format stream-json --verbose`。
  - `--output-format`：「Specify output format for print mode (options: `text`, `json`, `stream-json`)」。
  - `--max-turns`：「With `--input-format stream-json`, a message still queued when the limit ends a turn stays queued and starts a new turn with its own limit」。
- `claude --help`（2.1.353）
  - 「--input-format <format>  Input format (only works with --print): "text" (default), or "stream-json" (realtime streaming input) (choices: "text", "stream-json")」
  - 「--output-format <format>  Output format (only works with --print): "text" (default), "json" (single result), or "stream-json" (realtime streaming) (choices: "text", "json", "stream-json")」
- SDK 訊息型別（https://code.claude.com/docs/en/agent-sdk/typescript#sdkusermessage ，2026-12-20 讀取）：`SDKUserMessage = { type: "user"; message: MessageParam; parent_tool_use_id: string | null; … }`，另有 `uuid`、`session_id`、`priority`、`shouldQuery`、`pasted_content` 等選用欄位。

### CC 2.1.353 黑箱實測（2026-12-20，SA）

**環境**
- 本機假 Anthropic Messages API（`127.0.0.1:18430`），隔離 `CLAUDE_CONFIG_DIR`，假金鑰。
- stdin 由檔案導入。
- 判讀：假 API 主請求的 user 訊息內容，以及 stdout 的 result 行。
- 證據：`/tmp/cc-sa030/out/<案例>/`（暫存，未進 repo）。

| # | 指令（皆加 `-p`） | stdin | 結果 |
|---|---|---|---|
| I1 | `claude -p`（無位置參數） | `PIPED-CTX\n` | exit 0，user 內容 `PIPED-CTX\n` |
| I2 | `claude -p go` | `PIPED-CTX\n` | exit 0，user 內容 `go\nPIPED-CTX\n`（**位置參數在前、換行、stdin 在後**） |
| I3 | `claude -p --input-format text` | `PIPED-CTX\n` | 與 I1 相同（text 為預設） |
| I4 | `--input-format yaml` | — | exit 1，stderr `error: option '--input-format <format>' argument 'yaml' is invalid. Allowed choices are text, stream-json.` |
| I5 | `--input-format stream-json`（output 為 text 或 json） | 一則 user | exit 1，stderr `Error: --input-format=stream-json requires output-format=stream-json.`，0 個請求 |
| I6 | `--input-format stream-json --output-format stream-json`（無 `--verbose`） | 一則 user | exit 1，stderr `Error: When using --print, --output-format=stream-json requires --verbose` |
| I7 | `--input-format stream-json --output-format stream-json --verbose` | 兩則 user（`SJ-MSG-1`、`SJ-MSG-2`） | exit 0，2 個 API 請求（第二個請求含第一輪歷史）；stdout 有 2 個 `system`、2 個 `assistant`、**2 個 `result`**（各 `subtype: success`） |
| I8 | 同 I7，另給位置參數 `go` | 一則 `SJ-MSG-1` | exit 0，只送 `SJ-MSG-1`，**位置參數被忽略** |
| I9 | 同 I7 | `{"type":"user","message":{"role":"user","content":[{"type":"text","text":"ARR-1"},{"type":"text","text":"ARR-2"}]}}` | exit 0，兩個 text block 原樣送出 |
| I10 | 同 I7 | 第一行 `{"type":"foo","x":1}`，第二行一則 user | exit 0，未知 type 行靜默略過，只處理 user |
| I11 | 同 I7 | `not json` | exit 1，stderr `Error parsing streaming input line (type=unknown, 8 chars): SyntaxError`，0 個請求 |
| I12 | 同 I7 | 空 | exit 0，stdout 無任何輸出，0 個請求 |
| I13 | 同 I7，以 driver 程式寫入一則 user 後**不關閉 stdin**，讀到 `result` 才關閉 | 一則 user | 收到 `result`（`success`），之後關閉 stdin，exit 0：CC 逐行處理，不等 EOF（`/tmp/cc-sa030/out/sj_open/`） |
| O1 | `--output-format yaml` | — | exit 1，stderr `error: option '--output-format <format>' argument 'yaml' is invalid. Allowed choices are text, json, stream-json.` |
| O2 | `--output-format text` / `json` | — | exit 0。text：stdout 為回覆文字 `DONE`；json：單一物件 `type: result`、`subtype: success`、`result: "DONE"` |
| O3 | `--output-format stream-json`（無 `--verbose`） | — | exit 1，stderr `Error: When using --print, --output-format=stream-json requires --verbose` |
| O4 | 非法值（I4、O1） | — | exit **1**（非 2） |
| O5 | 互動模式（pty）`claude --output-format json`，輸入 `go` | — | 照常進入互動並回覆，未報錯（旗標被忽略） |
| O6 | 互動模式（pty）`claude --input-format stream-json` | — | 啟動即 `Error: --input-format=stream-json requires output-format=stream-json.` 並結束 |

**stdin 等待（CC 2.1.357，2026-12-24）**：W1～W5 為 lead 實測（`ommd-sandbox/lead-stdin/t.py`），W6 起為 SA 實測（`ommd-sandbox/sa-tmp/sa-oq/p31.txt`、`p31b.txt`）。

| # | 情境 | 結果 |
|---|---|---|
| W1 | `-p go`，管線開著沒有資料 | 3 秒後只送 `go`，exit 0，印警告 |
| W2 | `-p go`，1 秒後有資料並關閉 | 合併送出，沒有警告 |
| W3 | `-p go`，5 秒後才有資料 | 3 秒後只送 `go`，晚到的資料不採用，印警告 |
| W4 | `-p go`，1 秒後有資料但不關閉 | 一直等到關閉 |
| W5 | `-p` 沒有參數，管線開著沒有資料，或 5 秒後才有 | 3 秒後 exit 1，0 個請求，印警告與錯誤 |
| W6 | 1 秒一筆、6 秒再一筆後關閉，有參數與無參數 | 兩筆都收到，沒有警告 |
| W7 | stdin 是檔案、`/dev/null`、已關閉、立即關閉的管線 | 不等待，沒有警告；沒有參數又沒有內容時 exit 1，只印錯誤 |
| W8 | `--output-format json`，管線開著沒有資料 | 警告在 stderr，stdout 不受影響 |
| W9 | `--input-format stream-json`，12 秒沒有資料；或 6 秒後才有訊息 | 一直等待，沒有警告；6 秒後的訊息照常處理，沒有資料而關閉時 exit 0 |

## 使用者故事
- 作為 SDK host 開發者，我以 `ommd -p --input-format stream-json --output-format stream-json --verbose` 啟動一個長連線程序，逐行寫入 user 訊息，每則讀到一個 `result`，不必每輪重啟程序。
- 作為 shell 腳本作者，我用 `git diff | ommd -p "review this"`，期待 ommd 把指示與 diff 一起送給模型（與 CC 相同），而不是丟掉 stdin。

## 功能需求（FR）
- **FR-031-01 旗標與值域**
  - 新增 `--input-format <format>`，值域 `text`（預設）、`stream-json`，大小寫敏感。
  - 其他值：exit 1，stderr `error: option '--input-format <format>' argument '<v>' is invalid. Allowed choices are text, stream-json.`（對標 I4）。
- **FR-031-02 text 輸入合併**
  - `-p` 且 stdin 非 TTY 時讀取 stdin。
  - 有位置參數時，送出的 user 內容為 `<位置參數>\n<stdin 原文>`；無位置參數時為 stdin 原文（對標 I1、I2）。
  - stdin 為空時只用位置參數。
  - 兩者皆空：沿用 REQ-012 的錯誤。
  - **等待上限（2026-12-24，照 CC）：** 開始讀取後 3 秒內沒有收到任何資料，也沒有遇到 EOF，就不再等待，之後到達的資料不採用。stderr 印一行：`Warning: no stdin data received in 3s, proceeding without it. If piping from a slow command, redirect stdin explicitly: < /dev/null to skip, or wait longer.`
    - 有位置參數：只用位置參數送出，結束碼依結果而定。
    - 沒有位置參數：不發請求，exit 1，警告之後再印 `Error: Input must be provided either through stdin or as a prompt argument when using --print`。
  - 3 秒內收到第一筆資料後，改為一直讀到 EOF，沒有時間上限。
  - stdin 是檔案、`/dev/null`、已關閉，或管線立即關閉時，會馬上得到資料或 EOF，不等待也不印警告。
  - 警告在所有 `--output-format` 都只寫到 stderr。
  - `--input-format stream-json` 沒有這個上限，一直等到 EOF。
- **FR-031-03 stream-json 前置檢查**（在任何 API 請求前）
  - output-format 不是 `stream-json`：exit 1，stderr `Error: --input-format=stream-json requires output-format=stream-json.`（對標 I5）。
  - 此檢查不論是否 `-p` 都做（對標 O6）。
- **FR-031-04 stream-json 讀取**
  - 逐行讀 stdin，每行一個 JSON 物件。
  - `type: "user"`：取 `message`（`role: user`，`content` 為字串或 content block 陣列）作為一輪輸入，原樣送給模型（對標 I9）。
  - 其他 `type`：靜默略過（對標 I10）。control 類訊息由 REQ-043 處理。
  - 非 JSON 行：exit 1，stderr `Error parsing streaming input line (type=unknown, <n> chars): SyntaxError`（對標 I11）。
  - 有 `--input-format stream-json` 時忽略位置參數 prompt（對標 I8）。
- **FR-031-05 多輪與輸出**
  - 多則 user 訊息可能被批次合併為同一輪輸送（實測：M2、M3 合併為一輪 `M2\nM3`），因此 `result` 數可能少於 stdin 訊息數；合併後的訊息內容以實際傳送的為準。
  - 每輪結束輸出一個 `result` 行（對標 I7）。
  - stdin EOF 且最後一輪完成後結束程序：**結束碼依最後一個回合**：最後一輪成功則 exit 0（即使前面輪次有 `is_error`）；最後一輪 `is_error` 則非 0（依 REQ-012 規則）。
  - 空 stdin：exit 0、不輸出（對標 I12）。
- **FR-031-06 `--output-format` 值域**
  - 維持 `text`、`json`、`stream-json`；不新增 `yaml`、`markdown`、`plain` 等值（對標 O1）。
  - 非法值的 exit code 與 `--verbose` 要求依 OQ-3 裁決修正。
- **FR-031-07 互動模式**
  - `--output-format`、`--input-format text` 在互動模式靜默忽略，不報錯（對標 O5）。
  - `ommd` 現行 `main.rs:126-129` 的 exit 2 檢查改為忽略。

## 非功能需求（NFR）
- NFR-031-01：stream-json 讀取為串流處理。逐行讀到即處理，不得等 stdin EOF 才開始第一輪（host 長連線場景，對標 I13）。
- NFR-031-02：stdout 在 stream-json 下只含 JSONL，診斷訊息一律走 stderr。每行輸出後立即 flush。

## 驗收條件（AC）
以假 API（記錄請求 body）黑箱測試。

- AC-031-01：`printf 'PIPED-CTX\n' | ommd -p go`：第一則 user 訊息文字為 `go\nPIPED-CTX\n`（或其等價：位置參數、換行、stdin 原文依序串接），exit 0。
- AC-031-02：`printf 'PIPED-CTX\n' | ommd -p --input-format text`：user 文字為 `PIPED-CTX\n`。
- AC-031-03：`ommd -p go --input-format yaml`：exit 1，stderr 含 `Allowed choices are text, stream-json`，假 API 0 個請求。
- AC-031-04：`ommd -p --input-format stream-json --output-format json < one.jsonl`：exit 1，stderr 為 `Error: --input-format=stream-json requires output-format=stream-json.`，0 個請求。
- AC-031-05：`ommd -p --input-format stream-json --output-format stream-json --verbose < two.jsonl`（兩則 user：`SJ-MSG-1`、`SJ-MSG-2`）：
  - 假 API 收到 2 個主請求；
  - 第二個請求的 messages 依序含 `SJ-MSG-1`、assistant 回覆、`SJ-MSG-2`；
  - stdout 恰有 2 行 `type: result`，皆 `subtype: success`；
  - exit 0。
- AC-031-06：同 AC-031-05 但 stdin 一行為 content 陣列（`ARR-1`、`ARR-2` 兩個 text block）：請求的 user content 含這兩個 block。
- AC-031-07：stdin 第一行 `{"type":"foo"}`、第二行一則 user：exit 0，1 個請求、1 個 result。
- AC-031-08：stdin 為 `not json`：exit 1，stderr 含 `Error parsing streaming input line`，0 個請求。
- AC-031-09：stdin 為空：exit 0，stdout 空，0 個請求。
- AC-031-10：`ommd -p go --input-format stream-json --output-format stream-json --verbose < one.jsonl`（內容 `SJ-MSG-1`）：請求只含 `SJ-MSG-1`，不含 `go`。
- AC-031-11：`ommd -p go --output-format yaml`：stderr 含 `Allowed choices are text, json, stream-json`，0 個請求；exit code 依 OQ-3 裁決（建議 1）。
- AC-031-12：pty 啟動 `ommd --output-format json`，輸入 `go`：正常進入互動並發出 1 個請求，不報錯。
- AC-031-13：NFR-031-01：host 程式寫入第一則 user 訊息後**不關閉 stdin**，10 秒內 stdout 出現第一個 `result`。
- AC-031-14（W1）：`ommd -p go`，管線開著沒有資料 → 3～5 秒內發出請求，內容只有 `go`；exit 0；stderr 有上述警告。`--output-format json` 再測一次，stdout 是合法 JSON。
- AC-031-15（W2、W6）：`ommd -p go`，1 秒後寫入 `AA`、6 秒後寫入 `BB` 再關閉 → 請求為 `go\nAA\nBB\n`，沒有警告。
- AC-031-16（W3）：`ommd -p go`，5 秒後才寫入 `LATE` → 請求只有 `go`，不含 `LATE`，有警告。
- AC-031-17（W4）：`ommd -p go`，1 秒後寫入資料但不關閉 → 10 秒內沒有請求；關閉後送出合併內容。
- AC-031-18（W5）：`ommd -p`，管線開著沒有資料，與 5 秒後才寫入，各一次 → 3～5 秒內 exit 1，0 個請求，stderr 依序為警告與錯誤。
- AC-031-19（W7）：stdin 是檔案、`/dev/null`、已關閉，各配 `-p go` → 沒有警告，也沒有 3 秒延遲（與 `/dev/null` 相比不多於 1 秒）。
- AC-031-20（W9）：`--input-format stream-json --output-format stream-json --verbose`，6 秒後才寫入一則 user 訊息 → 照常處理，沒有警告。
- AC-031-21（結束碼依最後一個回合）：stdin 依序送 4 則導致 400 error（is_error=true）後第 5 則成功：exit 0，最後一輪為 `result` `subtype: success`。

## 相依
- REQ-012：`-p` 與 `--output-format` 輸出規格。FR-012-07「result 最終行且唯一」須改為「每輪一個 result」，見 OQ-2。
- REQ-043：stream-json 輸入的 control 協定（`--permission-prompt-tool stdio`）建立在本 REQ 的輸入通道上。
- REQ-049：`--replay-user-messages` 需要本 REQ 的 stream-json 輸入。
- REQ-034：`--max-budget-usd` 在 stream-json 多輪下的行為（預算耗盡後後續訊息直接回錯）。

## 建議里程碑
開放線（v0.9.0 之後，依 lead 排程）。text 合併（FR-031-02）可先行；stream-json（FR-031-03～05）為 REQ-043／REQ-049 的前置。

## 優先序與規模
- FR-031-01／02／06／07：P2／S。
- FR-031-03～05（stream-json 多輪讀取迴圈）：P2／M，需把 `-p` 從「單輪」改為「讀取迴圈＋每輪 result」。

## 依賴關係圖
```mermaid
graph LR
  R012[REQ-012 -p 與 output-format] --> R031[REQ-031 input-format]
  R031 --> R043[REQ-043 control 協定 can_use_tool]
  R031 --> R049[REQ-049 replay-user-messages]
  R031 --> R034[REQ-034 max-budget 多輪]
```

## 開放問題
- **OQ-1（PM）text 合併屬不相容變更**
  - FR-031-02 改變現有 `echo x | ommd -p go` 行為：現在丟棄 stdin，改後會一併送出。
  - 建議照 CC，寫入 changelog 不相容變更說明，不設過渡。理由：現行行為讓管線輸入靜默遺失，屬缺陷。
- **OQ-2（PM）REQ-012 FR-012-07 修訂**
  - stream-json 輸入下每輪各一個 `system`／`result`（實測 I7）。
  - 建議 FR-012-07 改為「每輪 `system/init` → … → `result`」，由 SA 在 REQ-012 另行修訂。
- **OQ-3（PM）`--output-format` 與 CC 不一致的兩點**（REQ-012 範圍，本 REQ 只記錄）
  - (a) 非法值 exit code：CC 1、ommd 2。
  - (b) `-p --output-format stream-json` 未加 `--verbose`：CC 報錯 exit 1，ommd 接受。
  - 建議兩者都對標 CC。(b) 會讓現有不加 `--verbose` 的腳本失敗，建議一版過渡：stderr 印 deprecation、照常輸出；下一個 minor 改為報錯。
- **OQ-4（Lead）SDKUserMessage 選用欄位**
  - `priority`、`shouldQuery`、`pasted_content`、`uuid` 等欄位本 REQ 只要求讀取 `message`，其餘欄位忽略。
  - 建議 Lead 實作時保留結構，不剝除未知欄位，以便後續 REQ 擴充。

### 非 CC 項目（建議 PM 移除）
舊 REQ-031 下列內容非 CC 行為，本版已刪除：
- `--input-format` 的 `json`、`yaml`、`plain` 值（CC 只有 `text`、`stream-json`，實測 I4）。
- `--output-format` 的 `yaml`、`plain`、`markdown` 值（CC 只有 `text`、`json`、`stream-json`，實測 O1）。
- 舊 AC-031-04「輸出包含 `Prompt suggestions set to auto`」：CC 無此訊息；`--prompt-suggestions` 屬 REQ-046。
- 舊 FR-031-03／AC-031-03「`--json-schema` 驗證輸入資料」：CC 的 `--json-schema` 是「structured output validation」，驗證的是輸出，不是輸入；屬 REQ-019-json-schema。
  - 另請 PM 留意：ommd 現行 `json_schema::validate_input`（`default.rs:126`）驗證 prompt 輸入，同樣非 CC 行為，建議在 REQ-019 核對。

- **PM 裁決（2026-12-20，backlog d5db65cdf）**
  - OQ-1：照 CC，不設過渡；changelog 列為不相容變更（`echo x | ommd -p go` 改為一併送出 stdin）。
  - OQ-2：核准，REQ-012 FR-012-07 已修訂為每輪 `system/init` → … → `result`。
  - OQ-3：
    - (a) `--output-format` 非法值改為 exit 1；
    - (b) `-p --output-format stream-json` 未加 `--verbose` 時，過渡一版：印 deprecation、照常輸出，下一個 minor 改為報錯 exit 1。
    - 兩項都歸 REQ-012，已修訂 REQ-012 FR-012-09、FR-012-10、AC-012-10／11。
  - `json_schema::validate_input` 已在 REQ-019 核對（2026-12-20 核對一節）。
  - OQ-4：交 Lead。

- **待 PM 確認（2026-12-24）：等待上限屬行為變更**
  - 沒有位置參數時，現在會等到 EOF；改後 3 秒沒有資料就失敗，因此 `慢命令 | ommd -p` 會從成功變成 exit 1。
  - SA 建議照 CC，並在 changelog 列為不相容變更，附替代寫法：先存檔再以 `< 檔案` 傳入。

## 變更紀錄
- （初版，日期未記）FR-031-01～04、NFR-031-01～02、AC-031-01～04；含 yaml 等非 CC 值。
- 2026-12-20：依 CC 2.1.353 重核改寫（SA；PM DONE-NOEVID 核對 23f8095e6）。
  - 範圍縮為 `--input-format`，`--output-format` 只核對值域；`--json-schema`、`--prompt-suggestions` 移出，歸 REQ-019、REQ-046。
  - 刪除 yaml 等非 CC 值，列於「非 CC 項目」。
  - 新增 text 合併、stream-json 多輪、錯誤訊息等規格（黑箱實測 I1～I13、O1～O6）。
- 2026-12-20：PM 採用（d5db65cdf），OQ-1～3 裁決寫入；REQ-012 與 REQ-019 同步修訂／核對。
- 2026-12-24：FR-031-02 補 stdin 3 秒等待上限，新增 AC-031-14～20 與實測 W1～W9（SA-031）；行為變更待 PM 確認。
- 2026-12-30：依 lead Claude Code 2.1.358 實測（three.txt、busy.txt、failthenok.txt）修訂 FR-031-05：多則 user 訊息可能批次合併為同一輪，`result` 數可能少於 stdin 訊息數；結束碼依最後一個回合（最後一輪成功則 exit 0，即使前面有失敗）；新增 AC-031-21。
