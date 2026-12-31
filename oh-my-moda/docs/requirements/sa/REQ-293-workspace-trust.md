# REQ-293：互動模式的資料夾信任

**狀態：** PM 已採用（2026-12-22），自訂值全部核准。
**對應任務：**

| 任務 | 範圍 |
|---|---|
| D-114（High） | FR-293-01～12、FR-293-14、FR-293-16～18；AC-293-01～11、AC-293-13～29 |
| D-117（High） | FR-293-13；AC-293-12。同時實作 REQ-289 的 FR-289-03、AC-289-04 |
| 尚無任務 | FR-293-15，等 `/cd`、`--add-dir` 實作時遵守 |

**前置：** D-114 等 D-113（REQ-292）；D-117 等 D-100（PR #597），兩者同改設定合併。信任清單、判定函式、`--trust-workspace` 與 `OMMD_TRUST_WORKSPACE` 都定義在 REQ-292 FR-292-05～09，本 REQ 不重複定義。

# 功能描述

在未信任的資料夾啟動互動模式時，先詢問使用者是否信任。使用者同意之前，repo 內的任何內容都不能執行命令、放寬權限或影響連線。本 REQ 也規定 `-p` 與背景工作階段的對應行為。

# 現況（實測）

ommd 0.9.0-rc.4，隔離 HOME、假金鑰、本機 stub。

| # | 未信任資料夾的內容 | 結果 |
|---|---|---|
| T1 | 專案 `statusLine` 命令，互動模式 | 啟動時即執行，沒有任何詢問 |
| T2 | 專案 `Stop` hook，`-p` | 執行 |
| T3 | `.git/config` 的 `core.fsmonitor`，`-p` | 執行。原因是 ommd 啟動時會跑 `git status` 等命令（`environment_injection.rs`） |
| T4 | 專案 `permissions.allow: ["Bash(mkdir:*)"]`，`-p` | Bash 命令直接放行；沒有該規則的對照組被擋下 |
| T5 | 專案 `permissions.defaultMode: "bypassPermissions"`，`-p` | Bash 命令直接放行 |
| T6 | 專案 `permissions.prompts: "auto"`，`-p` | Bash 命令直接放行，只印一行警告 |
| T7 | 專案 `permissions.defaultMode: "auto"`，`-p` | 進入 auto 模式並呼叫分類器（stub 的回應無法解析，因此該次被拒） |
| T8 | T2 加 `--setting-sources user` 或 `--safe-mode` | hook 不執行 |

另由原始碼確認：互動與 `-p` 共用同一套設定合併與 hooks 載入，沒有信任檢查；專案 `env` 區段不生效（REQ-292 P6）；`.mcp.json` 的核准可由專案設定檔自己宣告。

# Claude Code 行為（來源）

**官方文件**（2026-12-22 讀取）
- https://code.claude.com/docs/en/permissions 「Project allow rules and workspace trust」「When your local settings file needs trust」「What runs before you trust a folder」
- https://code.claude.com/docs/en/hooks 「Workspace trust」
- https://code.claude.com/docs/en/settings 、 https://code.claude.com/docs/en/settings-reference
- https://code.claude.com/docs/en/changelog

**對話框（CC 2.1.355 實測，隔離設定、假金鑰）**

| 情境 | 結果 |
|---|---|
| 未信任資料夾，即使沒有 `.claude` 或加了 `--dangerously-skip-permissions` | 顯示對話框，早於自訂 API 金鑰的詢問。hooks 與 `statusLine` 都未執行 |
| 選 No | 印出未啟動的原因，結束碼 1，不記錄 |
| 按 Esc | 同樣的文字，結束碼 0，不記錄 |
| 選 Yes | 記錄信任，下次不再詢問 |
| 家目錄 | 多一行說明「Yes 只在本次有效」，不記錄，下次再問 |
| 已信任上層（非 git），子資料夾沒有權限設定 | 不顯示 |
| 已信任上層（非 git），子資料夾有 `allow` 或 `additionalDirectories` | 顯示第二種對話框；選 No 會繼續啟動，hooks 與 `statusLine` 照常執行 |
| 已信任上層，其下的巢狀 git repo | 顯示完整對話框 |
| 已信任 repo 的子目錄與 worktree | 不顯示 |
| `-p`，未信任 | 不顯示；hook 執行；`allow` 與 `additionalDirectories` 被忽略，stderr 各印一行警告；結束碼 0 |

對話框文字：

```
Trust this folder?
/path/to/folder
Files here can run code without asking. Learn more: https://code.claude.com/docs/en/permissions
❯ No, exit
  Yes, I trust this folder
enter to confirm · esc to cancel
```

**對話框內容已改版：** changelog 2026-12-18 的條目把啟動時的對話框改為「只顯示資料夾或 repo、一則警告與文件連結」，取代原本的規則、hooks 與設定檔清單。實測相符。REQ-117 的啟動列檔需求依據較早的 2.1.329／2.1.330，見「與 REQ-117 的分工」。

**未驗證：** `/cd`、`--add-dir` 與背景工作階段的對話框只讀過文件，沒有實測。對話框中按 Ctrl+C 的行為也未測。

# 名詞

- **信任單位**：git repo 內為 repo 根目錄；worktree 為主 checkout 的根目錄；不在 repo 內則為啟動目錄。
- **受信任**：依 REQ-292 FR-292-05 判定，包含經由上層目錄取得的信任。
- **確切受信任**：清單中有一行等於信任單位；或位於信任單位之內，且等於工作目錄或其上層。單次信任（FR-292-06）也算確切受信任。
- **專案層**：依 REQ-292 的定義，含 `.claude/settings.local.json`。`--settings` 與 `OMMD_SETTINGS_FILE` 指定的檔算使用者層，即使位於 repo 內；FR-293-13 與 C 節都適用。

# 功能需求（FR）

## A. 何時詢問

- **FR-293-01 顯示條件**：啟動互動模式，且資料夾未受信任時，顯示完整對話框。
  - 資料夾沒有任何設定檔時也要顯示。
  - `bypassPermissions` 模式與 `--dangerously-skip-permissions` 不能略過。
  - `--safe-mode` 也要顯示（ommd 自訂），因為 git 命令仍會執行。
  - `--continue`、`--resume`、`--worktree`、`--tmux` 進入互動模式時相同。`--worktree` 須在建立 worktree 之前詢問。
- **FR-293-02 順序**：對話框必須早於專案設定生效、MCP 核准詢問、任何 git 命令、任何子程序與任何模型請求。判定過程只讀檔案。
  - **純命令列參數錯誤早於信任判定**，維持現有訊息與結束碼 2。例：沒有 `-p` 卻給 `--max-turns`。`--output-format` 在互動模式靜默忽略（REQ-031 FR-031-07），不是參數錯誤，照一般情況做信任判定。
  - 條件是該檢查只看命令列，不讀專案檔，也不執行 git 或子程序。需要讀設定、讀工作階段或發請求的檢查（例：`--model` 驗證），仍在信任判定之後。
- **FR-293-03 不詢問的情況**：判斷原則是「是否讓專案內容生效」，只載入設定不算。
  - `-p` 不詢問（FR-293-10）。
  - 子命令不詢問，包括 `setup-token` 與 `import`。例外是 `attach`、`respawn`（FR-293-16、17）與 `ultrareview`（REQ-060、FR-292-09）。前面加了 `--bg` 的子命令依 FR-293-14 判定（CC 實測相同）。
  - 不詢問的子命令適用 C 節「`-p`，未信任」一欄與 FR-293-10、FR-293-11。這包括會執行 agent 的 `agent-prompt`、`forward-subagent`、`subagent`，以及會連線 MCP 伺服器的 `mcp list`。
  - `--device-code-flow`、`--remote-control-client`、`--list-models` 不詢問。endpoint 與金鑰仍受 REQ-292 限制。
  - 已用 `--trust-workspace` 或 `OMMD_TRUST_WORKSPACE=1` 表示單次信任。
- **FR-293-04 無法詢問**：不是 `-p`，但 stdin 或 stdout 不是終端機，且資料夾未受信任時，不得當作同意，也不得等待輸入。stderr 印出原因並以結束碼 1 結束（ommd 自訂）：
  ```
  Error: this folder is not trusted: <資料夾>
  Run ommd in a terminal there once and choose Yes, or add --trust-workspace for this run.
  ```

## B. 對話框

- **FR-293-05 完整對話框**：文字與選項比照上節，`Learn more` 改為 ommd 自己的文件位置。
  - 顯示的路徑是信任單位，不是啟動目錄；路徑中的控制字元須跳脫。
  - 預設停在 `No, exit`。↑／↓ 移動但不循環，Enter 確認，Esc 取消。
  - 顯示前先清掉終端機已緩衝的輸入，避免先前按下的鍵被當成回答（ommd 自訂）。
  - 終端機高度不足以顯示路徑與兩個選項時，不接受 Yes，並提示放大視窗。
- **FR-293-06 選 Yes**：把信任單位寫入信任清單（FR-292-08），接著正常啟動。寫入失敗時，本次仍視為信任，並印一行警告。
- **FR-293-07 選 No 或 Esc**：不記錄，印出下列文字後結束。選 No 結束碼 1，Esc 與 Ctrl+C 結束碼 0。
  ```
  ommd didn't start because this folder isn't trusted.
  Run ommd again and choose Yes, or run it in another folder.
  ```
- **FR-293-08 家目錄**：信任單位是家目錄時，加一行 `This is your home folder, so Yes lasts for this session only.`。選 Yes 只在本次有效，不寫入清單。
- **FR-293-09 只信任上層**：資料夾受信任但不是「確切受信任」，且專案層有非空的 `permissions.allow` 時，顯示第二種對話框：
  - 說明文字：`An earlier Yes doesn't cover it. Yes lets it pre-approve tools.`
  - 選項：`No, continue without its permissions`（預設）與 `Yes, I trust this folder`。
  - 選 Yes 同 FR-293-06。選 No 則繼續啟動，忽略專案層的 `allow` 規則，其他項目照常生效；不記錄，下次再問（ommd 自訂）。Esc 結束程式，結束碼 0。
  - 專案層的 `additionalDirectories` 不觸發此對話框，因為 REQ-172 規定一律不採用。

## C. 各項目的生效條件

「等待信任」指完整對話框選 Yes 之前不得生效。

| 項目 | 互動，未信任 | 互動，只信任上層 | `-p`，未信任 |
|---|---|---|---|
| settings 檔的 hooks，**包含使用者自己的** | 等待信任 | 生效 | 生效 |
| `statusLine` 命令，**包含使用者自己的** | 等待信任 | 生效 | 不適用 |
| 專案技能的 hooks、`allowed-tools` | 等待信任 | 生效 | 生效 |
| 專案 `permissions.allow` | 等待信任 | 確切受信任才生效 | 不生效，印警告 |
| 專案 `permissions.deny`、`ask` | 立即生效 | 生效 | 生效 |
| 專案 `additionalDirectories` | 一律不採用（REQ-172） | 同左 | 同左 |
| 專案 `env` 區段（目前不支援） | 等待信任 | 生效 | 生效，但 endpoint 與金鑰變數依 REQ-292 |
| 專案 `apiKeyHelper` | 一律不執行（REQ-181 FR-181-07） | 同左 | 同左 |
| 專案 endpoint 搭配使用者金鑰 | 等待信任 | 生效 | 拒絕（REQ-292） |
| 專案設定檔對 `.mcp.json` 的核准 | 一律不採用；信任後逐一詢問 | 一律不採用，逐一詢問；確切受信任也相同 | 一律不採用，伺服器略過並印通知（D-052）；已受信任也相同 |
| 專案設定檔的 `disabledMcpjsonServers` | 立即生效 | 生效 | 生效 |
| 專案 subagent 的 hooks 與內嵌 `mcpServers`、`extraKnownMarketplaces`、`headersHelper` | 等待信任 | 確切受信任才生效 | 不生效 |
| 在資料夾內執行 git | 等待信任 | 可執行 | 只能以 FR-293-11 的方式執行 |

- 表中 ommd 尚未支援的項目，在日後實作時必須遵守，本 REQ 不要求先實作。
- **`.mcp.json` 的核准規則（D-137；PM 2026-12-23 裁決為永久規則）：** 先信任資料夾，再逐一核准伺服器。信任資料夾不等於核准其中的伺服器。
  - 專案層（`ommd.*`、`.claude/settings.json`、`.claude/settings.local.json`）只能拒絕、不能核准，不論資料夾是否受信任。其中的 `enableAllProjectMcpServers` 與 `enabledMcpjsonServers` 一律忽略，並在 stderr 印一行說明。
  - 核准只來自使用者或管理者：互動時的回答（存在 `~/.ommd.json` 的 `projects.<cwd>`）、使用者層設定、`--settings` 與 managed 設定。

- **FR-293-10 `-p`**：不顯示對話框，也不因未信任而失敗（REQ-292 的 endpoint 規則除外）。被忽略的 `allow` 規則，每個設定檔在 stderr 印一行：
  ```
  Ignoring <n> permissions.allow entries from <相對路徑>: this folder is not trusted. Run ommd in a terminal here once and choose Yes, or add --trust-workspace.
  ```
  - `n` 為 1 時用 `entry`。stdout 不受影響。
  - 警告不印規則內容。
  - 資料夾不是「確切受信任」就適用，即使上層已受信任。
- **FR-293-11 未信任時的 git**：`-p` 在未信任資料夾由 ommd 自行執行的 git 命令，不得因 repo 的設定而執行程式（ommd 自訂）。至少包括：
  - 以 `-c core.fsmonitor=false` 與 `-c core.hooksPath=/dev/null` 覆寫。
  - repo 設定含 `filter.*` 時略過 `git status`，把工作區狀態視為未知。
  - 無法確認安全的 git 命令一律略過，不影響啟動。
  - 模型透過 Bash 執行的 git 不在此限，仍受權限規則管制。
- **FR-293-12 `.claude/settings.local.json`**：一律算專案層，`allow` 規則同樣需要信任，不採用官方「未被 git 追蹤就免信任」的例外（ommd 自訂，理由同 REQ-292）。
- **FR-293-13 專案層不得放寬權限模式**：專案層的 `permissions.defaultMode`（與舊鍵 `permissions.mode`）為 `bypassPermissions` 或 `auto`，或 `permissions.prompts` 為 `auto` 時，一律忽略並印一行警告，**即使資料夾已受信任**。
  - 忽略後改用較低優先層的值。使用者設定、managed 與命令列旗標不受影響。
  - 官方 https://code.claude.com/docs/en/settings ：`auto` 與 `bypassPermissions` 不從專案或本機設定生效。`permissions.prompts` 是 ommd 自有的鍵，效果相同，因此一併納入（ommd 自訂）。

## D. 其他入口

- **FR-293-14 背景工作階段**：`--background` 在建立背景行程之前判定。有終端機時顯示對話框；沒有終端機時依 FR-293-04 報錯，不建立工作階段。
  - **信任紀錄**：啟動時的判定結果寫入使用者目錄的工作階段紀錄，並綁定當時資料夾的實際路徑。結果分為「確切受信任」（含單次信任與家目錄的單次 Yes）、「只信任上層」、「未信任」。
  - 背景行程以紀錄為準，不再詢問。內部環境變數只能傳遞紀錄的識別碼，不能直接表示已信任，也不得傳給 Bash、hook 與其他子程序。
  - 沒有終端機且只信任上層時，照常啟動，忽略專案 `allow` 並印 FR-293-10 的警告。
  - 紀錄缺少信任欄位（升級前建立）時視為未信任。
  - **過渡規則：** `--background` 加 `-p` 依 FR-293-10，不詢問也不失敗，有沒有終端機都一樣；紀錄為「未信任」時專案 `allow` 不生效。D-118 完成後此組合改為報錯（REQ-036），本規則失效。
- **FR-293-15 `/cd` 與 `--add-dir`**：ommd 目前都沒有。日後實作時，切換或加入未信任的資料夾須先詢問；拒絕則留在原資料夾或不加入該資料夾。
- **FR-293-16 `attach`**：判定在顯示背景輸出之前完成。
  - 紀錄為「確切受信任」，且資料夾實際路徑與紀錄相同 → 不詢問。
  - 紀錄為「只信任上層」且路徑相同 → 不詢問，專案 `allow` 維持不生效。
  - 其他情況（未信任、路徑不同、原資料夾已不存在而改用目前資料夾）→ 對即將使用的資料夾重新判定，依 FR-293-01 詢問；沒有終端機依 FR-293-04 報錯。
  - 選 Yes 後更新紀錄：信任結果改為「確切受信任」，資料夾實際路徑改為這次詢問的資料夾。兩者必須一起更新，否則舊路徑會在沒有詢問過的情況下變成受信任。
  - 更新只影響之後的 `attach` 與 `respawn`。執行中的背景行程維持啟動時的判定，不得中途變成已信任。
  - 選 No、Esc 或報錯時，不影響背景工作階段的行程、輸出與紀錄。
- **FR-293-17 `respawn`**：依同一份紀錄判定，規則同 FR-293-16；重啟後的背景行程沿用紀錄。
  - 忽略專案 `allow` 時，FR-293-10 的警告由 `respawn` 命令本身印在 stderr，因為背景行程的 stderr 導向 `/dev/null`，使用者看不到。
  - 判定必須在終止舊行程**之前**完成。未取得信任時，舊行程繼續執行。
  - 原命令含 `-p` 者依 FR-293-10，不詢問。D-118 完成後改依 REQ-036 FR-036-08。
  - `--all`：需要詢問的工作階段逐一詢問。未取得信任者略過並印出原因，其餘照常重啟；有任何一個略過時，結束碼 1。現行程式遇到第一個錯誤就結束，須改為繼續處理其餘工作階段。
- **FR-293-18 `--remote-control` 伺服器**：會以專案設定建立 agent，因此依 FR-293-01 詢問，沒有終端機依 FR-293-04 報錯。判定須在開始監聽連接埠之前完成。與 CC 的 `claude remote-control` 相同。

# 與 REQ-117 的分工

- REQ-117 已由本 REQ 取代（PM 2026-12-22），SA-126 改為 Superseded。
- FR-117-05（拒絕時說明原因）與 FR-117-07（信任前不執行 hook）由 FR-293-07 與 C 節涵蓋，不需另外實作。
- REQ-117 開放問題中的 `-p` 行為，答案在 FR-293-10。
- 啟動時列出設定檔與 hooks 位置（FR-117-01～03）已被 CC 新版移除，取消；只為該清單而設的 FR-117-06、FR-117-08 一併取消。
- `/cd` 的列名（FR-117-04）併入日後的 `/cd` 需求。

# 非功能需求

- NFR-293-01：判定與對話框不得發出網路請求。
- NFR-293-02：已受信任的資料夾，判定增加的啟動時間小於 20 ms。
- NFR-293-03：信任清單讀取失敗時視為未信任。
- NFR-293-04：hooks、`statusLine`、MCP 與 git 都查同一個判定結果，各模組不得自行讀取信任清單。

# 剩餘風險

- `-p` 在未信任資料夾仍會執行專案 hooks，與 CC 相同。hook 可以讀取憑證庫檔案，本 REQ 不阻擋。在不可信的 repo 執行 `-p` 時，使用者應加 `--setting-sources user` 或 `--safe-mode`；使用文件須寫明。

# 驗收條件（AC）

**測試方式：** 隔離 HOME、假金鑰、本機 stub，互動模式用 pty。「標記檔」指命令執行後才會建立的檔案。先在已信任的資料夾確認標記檔會出現，再驗未信任時不存在。

- AC-293-01：空的未信任資料夾啟動互動模式 → 顯示對話框，預設為 No；加上 `--dangerously-skip-permissions` 或 `--safe-mode` 結果相同。
- AC-293-02：未信任資料夾設有專案 hook、專案 `statusLine` 與 `core.fsmonitor`，使用者設定另有 hook 與 `statusLine`，各寫不同標記檔。停在對話框 5 秒 → 標記檔都不存在，stub 收到 0 個請求。
- AC-293-03：承上，選 No → 結束碼 1；Esc → 結束碼 0。兩者都印出 FR-293-07 的文字，標記檔都不存在，信任清單未變更。
- AC-293-04：承上，選 Yes → `statusLine` 標記檔出現，清單多一行信任單位；再次啟動不詢問。
- AC-293-05：在 repo 子目錄啟動 → 對話框顯示 repo 根目錄；選 Yes 後，從根目錄、其他子目錄與真實 worktree 啟動都不再詢問。
- AC-293-06：已信任 `W`：`W/plain` 不詢問；`W/repo`（含 `.git`）顯示完整對話框。
- AC-293-07：已信任 `W`，`W/sub`（非 repo）的專案設定有 `allow` 與 `statusLine` → 顯示第二種對話框。選 No 後正常啟動，`statusLine` 執行，符合該 `allow` 規則的工具仍需核准；選 Yes 後不需核准。
- AC-293-08：在家目錄啟動並選 Yes → 正常啟動，清單未變更，下次再問。
- AC-293-09：`-p` 於未信任資料夾，專案 `allow` 為 `Bash(mkdir:*)` → 不詢問；模型要求的 `mkdir` 未執行；stderr 有一行 FR-293-10 警告且不含規則內容；stdout 不含警告。加 `--trust-workspace` → `mkdir` 執行，沒有警告。
- AC-293-10：`-p` 於未信任資料夾，專案 `Stop` hook → 執行。專案 `deny` 規則 → 生效；互動模式信任後也生效。
- AC-293-11：`-p` 於未信任資料夾，`core.fsmonitor` 與 `filter.x.clean` 各寫標記檔（filter 已由 `.gitattributes` 套用到有修改的檔案）→ 標記檔都不存在，`-p` 正常完成。
- AC-293-12：專案 `defaultMode` 為 `bypassPermissions`、`auto`，以及 `prompts: auto` → 未信任與已信任都不生效，並有警告。同樣的值寫在使用者設定 → 生效。
- AC-293-13：`allow` 只寫在未被 git 追蹤的 `.claude/settings.local.json` → 結果同 AC-293-09。
- AC-293-14：`ommd </dev/null` 於未信任資料夾 → 5 秒內以結束碼 1 結束，stderr 為 FR-293-04 的文字。
- AC-293-15：`ommd --background` 於未信任資料夾且沒有終端機 → 結束碼 1，沒有新的背景工作階段與行程。
- AC-293-16：`--worktree` 於未信任 repo 選 No → 沒有建立 worktree 與分支。
- AC-293-17：專案設定含 `enableAllProjectMcpServers: true`，`.mcp.json` 伺服器命令寫標記檔 → 未信任的互動模式停在對話框時不存在；`-p` 未信任時也不存在。
  - 資料夾已受信任，`enableAllProjectMcpServers: true` 分別寫在 `.claude/settings.json`、`.claude/settings.local.json`、`ommd.json` → 互動模式仍逐一詢問，回答前標記檔不存在；`-p` 略過該伺服器並在 stderr 印通知，標記檔不存在。
  - 同一設定改寫在使用者層 → 不詢問，標記檔存在。
- AC-293-18：顯示對話框前先送出 `↓` 與 Enter → 不得視為同意。在 No 按 ↑ 再按 Enter → 視為 No。
- AC-293-19：資料夾名稱含 ESC 控制序列 → 對話框顯示跳脫後的文字。
- AC-293-20：未信任資料夾，pty 內執行沒有 `-p` 的 `ommd --max-turns 1 hi` → 結束碼 2、現有訊息，不出現對話框。對照：`ommd --output-format stream-json hi` → 旗標被忽略，出現信任對話框（FR-031-07）。
- AC-293-21：以 `--trust-workspace --background "hi"` 啟動，信任清單沒有該資料夾；結束後在 pty 執行 `attach` → 不詢問，進入互動畫面。
- AC-293-22：未信任資料夾以 `--background -p hi` 啟動（D-118 完成前），或把紀錄的信任欄位移除 → 在 pty 執行 `attach` 會詢問。
  - 選 No：結束碼 1，背景行程仍在執行，紀錄不變，專案 `statusLine` 標記檔不存在。
  - 選 Yes：進入互動畫面，再次 `attach` 不詢問。背景行程若仍在執行，專案 `allow` 對它仍不生效。
  - `attach </dev/null`：結束碼 1，stderr 為 FR-293-04 的文字。
- AC-293-23：以受信任啟動後，把紀錄中的資料夾改名並從另一個未信任資料夾執行 `attach` → 詢問目前的資料夾。選 Yes 後，紀錄的路徑為目前資料夾；把原資料夾改回原名，紀錄也不會再指向它。
- AC-293-24：紀錄為未信任且不含 `-p`，背景行程執行中，`respawn <id> </dev/null` → 結束碼 1，舊行程的 pid 仍存在。紀錄為受信任 → 重啟成功，不詢問。
- AC-293-25：`respawn --all </dev/null`，一個受信任、一個未信任 → 不論排列順序，前者重啟，後者略過且行程不變，結束碼 1。
  - 紀錄為「只信任上層」且專案有 `allow` 規則 → `respawn` 成功，警告出現在 `respawn` 命令的 stderr。
- AC-293-26：已設定授權金鑰，未信任資料夾執行 `--remote-control`：沒有終端機 → 結束碼 1，連接埠未監聽；pty 內 → 顯示對話框，選 Yes 後才開始監聽。
- AC-293-27：未信任資料夾，專案 `allow` 為 `Bash(mkdir:*)`，執行 `agent-prompt` 使模型要求 `mkdir` → 不詢問，`mkdir` 未執行，stderr 有 FR-293-10 警告。加 `--trust-workspace` → `mkdir` 執行。
- AC-293-28：未信任資料夾，pty 內執行 `import --dry-run`、`setup-token`、`doctor`、`--list-models` → 都不出現對話框。
- AC-293-29：repo 內的檔案設 `defaultMode: "acceptEdits"`、`allow` 規則，以 `--settings` 或 `OMMD_SETTINGS_FILE` 指定，未信任資料夾執行 `-p` → 兩者都生效，沒有警告。同一個檔設 `bypassPermissions` 也生效。

# 相容性

- 升級後，所有既有資料夾都會在第一次啟動互動模式時詢問一次。
- `-p` 與 CI：專案檔的 `allow` 規則在信任前不再生效。CI 須設 `OMMD_TRUST_WORKSPACE=1` 或加 `--trust-workspace`。
- 以管線餵輸入而未加 `-p` 的腳本與測試，須加 `--trust-workspace` 或設環境變數。
- 以上三項與 FR-293-13 都須寫入 changelog。

# ommd 自訂值（第 1～7 項 PM 2026-12-22 核准，第 8 項 2026-12-23 裁決）

1. 沒有終端機且不是 `-p` 時，報錯並以結束碼 1 結束。
2. `--safe-mode` 也詢問。
3. 對話框顯示前清掉已緩衝的輸入。
4. 第二種對話框選 No 時不記錄，下次再問。
5. `.claude/settings.local.json` 的 `allow` 一律需要信任。
6. `-p` 在未信任資料夾執行 git 時，停用 repo 可指定的程式。
7. 專案層的 `permissions.prompts: auto` 比照 `bypassPermissions` 忽略。
8. 專案層永久不能核准 `.mcp.json` 伺服器，已受信任的資料夾也一樣（PM 2026-12-23 裁決）。CC 在信任後會採用專案檔的核准。不採用的理由是安全：
   - 信任對話框不會列出將啟動的伺服器命令，使用者選 Yes 時不知道會執行什麼。
   - CC 以「未被 git 追蹤」判斷 `settings.local.json` 是否為使用者自己的檔案。以壓縮檔散布的專案沒有追蹤資訊，可以繞過這項判斷。
   - 代價是每個伺服器要由使用者核准一次。

# 補充值（PM 2026-12-22 全部核准）

1. 紀錄為「只信任上層」時，attach 與 respawn 不再詢問，專案 `allow` 維持不生效；沒有終端機時照常啟動並印警告。
2. `attach` 選 Yes 後，信任結果與資料夾路徑一起更新，不影響執行中的背景行程。
3. `respawn` 的判定排在終止舊行程之前。現行程式先終止再重啟，若不調整，選 No 會丟失執行中的工作。
4. `respawn --all` 遇到未取得信任者略過，結束碼 1。

# 已裁決（PM 2026-12-22）

1. FR-293-13 另立 D-117（High）先做，從 SA-307 抽出。與 REQ-289 原文不一致之處以本 REQ 為準：印一行警告，並改用較低優先層的值，都沒有才是 `default`。
2. REQ-117 的 FR-117-01～03、06、08 取消。
3. 邊界情況 5 點（`--settings` 層級、背景工作階段與 attach、參數錯誤順序、特殊模式、子命令）已寫入 FR-293-02、03、13、14、16～18。裁決全文在 handoff/D-114-D-117-clarify-pm.md。

# 建議里程碑

v0.11.0，在 D-113 之後。FR-293-13（D-117）不等 D-113，可先做。

# 變更紀錄

- 2026-12-22 初版（SA，D-114）。
- 2026-12-22 PM 採用；補上任務對應與裁決，自訂值改為已核准。FR／AC 內容不變。
- 2026-12-22 依 PM 對邊界情況的 5 點裁決修訂：改寫 FR-293-02、03、14，新增 FR-293-16～18 與 AC-293-20～29。
- 2026-12-22 依 PM 對補充值的裁決，補 FR-293-16、FR-293-17 與 AC-293-22、AC-293-23、AC-293-25；補充值改為已核准。
- 2026-12-22 FR-293-03 註明 `--bg` 加子命令依 FR-293-14 判定（配合 REQ-036 FR-036-10）。
- 2026-12-22 C 節註明 D-114 完成前 `.mcp.json` 核准的過渡規則（D-137，PM c65bd5b20）。
- 2026-12-23 依 PM 裁決，D-137 的規則改為永久規則：C 節表格與說明、AC-293-17、自訂值第 8 項。實作不變。

> 2026-12-31（sa）：`--output-format` 改依 REQ-031 FR-031-07（SA-031，PR #1018），修訂 FR-293-02 舉例與 AC-293-20。
