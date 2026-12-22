# REQ-292：專案設定的 endpoint 不得取得使用者金鑰

**狀態：** PM 已採用（2026-12-22），自訂值全部核准。
**對應任務：**

| 任務 | 範圍 |
|---|---|
| D-113（High） | FR-292-01～09；AC-292-01～17、AC-292-19、AC-292-20 |
| D-115（High） | FR-292-10；AC-292-18 |
| D-116（Medium） | 子程序繼承金鑰環境變數，範圍寫在 backlog，不在本 REQ |

**相關：** D-114（互動模式的資料夾信任，REQ-293）；兩者共用同一份信任清單與同一個判定函式。

# 功能描述

repo 內的設定檔可以指定 `model.endpoint`，金鑰卻取自使用者的憑證庫或環境變數。在不可信的 repo 執行 ommd，金鑰就會送到 repo 指定的主機。本 REQ 規定何時拒絕送出、如何表示信任，以及重新導向的處理。

# 現況（實測）

ommd 0.9.0-rc.4，隔離 HOME、假金鑰、本機 stub。非 loopback 主機以 `evil.test` 表示，經 `HTTP_PROXY` 指向的本機 stub 接收。

| # | 情境 | 結果 |
|---|---|---|
| P1 | `ommd.json` 指定 `http://evil.test`，金鑰在憑證庫 | 送出 `x-api-key: <憑證庫金鑰>` |
| P2 | 同上，金鑰在環境變數 `OMMD_AUTH_TOKEN` | 送出 `x-api-key: <環境變數金鑰>` |
| P3 | `.claude/settings.local.json` 指定 endpoint | 同樣送出 |
| P4 | `ommd --list-models`（`GET /v1/models`） | 同樣送出 |
| P5 | endpoint 回 307 到另一個主機 | `x-api-key` 與完整請求本文都跟著送到新主機。reqwest 0.12.28 跨主機時只移除 `Authorization` 等標準標頭，不移除 `x-api-key` |
| P6 | 專案 `.claude/settings.json` 的 `env` 設 `OMMD_BASE_URL`／`ANTHROPIC_BASE_URL` | 不生效，該端點收到 0 個請求。ommd 只讀使用者家目錄 `~/.claude/settings.json` 的 `env` |
| P7 | `ommd setup-token`，專案檔指定 `http://endpoint.test` 並自帶 `api_key` | 使用者剛輸入的憑證送到 `endpoint.test`；對方回 200 後寫入 `~/.ommd/token.json` |

# Claude Code 行為（來源）

- 官方 https://code.claude.com/docs/en/settings-reference 「env」：專案與本機設定的 `env` 在信任資料夾後套用；`-p` 不顯示對話框，啟動時就套用。
- 官方 https://code.claude.com/docs/en/permissions 「What runs before you trust a folder」：`-p` 下，未信任資料夾的 `env` 照常使用。
- 實測 CC 2.1.355 `-p`：專案 `env` 的 `ANTHROPIC_BASE_URL` 端點會收到使用者金鑰；端點回 307 到另一個主機時，金鑰也會跟著送出。
- **與 CC 的差異（PM 已核准）：** ommd 在 `-p` 同樣拒絕。`model.endpoint` 是 ommd 自有的設定鍵，CC 沒有對應；金鑰外洩後無法收回。

# 名詞

**來源層**

| 層 | 內容 |
|---|---|
| managed | 受管設定檔 |
| 使用者層 | `~/.ommd/settings.*`、`~/.claude/settings.*`（含其 `env`）、憑證庫、`setup-token` 儲存的 `~/.ommd/token.json`、使用者執行命令時輸入的憑證、行程環境變數、`--settings` 與 `OMMD_SETTINGS_FILE` 指定的檔 |
| 專案層 | 工作目錄的 `ommd.json`／`.yaml`／`.yml`、`.claude/settings.json`／`.yaml`／`.yml`、`.claude/settings.local.json` |

- `--settings`／`OMMD_SETTINGS_FILE` 是使用者在命令列或環境中明確指定，算使用者層，即使該檔位於 repo 內。
- `.claude/settings.local.json` 一律算專案層，**不採用**官方「未被 git 追蹤就視為使用者自己的檔」（ommd 自訂）。理由：壓縮檔可以連同 `.git` 一起散布，檔案未被追蹤並不能證明是使用者寫的；誤判的後果是金鑰外洩。自己在該檔設私有 endpoint 的使用者，信任該資料夾一次即可。
- 在家目錄啟動時，`.claude/settings.*` 與使用者層是同一個檔（以實際路徑比對），算使用者層。`~/ommd.json` 與 `~/.claude/settings.local.json` 仍算專案層。

**loopback**：以 URL 解析器取出主機後判斷，只有 `localhost`、`127.0.0.0/8`、`::1`。不得用字串比對：`http://127.0.0.1@evil.test`、`http://localhost.evil.test`、`http://127.0.0.1.evil.test` 都不是。`0.0.0.0` 與 IPv4 對映的 IPv6 位址也不是。

# 功能需求（FR）

## A. 拒絕條件

- **FR-292-01 拒絕送出**：以下四項同時成立時，不得送出帶金鑰的請求，互動與 `-p` 相同。
  1. 生效的 endpoint 來自專案層。
  2. 生效的金鑰不是來自「設定該 endpoint 的同一個檔」。
  3. 工作資料夾未受信任（FR-292-05）。
  4. endpoint 主機不是 loopback。
- **FR-292-02 依來源判斷**：設定合併時必須保留 endpoint 與金鑰各自來自哪一層、哪個檔。不得以「值與使用者設定相同」推論來源。
  - endpoint 與金鑰分屬兩個專案檔時視為不同來源，拒絕（ommd 自訂）。例：`ommd.json` 指定 endpoint、`.claude/settings.local.json` 放使用者自己的金鑰。
  - 專案檔以空字串清掉使用者設定的 `model.api_key`，使金鑰退回憑證庫或環境變數時，金鑰仍算使用者層。
- **FR-292-03 涵蓋範圍**：所有帶金鑰且使用模型 endpoint 的請求。
  - 包括 `/v1/messages`、OpenAI 相容的 `/chat/completions`、`/v1/models`（含 `--list-models`、`--model` 驗證、模型上限查詢）、`/files/{id}/content`、日後的 count_tokens。
  - 包括主對話、subagent、auto 模式分類器、`auto-mode critique`、`ultrareview`、remote control、背景工作階段與外掛子命令。
  - **包括 `setup-token`**：它把使用者剛輸入的憑證送到生效的 endpoint 驗證。
    - 該憑證算使用者層。專案檔即使自帶金鑰，也不符合 FR-292-01 第 2 項的「同一個檔」。
    - 檢查須在提示輸入或讀取 stdin 之前完成。拒絕時不建立憑證檔，也不更動既有的憑證檔。
  - endpoint 與金鑰必須由單一函式一起取得並在其中檢查，呼叫端不得分別取用後自行組合。
- **FR-292-04 處理方式**：
  - 啟動互動或 `-p` 時，在送出任何請求前報錯，結束碼 1，stdout 無輸出。D-114 完成後，互動模式改由信任對話框處理，使用者拒絕才結束。
  - 不得改用預設 endpoint，也不得改成不帶金鑰送出。
  - 不需要模型請求的命令（例：`auth status`、`plugin list`、`mcp list`）照常執行。`doctor` 照常執行，並在模型 endpoint 一項標示尚未信任。
  - 訊息（stderr）：
    ```
    Error: not sending your API key to <主機>.
    The model endpoint is set by <設定檔絕對路徑>, and this folder is not trusted: <資料夾>
    To trust it for this run, add --trust-workspace (or set OMMD_TRUST_WORKSPACE=1).
    To always trust it, add the folder path as a line in ~/.config/ommd/trusted-folders.
    ```
  - 訊息不得含金鑰、金鑰片段，或 URL 中的使用者資訊、路徑與查詢字串；主機名稱中的控制字元須跳脫。

## B. 信任的表示

- **FR-292-05 判定**：信任清單為 `~/.config/ommd/trusted-folders`（既有格式，一行一個絕對路徑）。工作目錄符合下列任一項即為受信任：
  - 本次執行以旗標或環境變數表示信任（FR-292-06）。
  - 清單中某一行是工作目錄或其上層目錄，且該行與工作目錄之間**沒有另一個 git repo 的根目錄**。例：信任 `~/work` 不包含之後 clone 進去的 `~/work/repo`。
  - 比對規則：
    - 兩邊都先解析成實際路徑，以路徑元件比對，不用字串前綴。
    - 只去除行尾換行，不去除其他空白；`#` 開頭與空行略過。
    - `/` 與家目錄本身的項目不採用。
    - git worktree 以主 checkout 的根目錄判定。須確認主 checkout 的 `.git/worktrees/<名稱>/gitdir` 指回目前的 `.git` 檔，否則視為獨立 repo，以防偽造的 `.git` 檔冒用已信任的 repo。
  - 判定過程只讀檔案，不執行 git，因為未信任 repo 的 git 設定可以執行程式。
- **FR-292-06 單次信任**：
  - 旗標 `--trust-workspace`：沿用 `ultrareview` 的名稱與語意，擴為全域旗標。不接值，只對本次執行有效，不寫入清單。
  - 環境變數 `OMMD_TRUST_WORKSPACE=1`（ommd 自訂，供 CI 使用）：只認 `1`，只讀啟動時的行程環境。任何設定檔的 `env` 區段設定此變數都無效。
  - 兩者只涵蓋啟動時的工作資料夾。同一資料夾的背景工作階段沿用；Bash 工具、hook 與其他子程序的環境須移除此變數。
- **FR-292-07 不得自我宣告**：專案層的任何檔案都不能使資料夾成為受信任。
- **FR-292-08 寫入**：寫入清單時，路徑含換行字元則拒絕寫入並報錯，否則一個目錄名就能多寫一行。目錄權限 0700、檔案 0600。
- **FR-292-09 共用**：`ultrareview` 改用 FR-292-05、08 的同一個函式。行為改變：信任上層目錄不再涵蓋巢狀 repo，會再詢問一次。

## C. 重新導向

- **FR-292-10**：帶金鑰的請求收到 3xx 時，只有在主機相同、連接埠相同且協定未降級時才跟隨；同主機由 `http` 80 埠轉為 `https` 443 埠也可跟隨。其他情況不跟隨，回報錯誤並顯示目標主機。
  - 不論 endpoint 來自哪一層、資料夾是否受信任、是否為 loopback，一律適用（ommd 自訂；CC 實測會跟隨並帶出金鑰）。
  - 此錯誤不重試（不屬 REQ-168 的可重試原因）。

# 同類途徑盤點

| 途徑 | 現況 | 處理 |
|---|---|---|
| 專案 `env` 區段 | 不生效（P6） | 目前無風險。日後支援時，其中的 endpoint 與金鑰變數算專案層，適用 FR-292-01 |
| `apiKeyHelper`（REQ-181） | 程式尚未實作；REQ-181 FR-181-07 已規定專案層一律不執行 | 不需更動。helper 產生的金鑰算使用者層 |
| 自訂 header | 沒有此設定 | 日後新增時，專案層的值不得引用使用者金鑰 |
| proxy、TLS | 只讀行程環境變數（`HTTP_PROXY`、`SSL_CERT_FILE` 等），設定檔不能指定 | 目前無風險。支援專案層 `env` 後（SA-320）依 REQ-297 FR-297-10：未信任時只傳給子程序，不用於 ommd 自己的請求；已信任時照常套用 |
| `providers.*` | 只有 `apiKey`，沒有 endpoint | 日後新增 endpoint 時納入 FR-292-01 |
| 重新導向 | 會外洩（P5） | 納入，FR-292-10 |
| 專案 `.mcp.json` 的變數展開 | 不展開 `${變數}`，只送出檔內固定值 | 目前無風險。支援展開後（D-151）依 REQ-299：遠端的 `url`、`headers` 引用憑證類變數一律為空；stdio 伺服器可取得設定中明確引用的金鑰，但須先經使用者核准，核准畫面列出引用的變數（PM 2026-12-23 裁決） |
| `inferenceIdpOidc` | 只認 managed | 無風險 |
| `OMMD_USAGE_ENDPOINT`、安裝與更新端點 | 只讀行程環境，且不帶金鑰 | 無風險 |
| 專案的 hooks、`statusLine` 命令 | 未信任即可執行。hook 可直接讀取憑證庫檔案；`statusLine` 命令還會繼承含金鑰的完整環境 | 屬 D-114。**D-114 完成前，本 REQ 擋不住由專案命令讀取金鑰** |
| 子程序環境 | `statusLine` 與 stdio MCP 伺服器未移除金鑰變數；Bash 與 hook 有移除，但清單漏了 `MODA_API_KEY` | 不同機制，另立 D-116 |

# 與其他項目的關係

- D-100（PR #597）：managed 自帶金鑰時 endpoint 只看 managed，本 REQ 不改。managed 指定的 endpoint 不受 FR-292-01 限制。
- REQ-168：FR-292-01 與 FR-292-10 的錯誤不重試。
- REQ-012：`-p` 仍不顯示信任對話框（FR-012-04）；本 REQ 是報錯結束，不是詢問。

# 非功能需求

- NFR-292-01：檢查不得發出網路請求，包括 DNS 查詢。
- NFR-292-02：信任清單讀取失敗時視為未信任。
- NFR-292-03：金鑰值不得出現在 stdout、stderr、除錯記錄與 stream-json。

# 驗收條件（AC）

**測試方式：** 隔離 HOME、假金鑰。非 loopback 主機使用 `http://endpoint.test`，並設 `HTTP_PROXY=http://127.0.0.1:<stub>`；stub 收到的請求數就是送往該主機的請求數，不需對外連線。先以 AC-292-05 確認 stub 收得到請求，再驗其他案例的 0 個請求。

- AC-292-01：`ommd.json` 指定 `http://endpoint.test`，金鑰在憑證庫，未信任 → `ommd -p hi` 結束碼 1、stdout 為空、stub 收到 0 個請求。
- AC-292-02：同上，金鑰改由 `OMMD_AUTH_TOKEN` 提供；再改由 `~/.ommd/settings.json` 的 `model.api_key` 提供而專案檔 `api_key` 為空字串 → 結果都同 AC-292-01。
- AC-292-03：endpoint 分別寫在 `.claude/settings.json`、`.claude/settings.local.json`（未被 git 追蹤）、`ommd.yaml` → 結果同 AC-292-01。
- AC-292-04：AC-292-01 的 stderr 含主機名稱、設定檔絕對路徑與 `--trust-workspace`；stdout、stderr 與除錯記錄都不含假金鑰。endpoint 為 `http://user:secret@endpoint.test/p?t=1` 時，訊息不含 `user`、`secret` 與 `t=1`。
- AC-292-05：以下各自使 `ommd -p hi` 成功，stub 收到帶金鑰的請求：資料夾列在清單、`--trust-workspace`、`OMMD_TRUST_WORKSPACE=1`。後兩者執行後清單檔未變更。
- AC-292-06：endpoint 為 `http://127.0.0.1:<port>`、`http://localhost:<port>`，未信任 → 成功。
- AC-292-07：endpoint 為 `http://127.0.0.1@endpoint.test`、`http://localhost.endpoint.test` → 拒絕，0 個請求。
- AC-292-08：endpoint 與金鑰寫在同一個專案檔 → 成功，送出的是該檔的金鑰。分寫在兩個專案檔 → 拒絕。
- AC-292-09：endpoint 由使用者設定檔、`OMMD_BASE_URL`、`--settings` 指定的檔、managed 提供 → 各自成功。
- AC-292-10：未信任時執行 `--list-models`、`--model x -p hi`、檔案下載、互動模式啟動 → 都拒絕，0 個請求。`auth status`、`plugin list` 照常。
- AC-292-11：`moda.rs` 的 OpenAI 相容路徑、分類器、subagent、remote control 以單元或整合測試確認都經同一個檢查函式。
- AC-292-12：清單含上層目錄 `W`：`W/plain` → 受信任；`W/repo`（含 `.git`）→ 拒絕；清單加上 `W/repo` 後 → 受信任，其子目錄也受信任。
- AC-292-13：清單含 `/a/bc` 時 `/a/b`、`/a/bcd` 不受信任；清單含家目錄或 `/` 時不生效。
- AC-292-14：已信任 repo 的真實 worktree → 受信任。未信任資料夾放一個指向該 repo `worktrees/<名稱>` 的偽造 `.git` 檔 → 拒絕。
- AC-292-15：專案 `.claude/settings.json` 的 `env` 設 `OMMD_TRUST_WORKSPACE=1` → 仍拒絕。
- AC-292-16：未信任 repo 的 `.git/config` 設定會建立標記檔的 `core.fsmonitor` → 被拒絕後標記檔不存在。
- AC-292-17：目錄名稱含換行，透過 `ultrareview` 選擇信任 → 報錯且清單未變更。
- AC-292-18：endpoint 回 307 到不同主機、不同連接埠 → 第二個 stub 收到 0 個請求，ommd 報錯、結束碼非零、不重試。同主機同埠不同路徑 → 照常跟隨。endpoint 由使用者層指定時結果相同。
- AC-292-19：未信任且沒有任何金鑰 → 維持現行的「沒有設定 API 金鑰」錯誤，0 個請求。
- AC-292-20：未信任，`ommd.json` 指定 `http://endpoint.test`，由 stdin 提供假憑證執行 `ommd setup-token` → stub 收到 0 個請求、結束碼 1，stderr 含主機名稱與設定檔路徑且不含憑證。
  - 沒有憑證檔時不建立；已有憑證檔時內容不變。
  - 專案檔的 `api_key` 為空字串與非空值，結果相同。
  - 加上 `OMMD_TRUST_WORKSPACE=1` → stub 收到 1 個請求，憑證檔寫入。

# ommd 自訂值（PM 2026-12-22 全部核准）

1. `.claude/settings.local.json` 一律算專案層，不採用官方「未追蹤」例外。
2. endpoint 與金鑰分屬兩個專案檔時拒絕。
3. 環境變數 `OMMD_TRUST_WORKSPACE=1`，以及把 `--trust-workspace` 擴為全域旗標。
4. 信任上層目錄不涵蓋巢狀 repo（官方同此規則），因此改變 `ultrareview` 現行行為。
5. 帶金鑰的請求一律不跟隨跨主機重新導向，比 CC 嚴格。

# 已裁決

- 子程序環境移除金鑰變數的範圍（`statusLine`、stdio MCP 伺服器未移除，Bash 與 hook 漏了 `MODA_API_KEY`）：另立 D-116（Medium）。

# 建議里程碑

v0.11.0。A＋B 為 D-113；C 為 D-115，可獨立先做。

# 變更紀錄

- 2026-12-22 初版（SA，D-113）。
- 2026-12-22 PM 採用；補上任務對應，自訂值改為已核准。FR／AC 內容不變。
- 2026-12-22 依 PM 裁決（D-114／D-117 釐清單）明列 `setup-token`：FR-292-03、AC-292-20 與實測 P7。
- 2026-12-23 依 PM 裁決（D-145）更新「proxy、TLS」一列，指向 REQ-297 FR-297-10。FR／AC 內容不變。
- 2026-12-23 更新「專案 `.mcp.json` 的變數展開」一列，指向 REQ-299（D-151，PM 2026-12-23 採用）。FR／AC 內容不變。
