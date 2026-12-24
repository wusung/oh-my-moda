# REQ-334：外掛的設定值（`userConfig`、`pluginConfigs`）

**狀態：** 已採用（PM 2026-12-24，37f7cf48f）。**任務：** SA-387（第 1 批）、SA-388（第 2 批）、SA-389（第 3 批）。
**來源：** https://code.claude.com/docs/en/plugins/manifest-reference#user-configuration 、components、cli-reference（`plugin configure`）、settings-reference 的 `pluginConfigs` （2026-12-24 擷取）。實測：CC 2.1.358、ommd main（2026-12-24 14:34 建置），隔離 HOME、本機 marketplace 與 stub、假值。
**相關：** REQ-063、REQ-311（FR-311-10 由本 REQ 取代）、REQ-333（MCP）、REQ-221（憑證庫）、REQ-299、REQ-286（選單）。

# 功能描述
外掛可宣告需要使用者填寫的設定，例如服務網址與 token。使用者以命令或對話框填寫，ommd 保存後提供給外掛的 MCP 伺服器、hook 與技能。敏感值存進憑證庫，不寫入設定檔，也不送給模型。

# 使用者故事
- 我安裝外掛時用 `--config` 帶入網址與 token，之後不必再改設定檔。
- 我填的 token 不會出現在模型的對話、`mcp list` 或設定檔中。

# 現況與 Claude Code 行為
輸出在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/patrol-1224c/out/`：`p1.txt`、`p4.txt`（代換）、`p3.txt`（安裝、保存、驗證）、`p5.txt`（ommd）；測試程式為上一層的同名檔案。

**ommd：** `plugin install --config` 為不認得的參數，exit 2；`plugin configure` 回覆尚未支援，exit 1。`plugin validate` 只檢查 `userConfig` 是物件。技能中的 `${user_config.*}` 原樣送給模型。

**欄位：** `type`（`string`、`number`、`boolean`、`directory`、`file`）、`title`、`description` 必填；`required`、`default`、`options`、`multiple`、`sensitive`、`min`、`max` 選填。鍵由字母、數字、底線組成，不以數字開頭。未知欄位、無效的 `type`、缺少必填欄位、`default` 不在 `options` 中 → `plugin validate` exit 1；`type` 無效的外掛整個不載入。

**保存：**

| # | 操作 | 結果 |
|---|---|---|
| S1 | `plugin install demo@m --config endpoint=EP=1 --config token=…` | 以第一個 `=` 分隔。一般值寫入使用者 `settings.json` 的 `pluginConfigs["demo@m"].options`，數字與布林轉型；敏感值寫入 `~/.claude/.credentials.json`（0600） |
| S2 | `--config` 的鍵未宣告、超出範圍、型別不符、不在 `options`、沒有 `=` | **外掛照常安裝，exit 0**，警告 `Installed, but --config not applied: …`；設定沒有保存 |
| S3 | 有未設定的選項 | 安裝成功，印 `7 userConfig options not yet set (1 required) — run /plugin configure …` |
| S4 | `plugin configure demo@m` | 逐項列出 `required`／`optional`、`sensitive`、`set`／`not set`，不顯示值 |
| S5 | `plugin configure demo@m --values-stdin` | 讀取值都是字串的 JSON 物件；沒寫到的選項保留原值；未宣告、無效、必填為空 → 不保存，exit 1 |
| S6 | `plugin configure --json` | `schema`、`inputs`、`choices`、`configured`、`unconfigured` |
| S7 | `plugin uninstall` | 一般值與敏感值都刪除 |
| S8 | 專案的 `settings.json`、`settings.local.json` 有 `pluginConfigs` | 忽略；使用者設定與 `--settings` 有效 |

**使用：**

| # | 位置 | 結果 |
|---|---|---|
| U1 | MCP 的 `args`、`env` | 代換，包含敏感值；清單以逗號相接 |
| U2 | MCP 引用選填但未設定的選項 | 有預設值時用預設值，否則為空字串；伺服器照常啟動 |
| U3 | MCP 引用必填但未設定的選項，或未宣告的選項 | 該伺服器不啟動，其他照常 |
| U4 | hook 的 `args` 寫法 | 代換，包含敏感值；值含空白時仍是一個參數 |
| U5 | hook 的 `args` 引用未設定的選項，**包含有預設值的** | 該 hook 不執行 |
| U6 | hook 的 shell 寫法引用 `${user_config.*}` | 該 hook 不執行，不論有沒有值 |
| U7 | hook 的環境 | 已保存的選項（含敏感值）為 `CLAUDE_PLUGIN_OPTION_<大寫鍵>`；只有預設值的不提供 |
| U8 | 技能內文 | 一般值與預設值代換；敏感值換成 `[sensitive option 'token' not available in skill content]`；未設定與未宣告的保留原文 |
| U9 | 代理內文 | 一般值與敏感值同 U8 |
| U10 | Bash 工具的環境 | 沒有任何 `CLAUDE_PLUGIN_OPTION_*` |
| U11 | `claude mcp list` | **直接顯示代換後的 token** |

外掛命令內文引用沒有 `userConfig` 宣告的選項時保留原文；有宣告的情況未測。

# 功能需求（FR）
## 宣告
- **FR-334-01 驗證：** 依「欄位」一節。`options` 只用於不是 `multiple`、不是 `sensitive` 的 `string`，每項 1～64 字元。`plugin validate` 指出 `userConfig.<鍵>.<欄位>`；引用未宣告的選項為錯誤。載入時違反規則的外掛不載入，並說明原因。

## 填寫
- **FR-334-02 `plugin install --config <鍵>=<值>`：** 可重複，依 S1～S3。任一項無效時全部不保存。
- **FR-334-03 `plugin configure <外掛>@<市集>`：** 依 S4～S6。不存在的外掛 exit 1。任何輸出（含 `--json`、錯誤訊息、debug log）都不得含敏感值。
- **FR-334-04 對話框：** `/plugin configure`、`/plugin install` 後有必填且沒有預設值的選項、在 `/plugin` 啟用而有未設定的選項時開啟。顯示 `title` 與 `description`；敏感值輸入時遮蔽，已有值時只顯示「已設定」。取消時不保存，外掛維持已安裝。
- **FR-334-05 命令列的敏感值（ommd 自訂）：** `--config` 用於敏感選項時照常保存，但警告值會留在 shell 歷史與行程清單，並建議 `--values-stdin`。

## 保存
- **FR-334-06 一般值：** 使用者 `settings.json` 的 `pluginConfigs["<外掛>@<市集>"].options`，格式與 CC 相同；`--plugin-dir` 的外掛為 `<外掛>@inline`。寫入時保留檔案中的其他內容。
- **FR-334-07 敏感值：** 存入 REQ-221 的憑證庫，以外掛完整識別碼區分，權限依 NFR-221-02。寫入失敗時回報錯誤，**不得改存到設定檔**。
- **FR-334-08 來源：** 只讀使用者、`--settings`、managed，依既有優先序；專案與 local 的忽略並警告一次（S8）。設定檔中出現敏感選項的值時照常使用（與 CC 相同），並警告改用 `plugin configure`。
- **FR-334-09 移除：** 依 S7。更新外掛時保留；新版不再宣告的選項不提供給外掛。
- **FR-334-10 改為敏感：** 新版把一般選項改為 `sensitive` 時，下次載入把值移入憑證庫並從設定檔刪除。

## 使用
- **FR-334-11 MCP：** 依 U1～U3，適用 `command`、`args`、`env`、`url`、`headers`。代換後的值不再展開 `${VAR}`。`headersHelper` 引用時該伺服器不啟動，並說明原因。
- **FR-334-12 hook：** 依 U4、U6、U7，取代 REQ-311 FR-311-10。hook 引用的選項沒有值時依 REQ-311 的「失敗」處理並說明，不得無聲略過。
- **FR-334-13 預設值（ommd 自訂，安全例外，OQ-1）：** 所有位置一致：沒有保存的值時使用 `default`，包含 hook 的 `args` 與 `CLAUDE_PLUGIN_OPTION_*`。
- **FR-334-14 內文：** 技能、命令、代理依 U8，敏感值一律不代換。
- **FR-334-15 不外洩：** 敏感值不得出現在模型請求、transcript、`--debug`、錯誤訊息、`mcp list`、`mcp get`、`plugin details`。`mcp list` 顯示設定原文（REQ-299 FR-299-08，與 U11 不同）。Bash 與其他外掛的行程都收不到（U10）。
- **FR-334-16 生效：** 保存後的新會話生效，並印出這項說明。

# 非功能需求（NFR）
- NFR-334-01：代換函式只有一份，由 MCP、hook 與內文共用；輸入為範本與值，可單元測試。
- NFR-334-02：`title`、`description` 與選項顯示前移除控制字元。
- NFR-334-03：讀取設定不得執行任何命令或連線。

# 驗收條件（AC）
**環境：** 隔離 HOME、本機 marketplace、stub、記錄參數與環境的 MCP 伺服器；敏感值用假字串 `TKSECRET`。

- AC-334-01（FR-01）：欄位一節的每種錯誤各一次 → `plugin validate` exit 1 並指出欄位；`type` 無效的外掛無法載入。
- AC-334-02（FR-02、06、07）：S1 → 設定檔的內容與型別相同，不含 `TKSECRET`；憑證檔權限 0600。
- AC-334-03（FR-02）：S2 五種各一次 → exit 0、外掛已安裝、有警告、設定檔沒有 `pluginConfigs`。一項有效加一項無效 → 兩項都沒有保存。
- AC-334-04（FR-03）：S4～S6 → 狀態、結束碼相同；連續兩次 `--values-stdin` 各設一項 → 兩項都保留。
- AC-334-05（FR-04）：互動安裝含必填選項的外掛 → 出現對話框，輸入 token 時畫面沒有明文；Esc → 沒有保存，外掛在清單中。
- AC-334-06（FR-08）：S8 三種來源 → 參數為使用者或 `--settings` 的值，專案的值沒有出現。
- AC-334-07（FR-09）：S7 → 設定檔與憑證庫都沒有該外掛的值，其他外掛的保留。
- AC-334-08（FR-11）：U1～U3 → 參數與啟動紀錄相同。值為 `${HOME}`、`$(id)`、`a b` → 原樣成為一個參數。
- AC-334-09（FR-12、13）：U4、U6、U7 → 結果相同。只有預設值的選項用在 hook 的 `args` 與環境 → 收到預設值。必填未設定的 `PreToolUse` 把關 hook → 依 REQ-311 的失敗規則處理，stderr 有說明。
- AC-334-10（FR-14）：U8、U9 → 請求中的內文相同。
- AC-334-11（FR-15）：設定 token 後執行會話、`mcp list`、`mcp get`、`plugin details`、`plugin configure --json`、`--debug` → 除憑證庫外，stub 收到的請求、所有輸出與隔離 HOME 內的檔案都找不到 `TKSECRET`。Bash 執行 `env` 也沒有。
- AC-334-12（FR-07）：憑證庫不可寫入 → exit 1，設定檔不含 `TKSECRET`。
- AC-334-13（FR-10）：新版把 `endpoint` 改為敏感 → 啟動後值在憑證庫，不在設定檔。

# 已裁決（PM 2026-12-24，照建議）
| 編號 | 問題 | 裁決 |
|---|---|---|
| OQ-1 | 只有預設值的選項，CC 在 MCP 與技能會使用，在 hook 卻視為未設定（U5、U7）。是否照做？ | 不照做，採 FR-334-13。文件對 `default` 的定義是「使用者沒有提供時使用」，而 CC 的結果會讓 hook 無聲失效 |
| OQ-2 | `--config` 無效時 exit 0（S2）是否照 CC | 是。外掛確實已安裝，`--json` 增加 `configError` 欄位供腳本判斷 |
| OQ-3 | FR-334-10 沒有 CC 的依據，是否納入 | 納入第 2 批。否則 token 會留在設定檔 |
| OQ-4 | 欄位與位置沿用 `pluginConfigs`、`CLAUDE_PLUGIN_OPTION_*` | 是。外掛作者寫的是這些名稱，改名會讓外掛失效 |

# 不做
- `.mcpb` 自己的 `user_config`、`channels` 的 `userConfig`、LSP、monitors。
- `/config` 面板中的外掛設定列（隨 REQ-286 評估）。
- `plugin restore-set-aside`、`pluginRedirects` 的設定轉移。

# 相依與建議
| 批次 | 內容 | 前置 |
|---|---|---|
| 1 | 宣告、`--config`、`configure`、保存、MCP 與內文：FR-334-01～03、05～09、11、14～16 | REQ-333 第 1 批、REQ-221 憑證庫、SA-083 |
| 2 | hook：FR-334-12、13；FR-334-10 | REQ-311 批次 1、2 |
| 3 | 對話框：FR-334-04 | SA-304（`/plugin` 選單） |

- 建議 P2、M。需要 token 的外掛在 REQ-333 完成後才會用到。
