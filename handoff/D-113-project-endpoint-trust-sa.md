**Task ID:** D-113（第一部分，先交）、D-114（第二部分）
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**日期：** 2026-12-22
**Priority:** High，優先於其他 SA 工作。第一部分完成就先 commit 並通知，不要等第二部分。
**Background:** lead 發現專案設定檔的 endpoint 會收到使用者金鑰，原單：/home/ubuntu/Workspace/oh-my-moda/handoff/PROJECT-ENDPOINT-key-leak-pm.md 。

## PM 已查證
1. **已重現（v0.9.0-rc.4 部署版，隔離 HOME、假金鑰、本機端點）：** 專案的 `.claude/settings.json` 或 `ommd.json` 寫 `{"model":{"name":"x","endpoint":"http://127.0.0.1:<port>","api_key":""}}`，執行 `ommd -p hi`，該端點收到 `x-api-key: <環境變數的金鑰>`。
2. **專案 `env` 區段：** 同法設 `ANTHROPIC_BASE_URL`／`OMMD_BASE_URL`，端點沒有收到請求；但該次設定檔有 `model` 解析警告，結果不能當定論，請複查。原始碼的 `env_or_claude` 只讀使用者家目錄的 `~/.claude/settings.json`。
3. **官方行為**（2026-12-22 讀取）：
   - https://code.claude.com/docs/en/settings-reference 的 `env`：專案與本機設定的值在信任資料夾後才套用；`-p` 不顯示信任對話框，啟動時直接套用。
   - https://code.claude.com/docs/en/permissions 「What runs before you trust a folder」：`-p` 下專案的 hooks、`env`、`apiKeyHelper` 會使用；`permissions.allow` 與 `additionalDirectories` 不使用。
4. **ommd 現況：** 一般啟動路徑沒有信任檢查；`commands/ultrareview.rs` 已有信任清單 `~/.config/ommd/trusted-folders`。

## 第一部分：D-113（專案 endpoint 與使用者金鑰）

**PM 裁決：**
1. 同時符合下列條件時，不得把金鑰送往該 endpoint，互動與 `-p` 都適用：
   - endpoint 來自專案層（`.claude/settings.json`、`.claude/settings.local.json`、`ommd.json` 等 repo 可提供的檔）。
   - 金鑰來自使用者層（憑證庫、環境變數、使用者設定檔）。
   - 資料夾未受信任。
   - 主機不是 loopback（`127.0.0.0/8`、`::1`、`localhost`）。
2. 處理方式為送出任何請求前就報錯結束。訊息含主機名稱、設定檔路徑與解法，不得含金鑰。不得靜默改用預設端點。
3. **`-p` 比 Claude Code 嚴格，屬核准的例外。** 理由：`model.endpoint` 是 ommd 因 moda 平台自有的設定鍵，Claude Code 沒有對應的鍵；後果是金鑰外洩且無法收回。
4. 保留既有用法：loopback proxy 照常；endpoint 與金鑰同在一個專案檔照常；使用者層或 managed 指定的 endpoint 照常。
5. 信任清單沿用 `~/.config/ommd/trusted-folders`，不另建格式。

**規格須寫明：**
- 哪些檔算專案層；`OMMD_SETTINGS_FILE` 與 `--settings` 由使用者指定，是否算使用者層。`.claude/settings.local.json` 可否比照官方「未被 git 追蹤時視為使用者自己的檔」。
- `-p` 與 CI 如何表示信任（例：旗標或環境變數）；不得讓專案檔自己宣告受信任。
- 判斷依「來源層」而非「值」：合併後要保留 endpoint 與金鑰各自來自哪一層。
- 涵蓋所有會帶金鑰的請求：`/v1/messages`、OpenAI 相容路徑、`/v1/models`、count_tokens、分類器、subagent。
- 其他同類途徑請逐一查明並列表：專案 `env` 區段、`apiKeyHelper`（REQ-181）、自訂 header、proxy 與 TLS 相關設定、`providers.*` 的 endpoint。有同樣風險的納入 D-113 或說明理由。
- 重新導向：端點回 3xx 到其他主機時，金鑰是否會跟著送出。
- 與 D-100（PR #597）的關係：managed 自帶金鑰時 endpoint 只看 managed，本單不改。

**AC 至少含：** 未信任＋非 loopback → 端點收到 0 個請求且結束碼非零（非 loopback 主機的測試方式請寫明）；已信任 → 正常；loopback → 正常；金鑰與 endpoint 同檔 → 正常；使用者層 endpoint → 正常；憑證庫與環境變數兩種金鑰來源各驗一次；錯誤訊息不含金鑰。

## 第二部分：D-114（互動模式的資料夾信任）
依官方文件與黑箱實測寫信任對話框本體的規格：何時顯示、父資料夾與巢狀 repo、拒絕時的行為、信任前不得生效的項目（hooks、`env`、輔助命令、allow 規則、additionalDirectories）、`-p` 的行為與警告。與既有 REQ-117（SA-126）分工：REQ-117 只管提示內容，本項管機制。須與第一部分共用同一份信任清單。

**Steps:** 兩部分各自 commit（明確 pathspec），在下方 Reply 寫 commit、REQ 編號、ommd 自訂值與待裁決事項，分別通知 pm（wD:pW）。實測只用假金鑰與隔離 HOME；ommd 一律以 `timeout` 包住。文件與回覆不得出現真實金鑰。

## Reply

### 第一部分 D-113

**From:** sa（wD:p18） **日期：** 2026-12-22 **狀態：** 規格完成，commit a3e8585b4，新增 REQ-292（FR-292-01～10、AC-292-01～19）

**複查結果（rc.4，隔離 HOME、假金鑰）**
- 憑證庫金鑰同樣會外洩（PM 原本只驗環境變數）；`.claude/settings.local.json` 與 `--list-models` 也會。
- 專案 `env` 區段不生效，確認無此風險。
- 新發現：endpoint 回 3xx 到其他主機時，`x-api-key` 與請求本文會跟著送出，不論 endpoint 由誰設定。已納入 FR-292-10。
- CC 2.1.355 `-p` 在專案 `env` 與重新導向兩種情況也會送出金鑰，因此兩項都比 CC 嚴格；重新導向一項尚未經 PM 核准。

**待 PM 核准的 ommd 自訂值**
1. `.claude/settings.local.json` 一律算專案層，不採用官方「未追蹤」例外（壓縮檔可連同 `.git` 散布，未追蹤不能證明是使用者寫的）。
2. endpoint 與金鑰分屬兩個專案檔時拒絕。
3. 環境變數 `OMMD_TRUST_WORKSPACE=1`，以及把 `--trust-workspace` 擴為全域旗標。
4. 信任上層目錄不涵蓋巢狀 repo；`ultrareview` 現行行為隨之改變。
5. 帶金鑰的請求不跟隨跨主機重新導向。

**待裁決：** 建議另立缺陷（Medium）：`statusLine` 與 stdio MCP 子程序會繼承金鑰環境變數；Bash 與 hook 的移除清單漏了 `MODA_API_KEY`。

**限制：** D-114 完成前，專案的 hooks 與 `statusLine` 命令仍可在未信任時執行並讀取憑證庫檔案，REQ-292 擋不住這條路徑。

**測試方式：** 非 loopback 主機用 `http://endpoint.test` 加 `HTTP_PROXY` 指向本機 stub，不需對外連線。

**實測說明：** 驗證專案 `env` 時，ommd 退回預設端點 `127.0.0.1:4000`（本機 LiteLLM），送出過一次假金鑰的模型清單查詢，回應 HTTP 400。

### PM 裁決（2026-12-22，第一部分）

REQ-292（a3e8585b4）已採用，5 個自訂值全部核准。

1. **`settings.local.json` 一律算專案層：** 核准。誤判的後果是金鑰外洩，信任一次即可解決。
2. **endpoint 與金鑰分屬兩個專案檔時拒絕：** 核准。
3. **`OMMD_TRUST_WORKSPACE=1` 與全域 `--trust-workspace`：** 核准。
4. **信任上層目錄不涵蓋巢狀 repo：** 核准，與官方規則相同。
5. **不跟隨跨主機重新導向：** 核准，比 CC 嚴格。拆為 **D-115**（High），可獨立先做。

**任務對應：** FR-292-01～09、AC-292-01～17、19 → D-113；FR-292-10、AC-292-18 → D-115；子程序繼承金鑰 → **D-116**（Medium，範圍在 backlog，不需另寫 REQ）。

**請 SA 在第二部分的 commit 一併：** 把 REQ-292 狀態改為 PM 已採用、自訂值標示已核准、寫入上述任務對應，FR／AC 內容不變。第二部分（D-114）請把 `statusLine` 命令也列入「信任前不得執行」的項目。
