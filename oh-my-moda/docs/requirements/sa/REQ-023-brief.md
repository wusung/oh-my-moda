# REQ-023：`--brief`（SendUserMessage 工具開關）

**狀態：** PM 已採用（2026-12-20，backlog d5db65cdf）：第一階段（接受旗標、`--help` 加註）排程；第二階段（SendUserMessage 工具）Deferred（OQ-1＝A）。backlog SA-023。

## 功能描述
CC `--help` 記載 `--brief` 會開啟 SendUserMessage 工具，讓 Claude 透過該工具傳訊息給使用者。

CC 2.1.353 在本機實測（`-p` 與互動模式、關閉或開啟非必要網路流量）中：
- `--brief` 被接受；
- 但工具清單、system prompt、輸出都與不加旗標時完全相同。

SendUserMessage 不在官方工具清單中。推斷該功能另有伺服器端開關（feature flag）控管，未開放時旗標為 no-op。

本 REQ 分兩階段：
- 第一階段：ommd 接受 `--brief` 並與 CC 一樣不改變行為，避免 CC 腳本在 ommd 報 `unexpected argument`。
- 第二階段：SendUserMessage 工具本身，待 CC 行為可觀察或有文件後再定規格（OQ-1）。

## 現況（ommd，main bf2c1371e）
- 無 `--brief`：`crates/oh-my-moda-cli/src/args.rs` 無此欄位，rc.11 實測 `unexpected argument`（backlog SA-023）。
- 原始碼無 SendUserMessage：`rg SendUserMessage crates/` 0 筆。
- 名稱相近但不同的功能：
  - 跨會話 `SendMessage`／`ListAgents`：REQ-148。
  - `SendFeedback`：REQ-150。
  - 兩者都不是 SendUserMessage。

## Claude Code 行為（來源）

### 官方文件與 `--help`（2026-12-20 讀取）
- `claude --help`（2.1.353）逐字：「--brief  Turn on the SendUserMessage tool, which Claude uses to message you」。
- https://code.claude.com/docs/en/cli-reference ：**無** `--brief` 條目。
- https://code.claude.com/docs/en/tools-reference ：工具表**無** SendUserMessage。
  - 只有 `SendMessage`（「Sends a message to an agent team teammate, … or one of your other Claude Code sessions」）、`SendUserFile`、`PushNotification`。
- 文件站搜尋（`https://code.claude.com/docs/.well-known/search?q=--brief SendUserMessage`）無相關結果。
- https://code.claude.com/docs/en/terminal-config 主題色表有「`briefLabelYou` | Color of the `You` label on your messages」、「`briefLabelClaude` | Color of the `Claude` label on assistant messages」。顯示 CC 有 brief 版面，但文件未說明如何進入。

### 執行檔字串（僅供參考，非文件、非行為證據）
`strings` 掃 2.1.353 執行檔可見下列字串，表示 SendUserMessage 存在但受控：
- 「Default transcript view: chat (SendUserMessage checkpoints only) or transcript (full)」（一個設定項說明）；
- 「You ended the turn without calling SendUserMessage.」；
- 環境變數名 `DISABLE_BRIEF_MODE_STOP_HOOK`；
- feature flag 名 `tengu_kairos_brief_config`。

本 REQ 不依這些字串定規格。

### CC 2.1.353 黑箱實測（2026-12-20，SA）

**環境**
- 本機假 Anthropic Messages API（`127.0.0.1:18430`），隔離 `CLAUDE_CONFIG_DIR`，假金鑰。
- 判讀：主請求的 `tools` 名稱清單、`system` 全文；stream-json `system/init`。
- 證據：`/tmp/cc-sa030/out/brief_*`（暫存，未進 repo）。

| # | 情境 | 結果 |
|---|---|---|
| R1 | `claude -p go --output-format stream-json --verbose`（無 `--brief`），`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` | exit 0；tools 21 個，無 SendUserMessage |
| R2 | 同 R1 加 `--brief` | exit 0。tools 與 R1 完全相同；system 全文相同；`system/init` 除 `messaging_socket_path` 外逐欄相同（`view_mode: "default"`） |
| R3 | 同 R2，但不設 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC`（允許抓 feature flag） | 與 R2 相同，無 SendUserMessage |
| R4 | 互動模式（pty）`claude`，輸入 `go` | tools 25 個（多 AskUserQuestion、EnterPlanMode 等），無 SendUserMessage |
| R5 | 互動模式（pty）`claude --brief`，輸入 `go` | tools 與 R4 相同；system 相同；畫面同為一般 transcript，無任何 brief 提示 |

**結論**
- 本機環境（自訂 `ANTHROPIC_BASE_URL`、API key 計費、無 claude.ai 登入）下，`--brief` 為被接受的 no-op。
- SendUserMessage 的工具 schema、觸發時機、輸出呈現**無法在本機測得**。

## 使用者故事
- 作為從 Claude Code 搬腳本的使用者，我的指令帶 `--brief`，在 ommd 不應因 `unexpected argument` 失敗。
- （第二階段，待 OQ-1）作為長時間背景任務的使用者，我希望模型以明確的「訊息」回報進度與結論，而非只在終端輸出。

## 功能需求（FR）
- **FR-023-01 接受旗標**
  - `ommd` 與 `ommd -p` 接受 `--brief`（布林，無值），exit code 與輸出不因此改變（對標 R2、R5）。
  - `ommd --help` 列出 `--brief`，說明文字對標 CC：「Turn on the SendUserMessage tool, which Claude uses to message you」。
  - 第一階段在說明後加註「（目前無作用）」，見 OQ-2。
- **FR-023-02 第一階段不改變工具與提示**：加 `--brief` 時，送給模型的工具清單與 system prompt 與不加時相同。
- **FR-023-03 第二階段（保留）**
  - SendUserMessage 工具規格（名稱、輸入 schema、呈現、`-p` 輸出事件、未呼叫時的提醒）待 OQ-1 裁決後補寫。
  - 本版不得自行設計。

舊 FR-023-03「提供方式查看是否處於簡要訊息模式」無 CC 依據，已刪除。

## 非功能需求（NFR）
- NFR-023-01：`--brief` 解析不得產生網路請求或寫入任何檔案。

## 驗收條件（AC）
以假 API（記錄請求 body）黑箱測試。

- AC-023-01：`ommd -p go --brief`：exit 0，stdout 與 `ommd -p go` 相同（同一假回應）。
- AC-023-02：`ommd -p go --brief --output-format stream-json --verbose` 與不加 `--brief` 各跑一次：
  - 主請求的工具名稱清單相同；
  - system 文字相同（排除時間戳、session id 等每次變動的值）。
- AC-023-03：pty 互動模式 `ommd --brief`，輸入 `go`：正常回覆，假 API 收到 1 個主請求，工具清單與不加旗標時相同。
- AC-023-04：`ommd --help` 輸出含 `--brief` 一列。

## 相依
- REQ-148：跨會話 `SendMessage`（名稱相近，功能不同；第二階段實作時須避免工具名混淆）。
- REQ-150：`SendFeedback`（同上）。
- REQ-012：`-p` 輸出規格（第二階段若新增事件型別）。

## 建議里程碑
- 第一階段：開放線，可與任一 CLI 旗標批次一起做（P3／XS）。
- 第二階段：不排程，待 OQ-1。

## 優先序與規模
- 第一階段：P3／XS（一個 clap 布林旗標＋help 文字）。
- 第二階段：規模未知。

## 依賴關係圖
```mermaid
graph LR
  P1[REQ-023 第一階段 接受 --brief no-op] --> P2[REQ-023 第二階段 SendUserMessage 工具]
  OQ1[OQ-1 CC 行為可觀察或有文件] --> P2
  R148[REQ-148 SendMessage] -.名稱區隔.-> P2
```

## 開放問題
- **OQ-1（PM）第二階段如何處理**
  - CC 的 SendUserMessage 在官方文件未記載，本機 CC 也無法開啟（R1～R5）。
  - 選項：
    - A：第二階段標 Deferred，每次 CC 升版時由 SA 重測 R2／R5；出現可觀察行為或文件後再寫規格。
    - B：以執行檔字串推測規格先做。
    - C：整個 REQ 標 Rejected。
  - SA 建議 A。B 違反「報告不可盡信、以實測為準」原則。C 會讓帶 `--brief` 的 CC 腳本在 ommd 失敗。
- **OQ-2（PM）`--help` 是否加註「目前無作用」（moda 例外）**
  - CC `--help` 沒有加註，但 CC 的功能是伺服器端開關，ommd 的 no-op 則是確定沒做。
  - 建議加註，避免使用者誤以為已有 SendUserMessage。這是與 CC 文字的差異，須 PM 核准。
- **OQ-3（Lead）旗標放在哪個檔**
  - 依 AGENTS.md 模組化規則，在 `args.rs` 加一個欄位即可。`args.rs` 目前 748 行，接近 800 行上限，是否改放子模組由 Lead 決定。

- **PM 裁決（2026-12-20，backlog d5db65cdf）**
  - OQ-1＝A：第二階段 Deferred，每次 CC 升版重測。
  - OQ-2：核准 `--help` 加註「（目前無作用）」；這與 CC 文字不同，屬 moda 例外。
  - OQ-3：交 Lead。

## 變更紀錄
- （初版，日期未記）FR-023-01～04、NFR-023-01～04、AC-023-01～04。
  - AC 多為「具體行為需根據實作定義」等不可測敘述。
  - AC 主詞誤寫為 `claude`。
- 2026-12-20：依 CC 2.1.353 重核改寫（SA；PM DONE-NOEVID 核對 23f8095e6）。
  - 黑箱實測 R1～R5：`--brief` 在本機為被接受的 no-op，SendUserMessage 未出現於工具清單。
  - 官方文件無 `--brief` 與 SendUserMessage 條目。
  - 規格改為兩階段：第一階段接受旗標、不改行為；第二階段待 OQ-1。
  - 刪除無 CC 依據的「查看模式狀態」需求與不可測 AC。
- 2026-12-20：PM 採用（d5db65cdf），OQ-1＝A（Deferred）、OQ-2 核准加註。
