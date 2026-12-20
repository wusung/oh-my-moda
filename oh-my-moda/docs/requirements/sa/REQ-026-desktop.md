# REQ-026：`--desktop`（在 Claude Desktop app 開啟）

**狀態：** PM 已採用（2026-12-20，backlog e45f4129a；OQ-1＝B，moda 平台例外：功能本體無法在 moda 運作）。backlog SA-026（降 Low，v0.9.0）。

## 功能描述
CC 的 `--desktop` 不是「ommd 自帶的桌面 UI」（舊版本 REQ 的理解錯誤），而是「開啟已安裝的 Claude Desktop app，並在目前目錄（或指定工作階段）開啟 Code 分頁，CLI 隨即結束」。本 REQ 判定此功能對 moda 不適用，並定義 ommd 收到此旗標時的行為。

## 現況（ommd）
- 無：`rg -n -i desktop crates/oh-my-moda-cli/src/args.rs` 無結果。
- 已部署 rc.11：`ommd --desktop --help` 輸出 `error: unexpected argument '--desktop' found`（clap 預設錯誤，exit 2）。
- 相關但不同的功能：`ommd mcp add-from-claude-desktop`（`crates/oh-my-moda-cli/src/commands/mcp/add_from_claude_desktop.rs`）讀 Claude Desktop 的 MCP 設定檔，與本 REQ 無關。

## Claude Code 行為（來源）
以下引文擷取日期 2026-12-20。

- `claude --help`（2.1.353）：`--desktop  Open in the Claude Desktop app instead of the terminal (with --continue or --resume <id> to pick the session)`
- https://code.claude.com/docs/en/cli-reference：
  「`--desktop` | Open the Claude Desktop app on the current directory and exit without starting a session in the terminal. Add `--continue`, or `--resume` with a session ID, to open that session in Desktop. Takes no prompt and no other flags except `--verbose` and the `--debug` flags. Requires Claude Code v2.1.285 or later and a Claude subscription.」
- https://code.claude.com/docs/en/desktop（Coming from the CLI?）：
  - 「The `/desktop` command works on macOS, Windows, and Linux outside WSL when you sign in with a Claude subscription, with these limits:」
  - 「**Linux**: requires Claude Code v2.1.335 or later and a graphical desktop. On Linux, the command isn't available in Docker, over SSH, or in a background session.」
  - 「**API keys and cloud providers**: the command isn't available with API key authentication or on Amazon Bedrock, Google Cloud's Agent Platform, or Microsoft Foundry.」
  - 「Claude Code prints `Opening session <session-id> in Claude Desktop`, the session opens in the app, and the command exits.」
  - CLI flag equivalents 表：「`--print`, `--output-format` | Not available. Desktop is interactive only.」
- https://code.claude.com/docs/en/changelog：
  - 2.1.335：「Linux: Added `/desktop` and `claude --desktop` on Linux desktops」
  - 2.1.347：「Added `/desktop` and `claude --desktop` for people signed in with an API key or a Console account; `/desktop` asks before it copies your session to Claude Desktop」
  - **來源衝突**：2.1.347 changelog 說 API key 使用者可用，desktop 文件與 cli-reference 仍寫需要 Claude subscription、API key 不可用。本 REQ 的判定不依賴此衝突：不論哪一種，開出來的都是 Anthropic 的 Desktop app，不走 moda 端點。

### CC 2.1.353 黑箱實測（2026-12-20，SA）
**環境**
- 隔離 `CLAUDE_CONFIG_DIR=/tmp/cc-sa024/cfg`，假金鑰 `ANTHROPIC_API_KEY`，`ANTHROPIC_BASE_URL` 指向本機假 API 或 `127.0.0.1:1`。
- 本機為 SSH 連線的 Linux（`SSH_CONNECTION` 已設、無 `DISPLAY`），未安裝 Claude Desktop。互動情境以 `script` 提供 pty。
- 證據：`/tmp/cc-sa024/out/desktop-*.stderr`、`desktop-tty*.typescript`，暫存、未進 repo。

| # | 指令 | exit | 輸出（stderr／畫面） |
|---|---|---|---|
| 1 | `claude -p hi --desktop` | 1 | ``--desktop opens the Claude Desktop app and can't run non-interactively (`--print`, `--sdk-url`, `--init-only`, or redirected output).`` |
| 2 | `claude --desktop`（stdin 為 /dev/null，非 pty） | 1 | 同 #1 |
| 3 | `claude --desktop --continue`（非 pty） | 1 | 同 #1 |
| 4 | `claude --desktop`（pty） | 1 | `--desktop isn't available here. Run it on macOS, Windows, or in a terminal on a Linux desktop (not WSL, Docker, or SSH).` |
| 5 | `claude --desktop --continue`（pty） | 1 | 同 #4 |
| 6 | `claude --desktop --verbose`（pty） | 1 | 同 #4（`--verbose` 允許並用） |
| 7 | `claude --desktop --model sonnet`（pty） | 1 | ``--desktop only opens the Claude Desktop app; it can't be combined with `--model`.`` |
| 8 | `claude --desktop hi`（pty） | 1 | ``--desktop doesn't take a prompt yet. Run `claude --desktop`, then type it in the app.`` |

觀察：
- 檢查順序為：非互動檢查（#1～3）→ 旗標／prompt 並用檢查（#7、#8）→ 平台檢查（#4～6）。
- 未能實測「圖形桌面＋已安裝 Desktop＋API key」的路徑（本機無圖形環境），該路徑的訊息未知，不寫入對標。

## 使用者故事
- 作為從 CC 搬過來的使用者，我在 ommd 打 `--desktop` 時，要得到一句清楚的「ommd 不支援，原因是…」，而不是看不懂的 `unexpected argument`。
- 作為 CI 維護者，帶 `--desktop` 的腳本要以非零 exit code 失敗，不能靜默成功。

## 功能需求（FR）
依 OQ-1 建議（B 案：辨識旗標、固定訊息、exit 1）：
- **FR-026-01 辨識旗標**：`--desktop` 為 ommd 已知旗標（不再是 clap unknown argument），`ommd --help` 列出，說明註明 moda 不支援。
- **FR-026-02 一律拒絕**：只要帶 `--desktop`（不論是否互動、是否並用 `--continue`／`--resume`／prompt／其他旗標），ommd 在建立工作階段、讀設定以外的任何動作與網路請求之前，於 stderr 印一行固定訊息並 exit 1，stdout 無輸出。
- **FR-026-03 訊息文字**：建議 `--desktop isn't available in ommd: it opens the Claude Desktop app, which can't use the moda endpoint or open ommd sessions.`（PM 可改，AC 以最終文字為準）。
- **FR-026-04 `/desktop`**：互動模式的 `/desktop` 斜線命令依 OQ-2 處理。

## 非功能需求（NFR）
- NFR-026-01：拒絕路徑不發網路請求、不啟動外部程式、不寫工作階段檔。
- NFR-026-02：拒絕在 100 ms 內完成（純參數檢查）。

## 驗收條件（AC）
- AC-026-01：`ommd --desktop </dev/null`：exit 1；stderr 恰為 FR-026-03 的訊息一行；stdout 為空。
- AC-026-02：`ommd -p hi --desktop`、`ommd --desktop --continue`、`ommd --desktop --resume 00000000-0000-0000-0000-000000000000`、`ommd --desktop hi` 各自結果同 AC-026-01。
- AC-026-03：AC-026-01／02 執行前後，工作階段目錄檔案數不變，且（以假 API 計數）未收到任何請求。
- AC-026-04：`ommd --help` 含 `--desktop`，說明含 `not available`。

## 相依
- REQ-033（`--environment`）、REQ-103（`--cloud`）、REQ-053（`--teleport`）：同屬「依賴 Anthropic 託管產品」的旗標，拒絕訊息格式宜一致（見 OQ-3）。
- README 第 496 行已把 CC 2.1.347 changelog「`/desktop` 與 `claude --desktop` 支援 API key」對應到本 REQ。

## 建議里程碑
開放線（v0.9.0 之後）；SPRINT-FOCUS 期間不派。

## 優先序與規模
P3／XS：一個旗標、一個提早結束的分支、一個整合測試。

## 依賴關係圖
```mermaid
graph LR
  CC[CC desktop 開啟 Claude Desktop app] -->|Desktop 不走 moda 端點| R026[REQ-026 辨識並拒絕 SA-026]
  R026 -. 訊息格式一致 .-> R033[REQ-033 environment]
  R026 -. 訊息格式一致 .-> R103[REQ-103 cloud]
```

## 開放問題
- **OQ-1（PM）是否採用 `--desktop`**
  - 事實：功能本體是 Anthropic 的 Claude Desktop app；Desktop 以 Claude 帳號登入並使用 Anthropic 模型，無法改接 moda 端點，也不認 ommd 的工作階段格式。產品原則的例外條件（moda 平台本身的需要）成立。
  - 選項：
    - A：不辨識，維持現況 clap `unexpected argument`（exit 2），backlog SA-026 改 Rejected。
    - B：辨識旗標，固定訊息 exit 1（FR-026-01～03）。
  - SA 建議 B：exit code 與 CC 的拒絕路徑一致（CC 各種不可用情境皆 exit 1），且訊息說明原因；成本 XS。
- **OQ-2（PM）`/desktop` 斜線命令**
  - CC 有 `/desktop`（把目前工作階段搬到 Desktop），ommd 無。
  - SA 建議與 `--desktop` 同一處置：B 案下 `/desktop` 印同義訊息、不結束工作階段；A 案下不新增。
- **OQ-3（PM）Anthropic 託管功能旗標的共用策略**
  - `--desktop`、`--environment`、`--cloud`、`--teleport`、`--remote-control` 都依賴 Anthropic 託管服務或 app。
  - SA 建議 PM 一次裁定共用策略（全部 A 或全部 B），各 REQ 只套用。

- **PM 裁決（2026-12-20，backlog e45f4129a）**
  - OQ-1＝B：辨識旗標，stderr 印固定訊息、exit 1，不建立工作階段、不送請求。屬 moda 平台例外，因為功能本體無法在 moda 運作。訊息採 FR-026-03 建議文字。
  - OQ-2：`/desktop` 也採 B，印同義訊息，不結束工作階段。
  - OQ-3＝共用策略 B：
    - 依賴 Anthropic 託管服務、且 ommd 沒有原生實作的旗標（`--desktop`、`--environment`），一律辨識並以固定訊息 exit 1。
    - 訊息格式（REQ-026 OQ-3 共用策略 B）：一行 `--<旗標> isn't available in ommd: <原因>.`，寫 stderr，exit 1，stdout 空，不發網路請求、不建立工作階段。
    - ommd 已有原生實作的 `--cloud`（SA-103）、`--remote-control`（SA-048）維持現行行為。
    - `--teleport`（SA-053）在 SA 重核 REQ-053 時套用同一原則。

## 變更紀錄
- 2026-12-02：初版（8b1668c3e；誤將 `--desktop` 理解為 ommd 自帶桌面 UI，AC 為 placeholder 文字）。
- 2026-12-04：格式修訂（f04365791）。
- 2026-12-20：依 CC 2.1.353 重核改寫（SA；PM DONE-NOEVID 核對 23f8095e6）：更正 `--desktop` 語意為開啟 Claude Desktop app；記錄文件與 changelog 對 API key 的來源衝突；黑箱實測 8 種情境皆 exit 1；狀態改「建議不採用（待 PM 裁決）」；FR／AC 改為辨識旗標＋固定訊息拒絕；新增 OQ-1～3。
- 2026-12-20：PM 採用（e45f4129a），OQ-1～3 裁決寫入開放問題段。
