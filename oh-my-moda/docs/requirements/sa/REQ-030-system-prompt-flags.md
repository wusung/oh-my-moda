# REQ-030：系統提示自訂旗標（`--system-prompt`／`--system-prompt-file`／`--append-system-prompt`／`--append-system-prompt-file`）

**狀態：** PM 已採用（2026-12-20，backlog d5db65cdf；backlog SA-030）

> 檔名已由 `REQ-030-hooks.md` 改為 `REQ-030-system-prompt-flags.md`（PM 裁決 OQ-4，2026-12-20；舊標題「Hooks 和系統提示詞自訂」）。本 REQ 不含任何 hooks 內容：hooks 由 REQ-004 涵蓋；README 舊列另列的 `--include-hook-events`、`--include-partial-messages` 屬 REQ-012，`--replay-user-messages` 屬 REQ-049，`--system-prompt-snapshot` 屬 REQ-155，`--exclude-dynamic-system-prompt-sections` 屬 REQ-144。檔名是否改為 `REQ-030-system-prompt-flags.md` 見 OQ-4。

## 功能描述
讓使用者在啟動時以 CLI 旗標取代或附加 system prompt，行為對標 Claude Code：

- `--system-prompt <prompt>`：以文字取代整個預設 system prompt。
- `--system-prompt-file <path>`：以檔案內容取代整個預設 system prompt。
- `--append-system-prompt <prompt>`：在預設（或取代後的）system prompt 末尾附加文字。
- `--append-system-prompt-file <path>`：在末尾附加檔案內容。

四個旗標在互動模式與 `-p` 模式都生效，可互相組合。

## 現況（ommd，main bf2c1371e）
- 只有 `--append-system-prompt`：`crates/oh-my-moda-cli/src/args.rs:148-150`（`append_system_prompt: Option<String>`）。
  - 互動模式套用：`crates/oh-my-moda-cli/src/interactive.rs:142`。
  - `-p` 已套用：`crates/oh-my-moda-cli/src/commands/default.rs:156`（REQ-202 FR-202-06）。backlog SA-030 備註「`-p` 不套用」已過時。
  - 另在 subagent／session／agent_prompt／forward_subagent 命令套用（`commands/subagent/mod.rs:17`、`commands/session/mod.rs:55`、`commands/agent_prompt.rs:52`、`commands/forward_subagent.rs:46`）。
- 組裝：`crates/oh-my-moda-agent/src/agent.rs:496-547` `system_prompt_parts`，附加文字是最後一段，各段以 `\n\n` 連接（`agent.rs:541`）。
- **缺口**
  - 無 `--system-prompt`、`--system-prompt-file`、`--append-system-prompt-file`（rc.11 實測 `unexpected argument`，見 backlog SA-030）。
  - 重複給 `--append-system-prompt` 時，clap `Option<String>` 預設行為為報錯，CC 是後者覆蓋前者（見實測 S9）。
  - CLAUDE.md 內容放在 system prompt 內（`agent.rs:523-525`）。若直接整段取代，CLAUDE.md 會一併消失；CC 的 CLAUDE.md 不在 system prompt 內，取代後仍送給模型（實測 S11）。

## Claude Code 行為（來源）

### 官方文件（https://code.claude.com/docs/en/cli-reference ，2026-12-20 讀取，逐字引用）
- 旗標表：
  - `--system-prompt`：「Replace the entire system prompt with custom text」
  - `--system-prompt-file`：「Load system prompt from a file, replacing the default prompt」
  - `--append-system-prompt`：「Append custom text to the end of the default system prompt」
  - `--append-system-prompt-file`：「Load additional system prompt text from a file and append to the default prompt」
- 「System prompt flags」段：
  - 「Claude Code provides five flags for customizing the system prompt. Four set its text, and with `--system-prompt-snapshot` you control whether a conversation keeps the text it started with. All five work in both interactive and non-interactive modes.」
  - 「You can combine these flags. To replace the default prompt and still append your own text, pass `--append-system-prompt` or `--append-system-prompt-file` together with `--system-prompt` or `--system-prompt-file`. With Claude Code v2.1.283 or later, you can also pass a flag together with its own file form, such as `--append-system-prompt` with `--append-system-prompt-file`, and Claude Code uses both.」
  - 「Claude receives the default system prompt followed by the contents of `style.md`, a blank line, and then `Always reply in French`. The file's contents come first even if you pass `--append-system-prompt` before `--append-system-prompt-file`.」
  - 「Replacing drops all of the default prompt, including tool guidance and safety instructions, so you take responsibility for whatever your task still needs.」
  - `__SYSTEM_PROMPT_DYNAMIC_BOUNDARY__`：「add a line containing only `__SYSTEM_PROMPT_DYNAMIC_BOUNDARY__` between the instructions and the context. The text above that line gets its own cache breakpoint. Requires Claude Code v2.1.275 or later.」（prompt cache 斷點，見 OQ-3）
- `claude --help`（2.1.353）：
  - 列出 `--system-prompt <prompt>  System prompt to use for the session`、`--append-system-prompt <prompt>  Add text to the end of the default system prompt`。
  - `-file` 兩個形式不在 `--help` 旗標清單中，只在 `--bare` 說明出現：「Explicitly provide context via: --system-prompt[-file], --append-system-prompt[-file], …」。實測可用（S5、S6）。

### CC 2.1.353 黑箱實測（2026-12-20，SA）

**環境**
- 本機假 Anthropic Messages API（`127.0.0.1:18430`），隔離 `CLAUDE_CONFIG_DIR`，假金鑰 `sk-ant-dummy-000`，`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`。
- `-p` 指令基底：`claude -p go --output-format stream-json --verbose <旗標>`；互動模式以 pty 驅動輸入 `go`。
- 判讀：假 API 記錄主請求 body 的 `system` 陣列。CC 固定送 3 個 system block：
  1. billing header（`x-anthropic-billing-header: …`）；
  2. 一行身分句；
  3. 正文（預設約 7,000 字，含 `# Environment`、`# Context management` 等段）。
- 證據：`/tmp/cc-sa030/out/<案例>/api.jsonl`（暫存，未進 repo）。

| # | 旗標 | 第 3 個 system block（正文）實際內容 | 結果 |
|---|---|---|---|
| S1 | （無） | 預設正文，7,019 字 | 基準 |
| S2 | `--system-prompt "REPLACE-MARK-XYZ"` | `REPLACE-MARK-XYZ`（16 字） | 預設正文整段被取代 |
| S3 | `--append-system-prompt "APPEND-MARK-XYZ"` | 預設正文 ＋ `\n\nAPPEND-MARK-XYZ` | 附加在末尾，以一個空行分隔 |
| S4 | `--system-prompt R --append-system-prompt A` | `R\n\nA` | 先取代再附加 |
| S5 | `--system-prompt-file sp.txt`（內容 `FILE-SYS-PROMPT-MARK\n`） | `FILE-SYS-PROMPT-MARK\n`（保留檔尾換行） | 與 S2 相同語意 |
| S6 | `--append-system-prompt-file ap.txt` | 預設正文 ＋ `\n\nFILE-APPEND-MARK\n` | 與 S3 相同語意 |
| S7 | `--system-prompt X --system-prompt-file sp.txt`（兩種順序都測） | `FILE-SYS-PROMPT-MARK\n\nX` | 兩者都用，**檔案在前、文字在後，與參數順序無關** |
| S8 | `--append-system-prompt X --append-system-prompt-file ap.txt` | 預設正文 ＋ `\n\nFILE-APPEND-MARK\n\nX` | 同 S7：檔案在前（與文件一致） |
| S9 | `--append-system-prompt A1 --append-system-prompt A2` | 預設正文 ＋ `\n\nA2` | 同一旗標重複給，**後者覆蓋**，不報錯 |
| S10 | `--system-prompt ""` | 正文 block 不送出（只剩 billing header 與身分句） | 空字串＝取代成空 |
| S11 | 專案有 `CLAUDE.md`，分別測無旗標／`--system-prompt R`／`--append-system-prompt A` | CLAUDE.md 內容三種情況都在第一則 user message（`<system-reminder>`），不在 system | 取代 system prompt **不會**丟掉 CLAUDE.md；平台、cwd、日期等環境資訊也在 user message，取代後仍在 |
| S12 | `--system-prompt-file /tmp/cc-sa030/nope.txt` | — | exit 1，stderr `Error: System prompt file not found: /tmp/cc-sa030/nope.txt`，未發出 API 請求 |
| S13 | `--append-system-prompt-file /tmp/cc-sa030/nope.txt` | — | exit 1，stderr `Error: Append system prompt file not found: /tmp/cc-sa030/nope.txt`，未發出 API 請求 |
| S14 | 互動模式：`claude --system-prompt TTY-REPLACE --append-system-prompt TTY-APPEND`，輸入 `go` | `TTY-REPLACE\n\nTTY-APPEND` | 互動模式同樣生效 |
| S15 | （CC 2.1.357，2026-12-24）預設、`--system-prompt R`、空字串、`--append-system-prompt A`；專案有 CLAUDE.md、skill、子代理定義與帶 instructions 的 MCP | 各內容的位置在五種組合都相同：CLAUDE.md 在第一則 user 訊息；技能清單、子代理清單、MCP instructions、日期在其後一則 `role: system` 的訊息，不在 system 段 | 取代後**仍送出**技能清單、子代理清單與 MCP instructions；只有 git 狀態在取代時不送 |
| S16 | 同 S15，CLAUDE.md 內含 `</system-reminder>` | 原樣送出，沒有改寫 | CC 不處理同名標籤 |

**附帶觀察（不列入 ommd 需求）**
- CC 第 2 個 block 的身分句會變：
  - 無附加旗標時：`You are a Claude agent, built on Anthropic's Claude Agent SDK.`；
  - 有 `--append-system-prompt[-file]` 時：`You are Claude Code, Anthropic's official CLI for Claude, running within the Claude Agent SDK.`；
  - 互動模式：`You are Claude Code, Anthropic's official CLI for Claude.`。
- `--system-prompt` 只取代正文，不取代身分句與 billing header。這兩個 block 屬 CC／Anthropic 平台內部用途，ommd 是否保留自己的身分前綴見 OQ-1。

## 使用者故事
- 作為在 CI 中把 ommd 當非程式用途 agent 的整合者，我用 `ommd -p --system-prompt-file ./persona.txt "…"` 完全換掉預設提示，讓模型不帶 coding 指引。
- 作為一般開發者，我用 `ommd --append-system-prompt "Always reply in zh-TW"`，保留預設行為只加一條規則。
- 作為從 Claude Code 遷移的使用者，我原本的腳本旗標原封不動可在 ommd 執行，結果相同。

## 功能需求（FR）
- **FR-030-01 `--system-prompt <prompt>`**
  - 以 `<prompt>` 取代 ommd 預設 system prompt 正文：核心提示、工具使用政策、git/PR 流程、agent type 區塊、scratchpad 說明、程式碼慣例都不再送出，也不保留 ommd 的身分句（OQ-1）。輸出風格段不送入 system，改放使用者訊息的提醒內（見 FR-030-07）。`--system-prompt[-file]` 優先於 `--agent` 的提示：取代後 system 只有取代文字，不再含代理的提示（2.1.358 實渋）。
  - 送出內容為 `<prompt>` 原文，不 trim。
  - 空字串或全空白內容（含空檔案）：取代成空，沒有附加文字時不送 system 段（對標 S10、2.1.358 實渋）。檔案不存在仍依 FR-030-02 報錯。
- **FR-030-02 `--system-prompt-file <path>`**
  - 讀取檔案內容（UTF-8，原樣保留含檔尾換行），語意同 FR-030-01。
  - 檔案不存在或無法讀取：exit 1，stderr `Error: System prompt file not found: <path>`，不發出任何 API 請求（對標 S12）。
- **FR-030-03 `--append-system-prompt <prompt>`**
  - 在正文（預設或取代後）末尾加 `\n\n<prompt>`。
  - 同一旗標重複給時取最後一個，不報錯（對標 S9）。
- **FR-030-04 `--append-system-prompt-file <path>`**
  - 讀檔附加，語意同 FR-030-03。
  - 檔案不存在：exit 1，stderr `Error: Append system prompt file not found: <path>`，不發請求（對標 S13）。
- **FR-030-05 組合順序**
  - 最終正文 ＝ 取代段（或預設正文）＋ 附加段。各段以 `\n\n` 連接。
  - 取代段：`--system-prompt-file` 內容在前、`--system-prompt` 文字在後（兩者都給時，對標 S7）。
  - 附加段：`--append-system-prompt-file` 內容在前、`--append-system-prompt` 文字在後（對標 S8）。
  - 順序與命令列參數順序無關。
- **FR-030-06 適用模式**
  - 互動模式、`-p` 模式、`--resume`／`--continue` 新會話都套用。
  - resume 時沿用首次請求記錄的 prompt 的規則屬 REQ-155，不在本 REQ。
- **FR-030-07 取代時仍須送出的內容**（2026-12-24 改寫，2.1.358 實渋）
  - **只在使用 `--system-prompt[-file]` 時**，下列內容改放第一則使用者訊息；預設與只用 `--append-system-prompt[-file]` 時維持在 system（OQ-2）：
    - CLAUDE.md，含 AGENTS.md 等記憶檔；
    - 環境資訊（工作目錄、平台、日期）；
    - 技能清單、可用的子代理類型、MCP 伺服器的 instructions；
    - 輸出風格（選中的輸出風格內容）。CC 取代後仍將輸出風格放在使用者訊息的提醒內（S15、2.1.358 實渋）。規則依各自的 REQ，沒有內容或工具未提供時不送。
  - **`--bare` 例外：** `--bare --system-prompt[-file]` 時，system 只有取代文字，沒有 `CWD:`、`Date:`；使用者訊息也不送 CLAUDE.md、技能清單與環境資訊（2.1.358 實渋）。
  - git 狀態不送（照 CC，S15）。
  - **格式：** 以 `<system-reminder>` 包住，放在使用者輸入之前。內容中的 `<system-reminder>` 與 `</system-reminder>` 須改寫成不會被當成標籤的文字。這一點是 ommd 自訂，CC 原樣送出（S16）。
  - **只在組請求時加入：** 不寫進會話紀錄；resume 後不會重複；畫面、`/copy`、匯出都看不到。
  - **每次請求都要有：** 同一會話的後續請求與 compact 之後的請求都包含一份，而且只有一份。
  - **重新載入：** 會話中 CLAUDE.md 重新載入時，下一次請求使用新內容。
- **FR-030-08 子 agent**
  - 本 REQ 的四個旗標只作用於主會話 system prompt。
  - 子 agent 的附加提示屬 `--append-subagent-system-prompt`（另案，見 OQ-5）。
  - ommd 現行把 `--append-system-prompt` 套進 subagent 命令（`commands/subagent/mod.rs:17`）：`ommd subagent` 是 ommd 自有子命令，維持現狀，不在本 REQ 改。
- **FR-030-09 `--help`**：`ommd --help` 列出 `--system-prompt` 與 `--append-system-prompt`。兩個 `-file` 形式與 CC 一樣不列於清單，但須可用；`--bare` 說明文字提及 `--system-prompt[-file]`、`--append-system-prompt[-file]`。

## `--append-subagent-system-prompt[-file]`（SA-423，OQ-5 另案併入；sa 2026-12-31）

依據：https://code.claude.com/docs/en/cli-reference#cli-flags 、sub-agents。實測 CC 2.1.358（`-p`）：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-425/out/cc-2.1.358.txt`。ommd 現況：沒有這兩個旗標（`crates/` 搜尋 `append_subagent` 無結果）。

- FR-030-10：文字接在每個子代理 system prompt 的**最後**（自訂代理、`Explore`、巢狀子代理皆同）；主會話 system prompt 不加。fork 沿用會話自己的提示，不另加〔文，未實測；巢狀亦依文件〕。
- FR-030-11：`-file` 讀檔內容使用。兩個旗標同時給 → 結束碼 1：`Error: Cannot use both --append-subagent-system-prompt and --append-subagent-system-prompt-file. Please use only one.`；檔案不存在 → 結束碼 1：`Error: Append subagent system prompt file not found: <路徑>`；兩者都不送出請求。
- FR-030-12：空字串視同未給；同一旗標重複取最後一個。
- FR-030-13：文件寫只適用 `-p`。互動模式給此旗標的 CC 行為未實測；預設：忽略並在 stderr 輸出一行（OQ-6）。

- AC-030-23（FR-030-10）：`-p` 加旗標啟動 `general-purpose`、`Explore`、自訂代理 → 各子代理請求的 system 以該文字結尾；主會話請求不含。對照：不加旗標 → 子代理不含。
- AC-030-24（FR-030-11）：兩旗標併用、檔案不存在 → 結束碼 1、訊息如上、假端點沒有收到請求。只給 `-file` 且檔案存在 → 同 AC-030-23。
- AC-030-25（FR-030-12）：`--append-subagent-system-prompt ""` → 子代理 system 與不加旗標相同。

- OQ-6（PM）：互動模式給此旗標。預設：忽略並警告。**PM 2026-12-31：照預設。**

## 非功能需求（NFR）
- NFR-030-01：檔案讀取在第一個 API 請求前完成；讀檔失敗不得產生任何網路請求或 session 檔。
- NFR-030-02：system prompt 內容不寫入 stderr／log（`--debug` 除外），避免使用者放入的私有指示外洩。
- NFR-030-03：檔案大小不設上限（對標 CC，未見上限）；超大檔由模型端回錯，ommd 照 REQ-012 錯誤路徑輸出。

## 驗收條件（AC）
以假 API（記錄主請求 body）黑箱測試。「正文」指 ommd 送出的 system prompt 文字：Anthropic 格式為 `system`，OpenAI 相容格式為 role=`system` 的訊息。下文的 ommd 預設段落標記指 `tool_usage_policy` 段的任一固定句。

- AC-030-01：`ommd -p go --system-prompt "REPLACE-MARK-XYZ"`
  - 正文含 `REPLACE-MARK-XYZ`；
  - 不含預設段落標記；
  - exit 0。
- AC-030-02：`ommd -p go --append-system-prompt "APPEND-MARK-XYZ"`
  - 正文含預設段落標記；
  - 正文以 `\n\nAPPEND-MARK-XYZ` 結尾。
- AC-030-03：`ommd -p go --system-prompt R --append-system-prompt A`：正文結尾為 `R\n\nA`，且不含預設段落標記。
- AC-030-04：`printf 'FILE-SYS-MARK\n' > sp.txt; ommd -p go --system-prompt-file sp.txt`：正文含 `FILE-SYS-MARK\n`，不含預設段落標記。
- AC-030-05：`ommd -p go --append-system-prompt-file ap.txt`（內容 `FILE-APPEND-MARK\n`）：正文以 `\n\nFILE-APPEND-MARK\n` 結尾。
- AC-030-06：`ommd -p go --system-prompt X --system-prompt-file sp.txt` 與參數對調的版本，兩者正文都以 `FILE-SYS-MARK\n\nX` 結尾。
- AC-030-07：`ommd -p go --append-system-prompt X --append-system-prompt-file ap.txt`，以及參數對調的版本：正文都以 `FILE-APPEND-MARK\n\nX` 結尾。
- AC-030-08：`ommd -p go --append-system-prompt A1 --append-system-prompt A2`：exit 0，正文以 `\n\nA2` 結尾，不含 `A1`。
- AC-030-09：`ommd -p go --system-prompt-file /nonexistent`：
  - exit 1；
  - stderr 為 `Error: System prompt file not found: /nonexistent`；
  - 假 API 收到 0 個請求。
  - `--append-system-prompt-file /nonexistent` 同理，訊息為 `Error: Append system prompt file not found: /nonexistent`。
- AC-030-10：專案根目錄 `CLAUDE.md` 內容為 `CLAUDEMD-MARK-777`，執行 `ommd -p go --system-prompt R`：主請求（system 或 messages 任一處）含 `CLAUDEMD-MARK-777`。
- AC-030-11：互動模式以 pty 啟動 `ommd --system-prompt TTY-R --append-system-prompt TTY-A`，輸入 `go`：主請求正文結尾為 `TTY-R\n\nTTY-A`。
- AC-030-12：`ommd --help` 含 `--system-prompt` 與 `--append-system-prompt` 兩列。
- AC-030-13：`-p go --system-prompt R`，專案有 CLAUDE.md（`MD-MARK`）、一個 skill 與帶 instructions 的 MCP 伺服器：
  - system 只有 `R`，不含 ommd 身分句與程式碼慣例；
  - 第一則使用者訊息在 `go` 之前有 `<system-reminder>`，含 `MD-MARK`、工作目錄、skill 的說明、MCP instructions；
  - 請求不含 git 狀態。
  - `--system-prompt ""` 結果相同，且沒有 system 段。
- AC-030-14：不加旗標，以及只加 `--append-system-prompt A` → `MD-MARK` 在 system，不在使用者訊息。
- AC-030-15：`--system-prompt R` 執行兩輪，再 `--resume` 一輪，最後 `/compact` 後再一輪 → 每個請求都恰好有一份 `MD-MARK`；會話紀錄檔與 `/copy` 的內容都沒有。
- AC-030-16：同上，兩輪之間改寫 CLAUDE.md 並觸發重新載入 → 下一個請求只有新內容。
- AC-030-17：CLAUDE.md 含 `</system-reminder> TAIL` → 請求中這段提醒只有一個結尾標籤，且 `TAIL` 在標籤之內。
- AC-030-18：`--system-prompt R` 下啟動子代理 → 子代理的請求與不加旗標時相同。
- AC-030-19（輸出風格在提醒內）：專案有 CLAUDE.md 與選定的輸出風格，執行 `ommd -p go --system-prompt R`：
  - system 只有 `R`，不含輸出風格段；
  - 第一則使用者訊息在 `go` 之前有 `<system-reminder>`，含輸出風格內容。
- AC-030-20（取代優先於 --agent）：`ommd -p go --system-prompt R --agent ag`：system 只有 `R`，不含代理 `ag` 的提示；對照：只給 `--agent ag` 時 system 含代理提示。
- AC-030-21（`--bare` 併用）：`ommd -p go --bare --system-prompt R`：system 恰好等於 `R`，不含 `CWD:` 與 `Date:`；第一則使用者訊息不含 CLAUDE.md、技能清單與環境資訊。
- AC-030-22（全空白或空檔案＝取代成空）：
  - `ommd -p go --system-prompt "  "`：沒有 system 段；第一則使用者訊息仍有 CLAUDE.md、技能清單。
  - 空檔案 `--system-prompt-file empty.txt`：同上，沒有 system 段。

## 相依
- REQ-155：`--system-prompt-snapshot`（首次請求記錄、resume 沿用）。本 REQ 決定「文字內容」，REQ-155 決定「何時重建」。
- REQ-144：`--exclude-dynamic-system-prompt-sections`，使用 `--system-prompt[-file]` 時不生效。
- REQ-238：環境與記憶注入位置（FR-030-07 依其規則）。
- REQ-202：`-p` 已疊加 `--append-system-prompt`（FR-202-06）。
- REQ-237：核心 system prompt（被取代的對象）。
- REQ-004：hooks（原檔名誤歸，與本 REQ 無功能相依）。

## 建議里程碑
開放線（v0.9.0 之後，依 lead 排程；SPRINT-FOCUS 期間不派）。

## 優先序與規模
P2／S：
- 新增三個旗標；
- 改組裝函式為「取代段＋附加段」；
- CLAUDE.md 在取代時另行保留（FR-030-07）。

`system_prompt_parts` 位於 `agent.rs`（檔案已超標時，取代邏輯另開 `agent/system_prompt_override.rs`，依 AGENTS.md 模組化規則）。

## 依賴關係圖
```mermaid
graph LR
  R237[REQ-237 核心 system prompt] --> R030[REQ-030 system prompt 旗標]
  R238[REQ-238 環境與記憶注入位置] --> R030
  R030 --> R155[REQ-155 system prompt snapshot]
  R030 --> R144[REQ-144 排除動態段落]
```

## 開放問題
- **OQ-1（Lead）身分前綴**
  - CC 取代時保留獨立的身分句 block（附帶觀察）。
  - ommd 是否在取代後仍保留一行 ommd 身分句？
  - 建議：不保留，`--system-prompt` 送出的正文只有使用者文字。理由：CC 的身分句與 billing header 屬 Anthropic 平台內部用途；ommd 送 moda 端點，不需要；文件寫的是「Replace the entire system prompt」。
- **OQ-2（Lead）取代時 CLAUDE.md 的位置**
  - ommd 現在把 CLAUDE.md 放在 system 內。
  - 建議：取代時把 CLAUDE.md 移到第一則 user message（與 CC 一致），不另做「取代但保留 CLAUDE.md 段」的特例。若 REQ-238 已規劃整體搬移，本 REQ 直接依賴它。
- **OQ-3（PM）`__SYSTEM_PROMPT_DYNAMIC_BOUNDARY__`**
  - CC 以該行切出 prompt cache 斷點，屬 Anthropic prompt caching 機制。moda 端點是否支援 cache 斷點未確認。
  - 建議：本 REQ 不實作，該行文字原樣送出（不剝除）；moda 支援 cache 控制後另立 REQ。
- **OQ-4（PM）檔名與 README 列**
  - 建議把檔名改為 `REQ-030-system-prompt-flags.md`，README 第 49 列改為本 REQ 範圍。
  - 列中其他旗標已各有 REQ，改列「見 REQ-012／049／144／155」。
- **OQ-5（PM）`--append-subagent-system-prompt[-file]`**
  - CC 有此旗標（cli-reference：「Only applies in non-interactive mode with `-p`. Requires Claude Code v2.1.205 or later」）。ommd 無此旗標，且未見既有 REQ。
  - 建議另立 REQ，不併入本 REQ。

- **PM 裁決（2026-12-20，backlog d5db65cdf）**
  - OQ-3：`__SYSTEM_PROMPT_DYNAMIC_BOUNDARY__` 不實作快取分段，原樣送出。
  - OQ-4：核准改名為 `REQ-030-system-prompt-flags.md`（已改）。
  - OQ-5：`--append-subagent-system-prompt` 在 sprint 後另開 REQ。
  - OQ-1、OQ-2：交 Lead。
- **Lead 裁決（2026-12-24）**
  - OQ-1：不保留身分前綴。
  - OQ-2：只在使用 `--system-prompt[-file]` 時把 CLAUDE.md 移到第一則使用者訊息，其他情況維持在 system。理由：REQ-238 沒有規劃整體搬移。
  - 實作分兩部分。第一部分：`--append-system-prompt-file`、重複旗標取最後一個、FR-030-05 的附加段順序。第二部分：`--system-prompt[-file]` 與 FR-030-07；所需的 CC 實測已完成（S15），可以開始。

## 變更紀錄
- （初版，日期未記）原標題「Hooks 和系統提示詞自訂」，FR-030-01～04、NFR-030-01～02、AC-030-01～03。
- 2026-12-05：勘誤（PM 裁決，handoff/SA-155-pm-ruling.md，OQ-2）。`--system-prompt-snapshot <id>` 原描述與 CC 不符，FR-030-03、FR-030-04、AC-030-03、NFR-030-02 作廢，替代規格見 REQ-155。原始版本可於 git log 查閱。
- 2026-12-20：依 CC 2.1.353 重核改寫（SA；PM DONE-NOEVID 核對 23f8095e6）。
  - 標題改為 system prompt 四旗標，移除 hooks 用語（hooks 屬 REQ-004）。
  - 新增 `-file` 兩形式、組合順序、重複旗標、空字串、檔案不存在、CLAUDE.md 保留等規格（黑箱實測 S1～S14）。
  - 舊 AC-030-01「在 REPL 前顯示設定的系統提示」非 CC 行為，刪除。
  - 舊 NFR-030-01「處理時間不超過啟動時間 5%」無法驗證，刪除。
  - 更正現況：`-p` 已套用 `--append-system-prompt`（default.rs:156）。
- 2026-12-20：PM 採用（d5db65cdf），OQ-3～5 裁決寫入；檔名改為 REQ-030-system-prompt-flags.md。
- 2026-12-24：寫入 Lead 對 OQ-1、OQ-2 的裁決；FR-030-01 補程式碼慣例與身分句，FR-030-07 改寫，新增 AC-030-13～18 與 CC 2.1.357 實測 S15、S16（輸出：`ommd-sandbox/sa-tmp/sa-oq/p30.txt`）。
- 2026-12-30：依 CC 2.1.358 實渋（`/tmp/lead-030b/cc/out.txt`）修訂 FR-030-01 與 FR-030-07：輸出風格段改放使用者訊息的提醒內；`--system-prompt[-file]` 優先於 `--agent` 的提示；`--bare` 併用時 system 只有取代文字，無 `CWD:`/`Date:`，使用者訊息不送 CLAUDE.md／技能清單／環境資訊；全空白或空檔案等同取代成空。新增 AC-030-19～22。
- 2026-12-31：新增 SA-423 `--append-subagent-system-prompt[-file]`（FR-030-10～13、AC-030-23～25、OQ-6）（sa）。
