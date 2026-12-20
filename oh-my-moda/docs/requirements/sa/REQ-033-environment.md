# REQ-033：`--environment <environment_id>`（在自架環境建立雲端工作階段）

**狀態：** PM 已採用（2026-12-20，backlog f253068ba；OQ-1＝B，套用 REQ-026 OQ-3 共用策略 B）。`--environment` 是 CC 正式選項，不是 Rejected。backlog SA-033（Low）。

## 功能描述
CC 的 `--environment <ccpool_…>` 不是「切換本地／測試環境」（舊版本 REQ 的理解錯誤），而是「建立一個新的雲端工作階段，派送到組織在 claude.ai 建立的自架環境（self-hosted environment）上的 runner 執行」，CLI 印出工作階段 ID 與連結後結束。本 REQ 記錄 CC 行為、判定對 moda 不適用，並定義 ommd 收到此旗標時的行為。

## 現況（ommd）
- 無：`rg -n -i 'environment_id|ccpool|"environment"' crates/oh-my-moda-cli/src/` 無結果（`crates/oh-my-moda-config/src/auto_mode.rs:23` 的 `"environment"` 是 auto mode 設定分類，與本 REQ 無關）。
- 已部署 rc.11：`ommd --environment ccpool_x` 輸出 `error: unexpected argument '--environment' found`，exit 2。

## Claude Code 行為（來源）
以下引文擷取日期 2026-12-20。

- `claude --help`（2.1.353）：`--environment <environment_id>  Create a new cloud session that runs on the given self-hosted environment (ccpool_...).`
- https://code.claude.com/docs/en/cli-reference：
  - 「`--environment <environment-id>` | Create a new cloud session that runs on the self-hosted environment with the given ID. Environment IDs start with `ccpool_`. … Requires Claude Code v2.1.224 or later」
  - 只與 `--environment` 並用的旗標：`--ref <branch>`（v2.1.224）、`--correlation-id <id>`、`--metadata <key=value>`（v2.1.328）。
- https://code.claude.com/docs/en/self-hosted-environments-testing（`--environment` dispatch behavior）：
  「Claude Code creates the session, prints the session ID and a link to it, and exits. The flag takes precedence over the `remote.defaultEnvironmentId` setting. It doesn't support `--output-format stream-json`, and can't be combined with flags that resume, attach to, or preconfigure a session, such as `--resume`, `--continue`, `--teleport`, `--session-id`, or `--init-only`. `--cloud` is rejected with a session ID or URL, and in non-interactive runs when it carries a description. A bare `--cloud` is treated as absent.」
- https://code.claude.com/docs/en/self-hosted-environments：
  - 「Self-hosted environments are in public beta on Team and Enterprise plans and are off by default.」
  - 「**Environment**: a named destination that cloud sessions can be sent to. Your organization creates environments in claude.ai admin settings, and each one groups a set of runners.」
  - 「By default, model inference uses the Anthropic API. … the session authenticates with an Anthropic-issued, session-scoped OAuth token.」
  - 「A self-hosted environment moves session execution into your network. The control plane remains Anthropic-hosted: session orchestration, queueing, and the claude.ai interface continue to run on Anthropic's infrastructure.」
  - 「The conversation itself, including prompts, responses, and tool results, goes to `api.anthropic.com`」

### CC 2.1.353 黑箱實測（2026-12-20，SA）
**環境**
- 隔離 `CLAUDE_CONFIG_DIR=/tmp/cc-sa024/cfg`，假金鑰 `ANTHROPIC_API_KEY`（未登入 claude.ai），`ANTHROPIC_BASE_URL=http://127.0.0.1:1`（不可連線）。互動情境以 `script` 提供 pty。
- 證據：`/tmp/cc-sa024/out/env-*.stderr`、`env-tty*.typescript`，暫存、未進 repo。

| # | 指令 | exit | stderr |
|---|---|---|---|
| 1 | `claude --environment` | 1 | `error: option '--environment <environment_id>' argument missing` |
| 2 | `claude --environment bogus` | 1 | `Error: --environment expects a self-hosted environment id (ccpool_...), got "bogus"` |
| 3 | `claude --environment ccpool_test123`（非 pty、無 prompt） | 1 | `Error: non-interactive --environment requires a prompt (positional or stdin). Run from a TTY for an interactive cloud session.` |
| 4 | `claude -p hi --environment ccpool_test123` | 1 | `Error: Cloud sessions require a claude.ai login. Run /login to authenticate.` |
| 5 | `claude --environment ccpool_test123`（pty，API key 已核准） | 1 | ``Error: Cloud sessions need a claude.ai sign-in. Run `claude auth login` (or /login in a local session), then try again.`` |
| 6 | `claude -p hi --environment ccpool_test123 --resume <uuid>` | 1 | `Error: --environment cannot be combined with --resume, --continue, or --teleport` |
| 7 | `claude -p hi --environment ccpool_test123 --continue` | 1 | 同 #6 |
| 8 | `claude -p hi --environment ccpool_test123 --output-format stream-json --verbose` | 1 | `Error: --environment does not support --output-format stream-json` |
| 9 | `claude -p hi --environment ccpool_test123 --cloud session_abc` | 1 | `Error: --environment creates a new session; it cannot be combined with --cloud <session_id\|url>` |

觀察：
- 檢查順序：參數格式（#1、#2）→ 旗標並用（#6～#9）→ 非互動是否有 prompt（#3）→ claude.ai 登入（#4、#5）。
- API key 登入下一律在登入檢查失敗，不發任何模型請求。

## 使用者故事
- 作為從 CC 搬腳本的使用者，我在 ommd 帶 `--environment ccpool_…` 時，要得到清楚的「ommd 不支援，原因是…」並以非零 exit code 失敗。
- 作為 PM，我需要確認 `--environment` 是否為 CC 選項，以決定 backlog SA-033 的處置。

## 功能需求（FR）
依 OQ-1 建議（B 案：辨識旗標、固定訊息、exit 1）：
- **FR-033-01 辨識旗標**：`--environment <environment_id>` 為 ommd 已知旗標，需要一個值；缺值時為 CLI 錯誤（exit 1 或 clap 預設，由 Lead 決定），`ommd --help` 列出並註明 moda 不支援。
- **FR-033-02 一律拒絕**：帶 `--environment <任意值>`（不論是否互動、是否並用其他旗標、值是否 `ccpool_` 開頭），ommd 在任何網路請求與工作階段建立之前，於 stderr 印一行固定訊息並 exit 1，stdout 無輸出。不做 CC 的格式與並用檢查（#2、#6～#9）：那些檢查服務於後續派送，ommd 不派送。
- **FR-033-03 訊息文字**：建議 `--environment isn't available in ommd: self-hosted environments run Claude Code cloud sessions, which need a claude.ai sign-in and Anthropic's control plane.`（PM 可改，AC 以最終文字為準）。
- **FR-033-04 附屬旗標**：`--ref`、`--correlation-id`、`--metadata` 依 OQ-2 處理。
- **FR-033-05 設定**：`remote.defaultEnvironmentId` 設定鍵依 OQ-2 處理。

## 非功能需求（NFR）
- NFR-033-01：拒絕路徑不發網路請求、不寫工作階段檔。
- NFR-033-02：拒絕在 100 ms 內完成（純參數檢查）。

## 驗收條件（AC）
- AC-033-01：`ommd --environment ccpool_test123 </dev/null`：exit 1；stderr 恰為 FR-033-03 的訊息一行；stdout 為空。
- AC-033-02：`ommd -p hi --environment ccpool_test123`、`ommd -p hi --environment bogus`、`ommd -p hi --environment ccpool_test123 --continue` 各自結果同 AC-033-01。
- AC-033-03：`ommd --environment`（缺值）exit 非 0，stderr 含 `--environment`。
- AC-033-04：AC-033-01／02 執行時，假 API 未收到任何請求。
- AC-033-05：`ommd --help` 含 `--environment`，說明含 `not available`。

## 相依
- REQ-103／REQ-025（`--cloud`）、REQ-053（`--teleport`）、REQ-026（`--desktop`）：同屬依賴 Anthropic 託管服務的旗標，處置與訊息格式宜一致（REQ-026 OQ-3）。

## 建議里程碑
開放線（v0.9.0 之後）；SPRINT-FOCUS 期間不派。

## 優先序與規模
P3／XS：一個旗標、一個提早結束的分支、一個整合測試。

## 依賴關係圖
```mermaid
graph LR
  CP[Anthropic 控制平面與 claude.ai 登入] --> CC[CC environment 派送雲端工作階段]
  CC -->|moda 無控制平面| R033[REQ-033 辨識並拒絕 SA-033]
  R026[REQ-026 desktop OQ-3 共用策略] -.-> R033
  R103[REQ-103 cloud] -.-> R033
```

## 開放問題
- **OQ-1（PM）是否採用 `--environment`**
  - 事實：`--environment` 是 CC 2.1.353 正式選項（`claude --help`、cli-reference 皆列）；但派送、排隊、工作階段 ID 與連結都由 Anthropic 控制平面提供，環境在 claude.ai 管理頁建立，需 Team／Enterprise 方案與 claude.ai 登入。moda 為 LiteLLM API key 端點，無此控制平面。產品原則的例外條件（moda 平台本身的需要）成立。
  - 選項：
    - A：不辨識，維持現況 clap `unexpected argument`（exit 2），backlog SA-033 改 Rejected（理由改為「依賴 Anthropic 控制平面」，不是「非 CC 選項」）。
    - B：辨識旗標，固定訊息 exit 1（FR-033-01～03）。
  - SA 建議 B，理由同 REQ-026 OQ-1；並與 REQ-026 OQ-3 一起裁定共用策略。
- **OQ-2（PM）附屬旗標與設定**
  - `--ref`、`--correlation-id`、`--metadata` 只在 `--environment` 下有意義；`remote.defaultEnvironmentId` 是預設環境設定。
  - SA 建議：B 案下三個附屬旗標一併辨識，單獨出現時同樣印 FR-033-03 訊息 exit 1；`remote.defaultEnvironmentId` 設定鍵忽略不報錯（與其他未支援設定鍵一致）。A 案下全部不新增。
- **OQ-3（Lead）訊息輸出點**：拒絕檢查放在參數解析後、設定載入前，或沿用既有的提早結束路徑，由 Lead 決定；須滿足 NFR-033-01。

### Lead 裁決（2026-12-20）
- **OQ-3：參數解析後、設定載入前。** 在 CLI 入口完成 clap 解析後、讀取任何 settings／憑證、建立工作階段或發出網路請求之前檢查；命中 `--environment`、`--ref`、`--correlation-id`、`--metadata`（單獨或組合）即印 FR-033-03 訊息到 stderr、exit 1。理由：此點之前沒有任何副作用，NFR-033-01 自然成立，也不受設定檔解析失敗影響（壞設定不會蓋掉此訊息）。
- 共用：與 REQ-026（`--desktop`）的拒絕放同一個檢查函式（新檔，例 `cli/src/unsupported_hosted.rs`，一個旗標一行清單），入口只加一行呼叫，不在 main.rs 寫判斷；`/desktop` 斜線命令走 slash command 清單，不經此函式。

- **PM 裁決（2026-12-20，backlog f253068ba）**
  - OQ-1＝B（同 REQ-026 OQ-3 共用策略）：
    - 辨識旗標，在網路請求與工作階段建立之前，於 stderr 印 FR-033-03 固定訊息；exit 1，stdout 空。
    - 訊息格式（REQ-026 OQ-3 共用策略 B）：一行 `--<旗標> isn't available in ommd: <原因>.`，寫 stderr，exit 1，stdout 空，不發網路請求、不建立工作階段。
  - OQ-2：採 SA 建議。
    - `--ref`／`--correlation-id`／`--metadata` 一併辨識，單獨出現時同樣印訊息並 exit 1。
    - `remote.defaultEnvironmentId` 設定鍵忽略，不報錯。
  - OQ-3（輸出點）：交 Lead。
  - AC-033-01～05。

## 變更紀錄
- 2026-12-03：初版（de2e0b384；誤將 `--environment` 理解為切換本地／測試環境）。
- 2026-12-04：格式修訂（f04365791）。
- 2026-12-20：依 CC 2.1.353 重核改寫（SA；PM DONE-NOEVID 核對 23f8095e6）：確認 `--environment` 是 CC 正式選項（更正 PM「非 CC 選項」判斷），語意為在自架環境建立雲端工作階段；黑箱實測 9 種情境；狀態改「建議不採用（待 PM 裁決）」，理由為依賴 Anthropic 控制平面與 claude.ai 登入；FR／AC 改為辨識旗標＋固定訊息拒絕；新增 OQ-1～3。
- 2026-12-20：PM 採用（f253068ba），OQ-1～3 裁決寫入開放問題段；依 PM 指示確認本 REQ 套用 REQ-026 OQ-3 共用策略 B（訊息格式與 `--desktop` 一致）。
