# REQ-043：`--permission-prompts <target>`（誰回答權限提示）

**狀態：** 已採用（PM 2026-12-20，47c7fbe00；backlog SA-043 Redo；OQ-1 選 B、OQ-2 另立 SA-307（REQ-289）、OQ-3 不在範圍）

## 功能描述
`--permission-prompts` 決定 `-p`（`--print`）執行時，權限提示由誰回答：
- `host`：SDK host 或 `--permission-prompt-tool` 回答。
- `none`：沒有人回答，需要提示的呼叫一律自動拒絕。

哪些呼叫需要提示仍由 `--permission-mode` 與 allow／ask／deny 規則決定；本選項只管「提示出現後由誰回答」。

## 現況（ommd）
- `crates/oh-my-moda-cli/src/args.rs:236`、`crates/oh-my-moda-config/src/settings.rs:459` `PermissionPrompts`：值為 `user`（預設）、`auto`（全部自動核准）、`deny`（全部自動拒絕），不分大小寫。
- 不帶 `--permission-prompts` 時，`--print` 隱含 `deny`。
- `ommd --help` 的 PERMISSIONS 段（`args/help.rs:17`）自寫的對照：
  - `user ~ CC default`
  - `auto ~ CC bypassPermissions`
  - `deny ~ CC dontAsk`
- ommd 沒有 `--permission-prompt-tool`，也沒有 SDK stream-json 的 `can_use_tool` control 協定（rg `crates` 無結果）。
- 附帶：ommd 的 `--permission-mode` 只接受 `manual`／`plan`／`accept`／`auto`（`args.rs:332`）；CC 是 `acceptEdits`／`auto`／`bypassPermissions`／`manual`／`dontAsk`／`plan`。這屬 REQ-153 範圍，本 REQ 只記錄。

## Claude Code 行為（來源）

### `claude --help`（2.1.353，逐字）
```
  --permission-prompts <target>         Who answers permission prompts with
                                        --print: "host" (the SDK host or
                                        --permission-prompt-tool) or "none"
                                        (nobody: anything that would prompt is
                                        denied automatically; the permission
                                        mode still decides everything else)
                                        (choices: "host", "none", default:
                                        "host")
```

### CC 2.1.353 黑箱實測（2026-12-20，SA）

**環境**
- 本機假 Anthropic Messages API：主模型依序呼叫兩個工具：
  - `Bash`：`touch <cwd>/probe.txt`，在工作目錄內，default 模式下需核准。
  - `Write`：`<cwd>/w.txt`。
- 隔離的 `CLAUDE_CONFIG_DIR`、假金鑰。
- `--permission-prompt-tool` 用一個自製 stdio MCP server `perm`（工具 `approve`），依環境變數回 `{"behavior":"allow","updatedInput":…}` 或 `{"behavior":"deny","message":"PERM-TOOL-DENY"}`。
- SDK host 用自製 driver：
  - 以 `--input-format stream-json --output-format stream-json` 啟動 CC；
  - 收到 `control_request`（`subtype: can_use_tool`）時回 `control_response` allow 或 deny。
- 指令基底：`claude -p go --output-format stream-json --verbose <旗標> < /dev/null`。
- 證據：`/tmp/cc043/out/<情境>/`，暫存、未進 repo。

**結果**

| # | 旗標 | Bash／Write 結果 | 回給模型的 tool_result（節錄） |
|---|---|---|---|
| P1 | （無，預設 host），無 handler | 都未執行 | Bash：`touch in '<cwd>/probe.txt' needs approval. The path is inside the working directories for this session …`；Write：`Claude requested permissions to write to <path>, but you haven't granted it yet.`（`is_error: true`） |
| P2 | `--permission-prompts host`，無 handler | 同 P1 | 同 P1 |
| P3 | `--permission-prompts none` | 都未執行 | `Permission for this tool use was denied. It requires approval, and this session has no approval surface — nobody can answer a permission prompt here — so it was denied automatically. The action was NOT performed; do not claim it succeeded, and do not retry it…` |
| P4 | `none` ＋ `--permission-mode acceptEdits` | 都執行 | 正常（模式本身就允許，不需提示） |
| P5 | `none` ＋ `--permission-mode bypassPermissions` | 都執行 | 正常 |
| P6 | `--permission-mode acceptEdits`（host） | 都執行 | 正常 |
| P7 | `--permission-mode dontAsk` | 都未執行 | `Permission to use Bash has been denied because Claude Code is running in don't ask mode. …` |
| P8 | host ＋ `--permission-prompt-tool mcp__perm__approve`（allow） | 都執行 | 正常；`perm` 收到 2 次 tools/call |
| P9 | 同 P8（deny） | 都未執行 | `PERM-TOOL-DENY` |
| P10 | `none` ＋ `--permission-prompt-tool mcp__perm__approve`（allow） | 都未執行 | 同 P3；`perm` 收到 0 次 tools/call（`none` 優先，不詢問 prompt tool） |
| P11 | SDK host：`--input-format stream-json`，不帶 `--permission-prompt-tool` | 都未執行 | 同 P1；stdout 沒有任何 `control_request` |
| P12 | SDK host：`--input-format stream-json --permission-prompt-tool stdio`，driver 回 allow | 都執行 | stdout 有 `control_request` `can_use_tool`（Bash、Write 各一） |
| P13 | 同 P12，driver 回 deny | 都未執行 | `SDK-HOST-DENY` |
| P14 | SDK host 不帶 stdio，加 `--permission-prompts none` | 未執行 | `control_request` 0 次 |
| P15 | `--permission-prompts auto`／`user`／`deny` | 不啟動 | stderr：`error: option '--permission-prompts <target>' argument 'auto' is invalid. Allowed choices are host, none.`；exit 1 |
| P16 | 互動模式（不帶 `-p`）＋ `--permission-prompts none` | — | 不報錯，照常進入啟動畫面（互動中的提示行為未測） |

**語意整理**
- `host`（預設）：把需要提示的呼叫交給「host」回答。host 指的是：
  - `--permission-prompt-tool <mcp tool>`；
  - SDK 以 `--permission-prompt-tool stdio` 走 control 協定。
- `host` 但沒有任何 handler（P1、P2、P11）：直接拒絕；tool_result 是各工具自己的「needs approval／haven't granted」訊息。
- `none`：需要提示的呼叫一律拒絕，tool_result 是固定的「no approval surface」訊息；prompt tool 與 SDK host 都不會被詢問（P10、P14）。
- 兩者都不改變模式：
  - 模式本身就放行的呼叫照常執行（P4、P5）；
  - 模式本身就拒絕的照常拒絕（P7 dontAsk）。
- 只有 `host`／`none` 兩個值，其他值是 CLI 錯誤（P15）。

## ommd 現值與 CC 對照

| ommd | ommd 語意 | CC 最接近的設定 | 差異 |
|---|---|---|---|
| `user`（預設） | 互動模式由使用者在終端回答 | 互動模式本身（CC 不用 `--permission-prompts` 表達這件事；P16 的旗標不影響啟動） | CC 的 `--permission-prompts` 只對 `--print` 有語意；ommd 的 `user` 在 CC 沒有對應值 |
| `deny`（`-p` 隱含） | 需要提示的呼叫自動拒絕，模式仍照常 | `--permission-prompts none`（P3）；CC `-p` 預設 `host`、無 handler 時結果也相同（P1） | 效果一致；差在值名與拒絕訊息。`dontAsk` 是**模式**（P7），不是 prompts 值。ommd help 寫 `deny ~ CC dontAsk` 不精確 |
| `auto` | 需要提示的呼叫自動核准（除 deny 規則） | 沒有對應的 prompts 值。等效做法如下：①`--permission-mode bypassPermissions`（P5，改的是模式）；②`host` ＋ 一律 allow 的 `--permission-prompt-tool`（P8，deny 規則仍優先） | CC 刻意不提供「自動核准」的 prompts 值；`auto` 在 CC 是分類器模式（`--permission-mode auto`），名稱與 ommd 的 `auto` 撞名但語意不同 |
| —（缺） | — | `host` ＋ `--permission-prompt-tool`／SDK `stdio` control 協定（P8、P12） | ommd 沒有 |

## 使用者故事
- 作為 CI 腳本作者，我想用 `--permission-prompts none` 明確宣告「沒人回答」，讓需要核准的呼叫立即被拒並收到清楚的原因，而不是卡住。
- 作為整合者，我想用 `--permission-prompt-tool` 讓自己的 MCP 工具回答權限提示，以便在無人值守時套用自訂政策。

## 功能需求（FR）
- **FR-043-01**：`--permission-prompts` 接受 `host`、`none`；預設 `host`。
  - 其他值是 CLI 錯誤，訊息列出允許值，exit 1。
  - 舊值 `user`／`auto`／`deny` 的處置依 OQ-1。
- **FR-043-02**：`none`：
  - 需要提示的呼叫一律拒絕，tool_result `is_error: true`，內容對標 P3。
  - 不詢問 `--permission-prompt-tool`。
  - 模式與規則放行的呼叫照常執行。
- **FR-043-03**：`host`：
  - 需要提示的呼叫交給 `--permission-prompt-tool`（MCP 工具，回 `behavior: allow`（可帶 `updatedInput`）或 `deny`（帶 `message`））。
  - 沒有 handler 時直接拒絕，tool_result 對標 P1。
- **FR-043-04**：`--permission-prompt-tool <mcp tool>`（新增）：
  - 參數名與回傳格式對標 CC。
  - deny 時 `message` 原樣作為 tool_result。
  - 依賴 REQ-287（MCP 工具接線）。
- **FR-043-05**：本選項不改變權限模式；與 `--permission-mode`、allow／ask／deny 規則的關係依 REQ-153（deny 規則恆優先）。
- **FR-043-06**：`ommd --help` 的 PERMISSIONS 對照段改寫為本 REQ「ommd 現值與 CC 對照」表的結論，不再寫 `deny ~ CC dontAsk`、`auto ~ CC bypassPermissions` 這類誤導對照。
- **FR-043-07**：SDK `stdio` control 協定（`can_use_tool`）不在本 REQ 範圍，見 OQ-3。

## 非功能需求（NFR）
- NFR-043-01：`-p` 預設（host 無 handler 或 none）不得卡住等待輸入。
- NFR-043-02：拒絕訊息須讓模型知道「未執行、不要重試」（對標 P3 文字）。

## 驗收條件（AC，mock Messages API 黑箱）
- AC-043-01：`ommd -p --permission-prompts bogus` 時：
  - exit 1；
  - stderr 含 `host` 與 `none`。
- AC-043-02：`-p --permission-prompts none`，模型呼叫需核准的 Bash（cwd 內 `touch`），須全部成立：
  - 檔案未建立；
  - tool_result `is_error: true` 且含 `denied automatically`；
  - exit 0。
- AC-043-03：`-p --permission-prompts none --permission-mode bypassPermissions`（或 ommd 對應模式）時，同一呼叫執行。
- AC-043-04：`-p`（預設 host）、無 handler，同 AC-043-02 呼叫被拒，tool_result 含 `needs approval` 或同義的未核准訊息。
- AC-043-05：`-p --permission-prompt-tool mcp__perm__approve`：
  - stub 回 allow：呼叫執行，stub 收到 tools/call；
  - stub 回 deny + message `X`：tool_result 為 `X`。
- AC-043-06：`--permission-prompts none --permission-prompt-tool …` 時，呼叫被拒，stub 收到 0 次 tools/call。
- AC-043-07：`ommd --help` 的 PERMISSIONS 段不再出現 `deny ~ CC dontAsk`。
- AC-043-08：舊值 `user`／`auto`／`deny` 的行為依 OQ-1 裁決補寫。
  - PM 裁決後（OQ-1 選 B）：`--permission-prompts deny` 行為同 `none`、`user` 行為同 `host`，`auto` 維持現行自動核准；三者都 exit 0 照常執行，並在 stderr 各印一行 deprecation（含替代寫法：`deny`→`none`、`user`→`host` 或不帶旗標、`auto`→`--permission-mode bypassPermissions`）；`host`／`none` 不印 deprecation。

## 相依
- REQ-153：權限模型、模式矩陣、deny 優先。
- REQ-287：MCP 工具接線，供 `--permission-prompt-tool` 使用。
- D-065：`-p` 下 EnterPlanMode／ExitPlanMode，與本項同源（`-p` 無人回答提示）。

## 建議里程碑
M2（P2）。`--permission-prompt-tool` 可拆第二階段（依賴 REQ-287）。

## 優先序與規模
P2／M：選項值改名與相容處理屬 S，`--permission-prompt-tool` 屬 M。

## 依賴關係圖
```mermaid
graph LR
  R153[REQ-153 權限模型] --> R043[REQ-043 permission-prompts]
  R287[REQ-287 MCP tools 接線] --> PPT[permission-prompt-tool]
  PPT --> R043
  R043 -.-> D065[D-065 -p plan 工具]
```

## 開放問題
- **OQ-1（PM）相容策略：ommd 現值 `user`／`auto`／`deny`**
  - 選項 A（對標 CC）：
    - 只接受 `host`／`none`；
    - `deny` → `none`、`user` → 互動預設（不需旗標）；
    - `auto` 移除，改用 `--permission-mode bypassPermissions`；
    - 舊值直接 CLI 錯誤。
  - 選項 B（過渡）：
    - 接受 `host`／`none`；
    - 舊值保留一個版本作為別名並在 stderr 印 deprecation（`deny`→`none`；`user`→`host`；`auto`→等同 bypassPermissions 並警告）；
    - 下一版移除。
  - 選項 C（moda 例外）：
    - 保留 `auto` 作為 ommd 專有值，`host`／`none` 照 CC 新增；
    - 須記理由；`auto` 與 CC `--permission-mode auto` 撞名、語意不同，易誤解。
  - SA 建議 B：既有腳本與 qa 驗收腳本（例：D-059 用 `--permission-prompts auto`）不會一次全壞，最終仍對標 CC。
- **OQ-2（PM）`auto` 的去向**
  - 若採 A／B，`--permission-prompts auto` 的使用者要改用 `--permission-mode bypassPermissions`。
  - ommd `--permission-mode` 目前不接受 `bypassPermissions`／`dontAsk`／`acceptEdits`（`args.rs:332`），須先在 REQ-153 補齊，否則沒有替代路徑。
  - 是否一併排程？
- **OQ-3（PM）SDK stdio control 協定**
  - `--permission-prompt-tool stdio` 搭配 stream-json `can_use_tool`（P12／P13）是 Agent SDK 的核准管道。
  - ommd 是否要支援（另開 REQ）？

### PM 裁決（2026-12-20）
- **OQ-1：選 B（過渡）。** 接受 `host`／`none`（預設 `host`）；舊值 `user`／`auto`／`deny` 保留為別名並在 stderr 印 deprecation（行為見 AC-043-08），移除時點＝下一個 minor 版，且須在 OQ-2 的替代路徑（SA-307）已部署之後。理由：產品原則對標 CC，但 qa 驗收腳本、swe-ommd 與既有使用者大量使用 `--permission-prompts auto`，A 會讓它們一次全壞；C 的 `auto` 與 CC `--permission-mode auto`（分類器）撞名、語意相反，不符合 moda 例外條件（非平台需要）。`ommd --help` 的 PERMISSIONS 段依 FR-043-06 改寫，並標明舊值已棄用。
- **OQ-2：一併排程。** 另立 SA-307：`--permission-mode` 接受 CC 值（`default`、`acceptEdits`、`plan`、`auto`、`dontAsk`、`bypassPermissions`），規格依 REQ-153；`auto` 別名移除須等 SA-307 部署。SA-043 本身（host／none＋別名）不依賴 SA-307，可先做。
- **OQ-3：不在本版範圍，不另開 REQ。** SDK stdio control（`--permission-prompt-tool stdio`＋`can_use_tool`）屬 Agent SDK 整合，ommd 目前無 SDK 使用情境；日後有 SDK 需求時由 sa 另提 REQ。FR-043-04 的 `--permission-prompt-tool <mcp tool>` 保留在本 REQ 範圍。

## 變更紀錄
- 2026-12-06：初版（依 `claude --help`，值未定）。
- 2026-12-20：全面改寫（SA）：依 CC 2.1.353 黑箱實測 P1～P16 寫明 host／none 語意，對照 ommd user／auto／deny，新增 `--permission-prompt-tool` FR，列 OQ-1～3 給 PM。
- 2026-12-20：PM 採用（47c7fbe00），OQ 裁決寫入「PM 裁決」段與 AC-043-08；`auto` 別名移除的前置 SA-307 規格見 REQ-289-permission-mode-values.md。
