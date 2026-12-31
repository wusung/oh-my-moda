# REQ-024：`--chrome`／`--no-chrome`（Claude in Chrome）

**狀態：** PM 已採用（2026-12-20，backlog 57bb45803；OQ-1＝A：不實作 Claude in Chrome 整合，只做旗標相容）。backlog SA-024。

## 功能描述
CC 的 `--chrome` 不是「在 Chrome 開啟 Claude Code 介面」（舊版本 REQ 的理解錯誤），而是「開啟 Claude in Chrome 瀏覽器自動化整合」：CLI 透過 Anthropic 的 Claude in Chrome 擴充功能操作使用者的瀏覽器（開分頁、點擊、讀 console、填表）。`--no-chrome` 在已設定「Enabled by default」時，讓單次工作階段不連瀏覽器。

本 REQ 判定此整合對 moda 不適用，並定義 ommd 對這兩個旗標的相容行為。

## 現況（ommd）
- `crates/oh-my-moda-cli/src/args.rs:206-214`：`--chrome`、`--no-chrome` 兩個 bool 旗標，可被解析。
- `args.rs:206` 說明文字為「Enable Chrome browser UI (on by default when Chrome integration is available).」，`args.rs:210-212` 為「Do not launch or connect to the Chrome browser UI…」——兩者都描述成「瀏覽器 UI」，與 CC 語意不符。
- `args.rs:325-329` `chrome_enabled()` 標 `#[allow(dead_code)]`（`args.rs:326`），全 crates 無呼叫端：旗標不產生任何行為。
- `crates/oh-my-moda-cli/tests/no_chrome.rs`：只測 clap 接受旗標（REQ-058 AC-058-01～03）。
- 已部署 rc.11（`ommd 0.8.0-rc.11`）：`ommd --chrome --help`、`ommd --no-chrome --help` 正常印出說明（旗標被接受）。

## Claude Code 行為（來源）
以下引文擷取日期 2026-12-20。

- `claude --help`（2.1.353）：
  - `--chrome                              Turn on Claude in Chrome`
  - `--no-chrome                           Turn off Claude in Chrome`
- https://code.claude.com/docs/en/cli-reference
  - 「`--chrome` | Enable [Chrome browser integration](https://code.claude.com/docs/en/chrome.md) for web automation and testing」
  - 「`--no-chrome` | Disable [Chrome browser integration](https://code.claude.com/docs/en/chrome.md) for this session」
- https://code.claude.com/docs/en/chrome
  - 「Claude Code integrates with the Claude in Chrome browser extension to give you browser automation capabilities from the CLI or the VS Code extension.」
  - Prerequisites：「Claude in Chrome extension version 1.0.36 or later」、「A direct Anthropic plan (Pro, Max, Ultra, Team, or Enterprise)」
  - 「Chrome integration also requires signing in with `/login`. If you authenticate with an API key or a long-lived token from `claude setup-token`, Claude Code keeps Chrome integration off, even when you pass `--chrome`. The browser extension can't authenticate with those credentials.」
  - 「Chrome integration is not available through third-party providers like Amazon Bedrock, Google Cloud's Agent Platform, or Microsoft Foundry.」
  - 「Claude Code starts normally when Chrome isn't running.」
  - 「To start one CLI session without Chrome and leave the setting on, run `claude --no-chrome` in your terminal.」

### CC 2.1.353 黑箱實測（2026-12-20，SA）
**環境**
- 隔離 `CLAUDE_CONFIG_DIR=/tmp/cc-sa024/cfg`，假金鑰 `ANTHROPIC_API_KEY`（API key 登入），`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`。
- 成功路徑用本機假 Messages API（`ANTHROPIC_BASE_URL=http://127.0.0.1:18424`）；`-p hi --output-format stream-json --verbose`，以 `system/init` 的 `tools`、`mcp_servers` 判讀。
- 證據：`/tmp/cc-sa024/out/`（`base.*`、`chrome.*`、`nochrome.*`、`chrome-both.*`、`chrome-debug.log`、`chrome-tty.typescript`），暫存、未進 repo。

| # | 指令 | 結果 |
|---|---|---|
| 1 | `claude -p hi`（基準） | exit 0；init 22 個 tools、`mcp_servers: []`；送 API 的主請求 12 個 tools、system 7363 字元 |
| 2 | `claude -p hi --chrome` | exit 0；init、主請求與 #1 **完全相同**（無瀏覽器工具、無 `claude-in-chrome` MCP server、system prompt 長度相同）；stdout／stderr 無任何 Chrome 訊息 |
| 3 | `claude -p hi --no-chrome` | 同 #1 |
| 4 | `claude -p hi --chrome --no-chrome` | exit 0，同 #1（兩旗標可並用，不報錯） |
| 5 | `claude -p hi --chrome --debug` | exit 0；debug log 一行：`[Claude in Chrome] Disabled: OAuth token has no scope accepted by /api/oauth/validate (needs user:profile, user:office, or user:ccr_inference; env-var and setup-token sessions default to user:inference only)` |
| 6 | 互動模式 `claude --chrome`（pty） | 正常啟動到輸入框，畫面無 Chrome 相關訊息或對話框 |

結論：API key 登入下，CC 接受 `--chrome`／`--no-chrome`，**靜默不生效**（只在 debug log 記一行原因），不改變工具清單、輸出或 exit code。

## 使用者故事
- 作為從 Claude Code 搬腳本過來的使用者，我的啟動指令帶 `--chrome` 或 `--no-chrome`，在 ommd 上不應因此失敗。
- 作為 ommd 使用者，我看 `ommd --help` 時要能知道這兩個旗標在 moda 上不會開啟瀏覽器整合，避免誤以為有瀏覽器自動化。

## 功能需求（FR）
依 OQ-1 建議（不實作 Claude in Chrome，只保留旗標相容）：
- **FR-024-01 旗標相容**：`--chrome`、`--no-chrome` 在互動模式與 `-p` 都接受，可單獨或並用；不改變工具清單、MCP server 清單、system prompt、輸出與 exit code（對標黑箱 #2～#4）。
- **FR-024-02 不顯示訊息**：stdout／stderr 不因這兩個旗標輸出任何文字（對標 #2、#6）。
- **FR-024-03 debug 記錄**：帶 `--chrome` 且啟用 `--debug`／`--debug-file`（`args.rs:68-73`）時，debug log 記一行原因，內容含 `Claude in Chrome` 與「moda 不提供此整合」之意（對標 #5；文字為 moda 例外，不照抄 CC 的 OAuth scope 說明）。
- **FR-024-04 說明文字**：`ommd --help` 的兩旗標說明改為 CC 用語並註明不生效，例：
  - `--chrome`：`Turn on Claude in Chrome (not available with moda; accepted for compatibility, no effect)`
  - `--no-chrome`：`Turn off Claude in Chrome (accepted for compatibility, no effect)`
- **FR-024-05 移除死碼**：移除 `args.rs` 的 `chrome_enabled()` 與其 `#[allow(dead_code)]`；`tests/no_chrome.rs` 改為驗證 FR-024-01。

## 非功能需求（NFR）
- NFR-024-01：旗標處理為純本地，不發出任何網路請求、不偵測瀏覽器、不啟動任何程序。
- NFR-024-02：`-p --output-format json／stream-json` 的 stdout 不得混入任何 Chrome 相關文字。

## 驗收條件（AC）
- AC-024-01：`ommd -p hi --output-format stream-json --verbose` 與加上 `--chrome` 的同一指令相比：exit code 相同；`system/init` 的 `tools` 與 `mcp_servers` 相同；stderr 不含 `chrome`（不分大小寫）。
- AC-024-02：`--no-chrome` 與 `--chrome --no-chrome` 各執行 AC-024-01 同一比對，結果相同。
- AC-024-03：互動模式 `ommd --chrome`（pty）可正常進入輸入框，畫面不出現 Chrome 相關對話框或訊息。
- AC-024-04：`ommd --help` 中 `--chrome` 說明含 `Claude in Chrome` 與 `no effect`；不含 `browser UI`。
- AC-024-05：`rg -n 'chrome_enabled' crates/` 無結果；`cargo test -p oh-my-moda-cli --test no_chrome` PASS。
- AC-024-06：`ommd -p hi --chrome --debug-file /tmp/x.log` 後，`/tmp/x.log` 含一行 `Claude in Chrome` 停用原因；不帶 `--chrome` 時不含。

## 相依
- REQ-058（`--no-chrome`）：內容被本 REQ 涵蓋，見 OQ-2。
- REQ-041（`--ide`）：同屬外部整合旗標，相容策略宜一致。

## 建議里程碑
開放線（v0.9.0 之後）；SPRINT-FOCUS 期間不派。

## 優先序與規模
P3／XS：只改說明文字、刪死碼、補測試；現行行為已等同 FR-024-01。

## 依賴關係圖
```mermaid
graph LR
  CC[CC Claude in Chrome 需 claude.ai 登入與擴充功能] -->|moda 無法提供| R024[REQ-024 旗標相容 SA-024]
  R058[REQ-058 no-chrome] -->|併入| R024
  R024 --> HELP[ommd help 說明文字]
```

## 開放問題
- **OQ-1（PM）是否採用 Claude in Chrome 整合**
  - 事實：CC 的整合需要 Anthropic 的 Claude in Chrome 擴充功能，擴充功能只能用 claude.ai 帳號驗證；API key 與第三方供應商（Bedrock 等）都不可用。moda 為 LiteLLM API key 端點，無 claude.ai 帳號。
  - 選項：A：不實作整合，只保留旗標相容（FR-024-01～05）；B：自建瀏覽器自動化（例：內建 Playwright／CDP MCP）——非 CC 行為，屬新功能。
  - SA 建議 A：與 CC 在 API key 登入下的行為逐項相同，零相容風險；需要瀏覽器自動化的使用者可自行以 `--mcp-config` 加第三方瀏覽器 MCP server。
- **OQ-2（PM）REQ-058 處置**
  - REQ-058 的「`--no-chrome` 優先於 `--chrome`」在兩旗標都不生效時無可觀察差異。
  - SA 建議 REQ-058 併入本 REQ，backlog 對應列改 Superseded by REQ-024。
- **OQ-3（PM）`/chrome` 斜線命令**
  - CC 有 `/chrome`（查連線狀態、管理權限），但本次未實測它在 API key 登入下的輸出，不能確定對標文字。
  - SA 建議本 REQ 不含 `/chrome`；如需處理，另由 SA 實測後補 REQ。
- **OQ-4（Lead）debug log**：FR-024-03 的記錄位置與 debug 分類名稱（`--debug <filter>`）由 Lead 決定。SA 建議做，成本一行，可讓使用者查「為何 --chrome 沒作用」。

- **PM 裁決（2026-12-20，backlog 57bb45803）**
  - OQ-1＝A：不實作瀏覽器整合，只做旗標相容（FR-024-01～05、AC-024-01～06）。需要瀏覽器自動化的使用者以 `--mcp-config` 加第三方 MCP server。
  - OQ-2：REQ-058 併入本 REQ。SA-058 在 v0.8.0 promote 前維持 Redo（Superseded 會擋 promote gate），promote 後改 Superseded by SA-024。
  - OQ-3：本 REQ 不含 `/chrome`。
  - OQ-4：交 Lead。

- **Lead 裁決（2026-12-20）**
  - OQ-4：做。記錄走 SA-016（`--debug [filter]`／`--debug-file`，PR #495）既有的 debug sink，不另開檔案或 stderr 輸出；分類名 `chrome`（`--debug chrome` 可單獨過濾），訊息一行：`--chrome ignored: Claude in Chrome requires a claude.ai login; not supported by ommd`（`--no-chrome` 不記錄）。未開 `--debug` 時不輸出任何文字（對標 CC：API key 登入下靜默不生效）。若派工時 SA-016 debug sink 尚未合入 main，本項先不寫 log，FR-024-03 延到 SA-016 合入後補，不另造 debug 機制。

## 變更紀錄
- 2026-12-02：初版（8b1668c3e；誤將 `--chrome` 理解為「在 Chrome 開啟 UI」）。
- 2026-12-04：格式修訂（f04365791）。
- 2026-12-20：依 CC 2.1.353 重核改寫（SA；PM DONE-NOEVID 核對 23f8095e6）：更正 `--chrome` 語意為 Claude in Chrome 瀏覽器自動化；黑箱實測 API key 登入下兩旗標靜默不生效；狀態改「建議不採用（待 PM 裁決）」，FR 改為旗標相容＋說明文字＋移除死碼；新增 OQ-1～4。
- 2026-12-20：PM 採用（57bb45803），OQ-1～4 裁決寫入開放問題段。

- 2026-12-31 D-356 處置：**不另改條文。** `--chrome`／`--no-chrome` 不生效是 FR-024-01、02 的既定行為（moda 例外）。尚缺 FR-024-03～05：main 仍有 `chrome_enabled()`（`cli/src/args.rs`）。D-356 的 `--chrome` 部分併入 REQ-024 實作。
