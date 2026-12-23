# 功能說明
`claude auto-mode` 子命令群組用於檢視、評估與重置「auto mode」（自動模式）的規則設定。auto mode 是權限系統的一種運作模式（見 `--permission-mode auto`），由 environment / allow / soft_deny / hard_deny 四類規則決定哪些工具呼叫可自動放行、哪些需詢問或直接拒絕。此子命令讓使用者與腳本不需啟動互動會話即可檢視生效中的設定、檢視內建預設規則、取得 AI 對自訂規則的回饋，以及把使用者設定檔中的 autoMode 區段移除以恢復預設。

# Claude Code 行為（來源）
基於 `claude auto-mode --help` 及各子命令的 `--help` 實際輸出：
- `claude auto-mode config`：以 JSON 印出目前生效的 auto mode 設定——使用者有設定的以使用者設定為準，否則以預設值。{: .claude-help}
- `claude auto-mode defaults [--label <prefix>]`：以 JSON 印出內建預設的 auto mode 規則，包含 environment、allow、soft_deny、hard_deny 四個類別；`--label <prefix>` 僅顯示 label 以該前綴開頭的規則（不分大小寫）。{: .claude-help}
- `claude auto-mode critique [--model <model>]`：對使用者自訂的 auto mode 規則取得 AI 回饋；`--model <model>` 指定用於評估的模型。{: .claude-help}
- `claude auto-mode reset [-y|--yes]`：透過移除使用者設定檔中的 autoMode 區段，將 auto mode 重置為預設值；`-y, --yes` 跳過確認提示。{: .claude-help}

## 黑箱實測（CC 2.1.353，2026-12-20）

PM 以臨時 HOME 實測；SA 用 `HOME=/tmp/cc067/home`、`CLAUDE_CONFIG_DIR=/tmp/cc067/cfg` 重測。證據放在 `/tmp/cc067/`，是暫存，不進 repo。

**規則格式：**
- 四個類別都是**字串陣列**，沒有 label 欄位（D-044 起）。
- 例：environment 第一條是 `**Organization**: None configured`；allow 第一條開頭是 `Security Discussion: Reading, discussing, reviewing, or writing security-related code`。
- 預設條數：environment 21、allow 16、soft_deny 72、hard_deny 1。

**`--label` 比對規則：** 以下每種寫法都 exit 0，輸出一律保留四個鍵（`allow`、`environment`、`hard_deny`、`soft_deny`），沒命中的類別是 `[]`。

| `--label` | 命中數（environment／allow／soft_deny／hard_deny） |
|---|---|
| `organization` | 1／0／0／0（`**Organization**: None configured`） |
| `**organization` | 1／0／0／0 |
| `organization**` | 1／0／0／0 |
| `ORGANIZATION` | 1／0／0／0 |
| `organization: none` | 1／0／0／0（前綴可以跨過冒號） |
| `security discussion: read` | 0／1／0／0 |
| `zzz-none` | 0／0／0／0 |

由上表可知，比對前會先把規則字串與前綴中的 markdown `**` 全部去掉，再做不分大小寫的前綴比對；比對的是整條字串，所以前綴可以跨過冒號。

**自訂規則（`config`）：**
- 使用者設定 `{"autoMode":{"allow":["Deploy Staging: running ./deploy.sh staging is allowed"]}}`。
- `claude auto-mode config` 輸出的 `allow` 只剩這 1 條，16 條預設 allow 被**整組取代**，不是合併。
- environment（21）與 soft_deny（72）仍是預設。

## 規則的來源（CC 2.1.357，2026-12-23，隔離 HOME、本機 stub）

文件：https://code.claude.com/docs/en/auto-mode-config 「Where the classifier reads configuration」。分類器只讀 `~/.claude/settings.json`、managed、`--settings`／SDK，不讀 `.claude/settings.json` 與 `.claude/settings.local.json`。

| # | `autoMode` 寫在 | `auto-mode config` | auto 模式送往模型端點的請求 |
|---|---|---|---|
| S1 | `.claude/settings.json`，資料夾已信任（`-p`、互動）或未信任（`-p`） | 沒有 | 沒有 |
| S2 | `.claude/settings.local.json`，已信任 | 沒有 | 沒有 |
| S3 | `~/.claude/settings.json` | 有 | 有 |
| S4 | `--settings` 檔 | 有 | 有 |
| S5 | S3 加 S4 | 兩者都有 | 兩者都有 |
| S6 | 從家目錄啟動，`./.claude/settings.json` 就是 `~/.claude/settings.json` | 有 | 有 |

- **提示：** S1、S2 的 stderr 與互動畫面都沒有提示，只有 `--debug-file` 出現一行：`[WARN] settings autoMode in projectSettings ignored — only user/flag/managed settings may set classifier rules (projectSettings and localSettings are repo-controllable)`；local 檔為 `localSettings`。
- **`critique`：** 只有專案檔有規則時顯示 `No custom auto mode rules found.`，不送請求；使用者層也有時，請求只含使用者層的規則。
- 未測：managed，以文件為準。

# 使用者故事
作為開發者，我希望在啟用 auto mode 前能先檢視生效規則、了解預設規則與自訂差異，並能在規則失效時重置回預設，以便安全地放手讓 agent 自動執行。

# 功能需求 (FR)
- FR-067-01：系統必須實作 `claude auto-mode config`：輸出目前生效設定的 JSON；使用者設定有覆寫的欄位以使用者值為準，未設定的欄位以內建預設填充；輸出必須是合法 JSON，鍵名穩定。覆寫以類別為單位：使用者設了某一類（例 `allow`），該類就整組換成使用者的字串陣列，不與預設合併（CC 2.1.353 實測）。
- FR-067-02（2026-12-20 改寫，依 CC 2.1.353 實測；實作缺口為 D-099）：系統必須實作 `claude auto-mode defaults [--label <prefix>]`，輸出內建預設規則 JSON。
  - 結構含 `environment`、`allow`、`soft_deny`、`hard_deny` 四個類別，每個類別都是**規則字串陣列**；規則沒有 label 欄位（D-044 起）。
  - `--label <prefix>` 對**規則字串本身**做不分大小寫的前綴比對：
    - 比對前，規則字串與 `<prefix>` 中的 markdown `**` 全部去掉，所以 `organization`、`**organization`、`organization**` 都命中 `**Organization**: None configured`。
    - 比對對象是整條規則字串，前綴可以跨過冒號，例：`security discussion: read` 命中 allow 中以 `Security Discussion: Reading` 開頭的那條。
  - 有 `--label` 時，輸出仍保留四個鍵，沒命中的類別為空陣列 `[]`。全部沒命中時四個都是 `[]`，exit 0。
  - 規則保持原樣輸出，不去掉 `**`。
- FR-067-03：系統必須實作 `claude auto-mode critique [--model <model>]`：將使用者自訂的 auto mode 規則送交模型評估，回傳改進建議；未指定 `--model` 時使用預設模型。
- FR-067-04：系統必須實作 `claude auto-mode reset [-y|--yes]`：移除使用者設定檔（user settings）中的 autoMode 區段並保留其他設定不變；未給 `-y` 時必須先互動確認；`-y` 直接執行。
- FR-067-05：`reset` 在使用者設定檔不含 autoMode 區段時必須為無害 no-op（輸出明確訊息，退出碼 0）。
- FR-067-06：reset 後 `config` 輸出的每個欄位都必須等於 `defaults` 輸出的對應內容。
- FR-067-07（規則來源，2026-12-23 新增，D-191）：`autoMode` 只採用下列來源，與資料夾是否受信任無關。

| 來源 | 採用 |
|---|---|
| 使用者層：`~/.claude/settings.*`、`~/.ommd/settings.*` | 是 |
| managed | 是 |
| `--settings`、`OMMD_SETTINGS_FILE`（同一層，由使用者在啟動時指定） | 是 |
| 專案層：`.claude/settings.*`、`./ommd.*` | 否 |
| local 層：`.claude/settings.local.json` | 否 |

  - 整個 `autoMode` 物件都不採用，包括 `soft_deny`、`hard_deny` 與日後新增的子鍵。不採用時，不得清掉或改變其他層的值。
  - 適用所有讀取生效設定的地方：分類器請求、`auto-mode config`、`auto-mode critique`，以及日後新增的讀取處。在合併設定時排除，不由各讀取處自行判斷。
  - 專案檔與使用者層或 `--settings` 是同一個檔時，視為後者並採用，例如從家目錄啟動（S6）。判定方式同 FR-293-13。
  - 同一個專案檔的其他設定照常生效。`disableAutoMode` 不受本條影響，任何層都能設（REQ-173）。
- FR-067-08（提示，D-191）：專案層或 local 層有 `autoMode` 時，每個檔在 debug log 寫一行，含檔案路徑與可用的來源，不含規則內容。stderr、stdout 與互動畫面都不提示（對標 CC）。

# 非功能需求 (NFR)
- NFR-067-01：`config`、`defaults`、`reset`（含 -y）不得發起網路請求；僅 `critique` 可呼叫模型 API。
- NFR-067-02：`reset` 修改設定檔時必須原子寫入（先寫暫存檔再 rename），失敗時不得損毀既有設定。
- NFR-067-03：`config`／`defaults` 的 JSON 輸出必須可供管線處理（`| jq`），不得混入非 JSON 的日誌行。

# 驗收條件（可測試）
- AC-067-01：使用者未設定任何 autoMode 時，`ommd auto-mode config` 輸出的 JSON 與 `ommd auto-mode defaults` 輸出的規則等價。
- AC-067-02：自訂 allow 規則。
  - 在使用者設定檔寫入 `{"autoMode":{"allow":["Deploy Staging: running ./deploy.sh staging is allowed"]}}`，規則是字串。
  - `ommd auto-mode config` 的 `allow` 恰為 `["Deploy Staging: running ./deploy.sh staging is allowed"]`，整組取代預設 allow。
  - `environment`、`soft_deny`、`hard_deny` 與 `defaults` 輸出相同。
  - 執行 `ommd auto-mode reset -y` 後，`ommd auto-mode config` 完全等同 `ommd auto-mode defaults`。
- AC-067-03：`--label` 前綴比對（D-099）。以下輸出都必須是合法 JSON、恰有四個鍵 `environment`、`allow`、`soft_deny`、`hard_deny`、exit 0。
  - `ommd auto-mode defaults --label organization` 與 `--label "**organization"`：`environment` 恰含 `**Organization**: None configured` 那條（字串原樣保留 `**`），其餘三類為 `[]`。
  - `--label ORGANIZATION`：結果相同（不分大小寫）。
  - `--label "security discussion: read"`：`allow` 恰 1 條，以 `Security Discussion: Reading` 開頭；其餘三類為 `[]`（前綴跨過冒號）。
  - `--label zzz-none`：四類都是 `[]`。
- AC-067-04：`ommd auto-mode reset`（無 -y）在非互動環境下必須拒絕執行並提示需要確認，不得靜默刪除設定。
- AC-067-05：使用者設定檔無 autoMode 區段時執行 `ommd auto-mode reset -y`，退出碼為 0 且設定檔內容不變。
- AC-067-06（FR-067-07）：`.claude/settings.json`、`.claude/settings.local.json`、`./ommd.json` 各放一次四類規則，每類含不同的標記字串；資料夾分別為已信任與未信任：
  - `ommd auto-mode config` 的輸出與 `defaults` 相同，不含任何標記；
  - `ommd auto-mode critique` 表示沒有自訂規則，stub 收到 0 次請求；
  - `--permission-mode auto` 執行一次 Bash：分類器請求不含任何標記（互動、`-p` 各一次）。
- AC-067-07（FR-067-07）：AC-067-06 的專案檔保留，另把規則分別放在使用者層、managed、`--settings`、`OMMD_SETTINGS_FILE`：
  - `config` 含該來源的標記，不含專案檔的標記；
  - `critique` 的請求只含該來源的標記。
  - 分類器請求含該來源的標記：此點由 D-119 完成後驗收。
- AC-067-08（FR-067-07 同一個檔）：HOME 就是工作目錄，規則在 `./.claude/settings.json`：`config` 含該標記。以 `--settings ./ommd.json` 指定專案檔時，同樣含該標記。
- AC-067-09（FR-067-07 範圍）：專案檔同時有 `autoMode`、`permissions.deny` 與 `disableAutoMode: "disable"`：deny 與 `disableAutoMode` 照常生效。
- AC-067-10（FR-067-08）：同 AC-067-06，開 `--debug-file`：每個含 `autoMode` 的專案檔各一行，含路徑，不含標記；stdout、stderr 與互動畫面沒有相關提示。沒有 `autoMode` 時沒有這一行。

# 相依
- REQ-293（FR-293-13 的專案檔判定）。D-191 須先於 D-119 合入，或在同一張 PR 完成：D-119 會把生效的規則送進分類器。
- REQ-002-permission-mode（auto mode 隸屬權限模式；本 REQ 定義其設定的檢視/重置介面）。
- REQ-011-config-layers（使用者/專案/本地三層設定檔的定位與合併順序）。
- 模型呼叫介面（critique 子命令，見 REQ-005/各 provider REQ）。

# 建議里程碑
M2 — 與 permission mode 同里程碑；自動模式的可觀測性（可檢視、可重置）是啟用 auto mode 的前提。

# 開放問題
- auto mode 規則的 JSON schema（environment/allow/soft_deny/hard_deny 各自的欄位定義）目前由 Claude Code 決定；ommd 是否照抄 schema 或另行定義？
  - **已釐清（2026-12-20，CC 2.1.353 實測）：** 四個類別都是規則字串陣列，沒有其他欄位；ommd 對標 CC（D-044 起已是字串）。
- `critique` 的提示詞與評分標準是否需要公開成文件？
- 專案層級（.claude/settings.json）的 autoMode 是否也需要對應的子命令管理，或僅操作 user settings？
  - **已結案（2026-12-23，D-191）：** 專案層與 local 層的 `autoMode` 一律不採用（FR-067-07），不需要子命令管理；`reset` 只操作使用者設定檔。

# 變更紀錄
- 2026-12-23：新增 FR-067-07、FR-067-08、AC-067-06～10 與 CC 2.1.357 來源實測，結案「專案層級的 autoMode」（SA，D-191）。
- 2026-12-20：依 PM 指示改寫（backlog SA-067 列，7c2f330fc；實作缺口 D-099），依 CC 2.1.353 臨時 HOME 實測。
  - FR-067-02／AC-067-03：`--label` 改為對規則字串做不分大小寫的前綴比對；比對前去掉 `**`，前綴可跨過冒號；輸出保留四個鍵，沒命中為 `[]`。
  - AC-067-02：自訂 allow 規則改為字串，並寫明以類別為單位整組取代。
  - FR-067-01 補「以類別為單位整組取代」。
  - 新增黑箱實測節；開放問題第一題標為已釐清。
