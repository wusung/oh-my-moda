# REQ-303：模型請求的自訂標頭與逾時（`ANTHROPIC_CUSTOM_HEADERS`、`API_TIMEOUT_MS`）

**狀態：** 已採用（PM，2026-12-23），OQ-1 已裁決。**任務：** SA-332。
**相關：** REQ-184（環境變數命名）、REQ-292（專案端點與金鑰）、REQ-297（設定檔的 `env`）、REQ-168（重試）、D-033（模型逾時）、D-115（跨主機重新導向）。

# 功能描述
經過公司 proxy 或閘道連線時，使用者可用環境變數替模型請求加上標頭（例如部門代碼），並調整等待回應的時間。

# 現況（ommd）
讀碼（2026-12-23）：
- `crates/` 內沒有 `CUSTOM_HEADERS` 或 `API_TIMEOUT_MS`。`anthropic.rs`、`anthropic/response.rs`、`moda.rs`、`model_limits.rs` 的標頭都是固定的。
- `client_timeouts.rs` 只有 ommd 自有的 `OMMD_MODEL_CONNECT_TIMEOUT_SECS`（預設 10 秒）與 `OMMD_MODEL_READ_TIMEOUT_SECS`（閒置，預設 120 秒，含等待回應標頭）。沿用 CC 設定的使用者調整 `API_TIMEOUT_MS` 時沒有作用，也沒有提示。

# Claude Code 行為
**文件：** https://code.claude.com/docs/en/env-vars 、https://code.claude.com/docs/en/errors 「Invalid request header value」「No response from API」。
- `ANTHROPIC_CUSTOM_HEADERS`：`Name: Value`，多個以換行分隔。設定憑證、組織、路由或 API 行為的標頭（例 `Authorization`、`Host`）若來自專案或 local 設定，另受套用時機限制。
- `API_TIMEOUT_MS`：每次嘗試等待回應標頭的時間，預設 600000；不限制之後的串流時間。非串流請求須在時限內完成。`0` 取消此限制，但文件另載明：「With `0`, a non-streaming attempt still times out after 300 seconds in a local session」。

**實測：** CC 2.1.356，2026-12-23，隔離 HOME、假金鑰、斷網、本機 stub 記錄標頭。除 H9、H10 外，憑證都是 `ANTHROPIC_AUTH_TOKEN`（以 `Authorization` 送出）。

| # | 設定 | 結果 |
|---|---|---|
| H1 | `X-One: 1` 換行 `X-Two: a: b` | 兩個都送出，第二個值為 `a: b`（只以第一個冒號切分） |
| H2 | `authorization: Bearer Z`（已有金鑰） | 送出的仍是原金鑰，沒有被取代 |
| H3 | `x-api-key: K`、`anthropic-version: 1999-01-01`、`User-Agent: UA` | 都照設定送出；`x-api-key` 與原本的 `Authorization` 並存 |
| H9 | 憑證為 `ANTHROPIC_API_KEY`，設 `x-api-key: K` | 送出 `K`，取代原金鑰 |
| H10 | 憑證為 `ANTHROPIC_API_KEY`，設 `Authorization: Bearer Z` | 兩者都送出 |
| H11 | `Host: evil`、`Content-Length: 3` | `Host` 照設定送出；`Content-Length` 仍是正確的長度 |
| H4 | 沒有冒號的一行、空行、名稱與值前後的空白 | 前兩者忽略，沒有警告；空白去除 |
| H5 | 同名兩次 | 以最後一個為準 |
| H6 | 值含彎引號 | 不送請求，結束碼 1：`Invalid ANTHROPIC_CUSTOM_HEADERS · Fix the environment variable · Invalid value for distinct header 2 of 2 parsed from ANTHROPIC_CUSTOM_HEADERS: it contains a typographic quote (U+201C) at character 1 (3 characters).` |
| H7 | 名稱含空白 | 不送請求，結束碼 1：`… Invalid name for distinct header 1 of 1 …` |
| H8 | 已信任專案的 `.claude/settings.json` `env` 設 `X-Proj: 1` | 送出 |
| T1 | `API_TIMEOUT_MS=2000`，stub 延遲 8 秒，重試 0 次 | 結束碼 1：`Request timed out. If the API is slow to answer, or a proxy or gateway holds responses, set API_TIMEOUT_MS above 2000.` |
| T2 | `API_TIMEOUT_MS=abc`，延遲 8 秒 | 使用預設值，成功 |
| T3 | `2000`，延遲 5 秒，重試 1 次 | 共 2 次請求後以 T1 的訊息失敗；時限按每次嘗試計算 |

# 功能需求（FR）
## A. 自訂標頭
- **FR-303-01 變數**：讀取 `OMMD_CUSTOM_HEADERS`；未設時讀取 `ANTHROPIC_CUSTOM_HEADERS`，後備與棄用警告依 REQ-184 FR-184-06。
- **FR-303-02 解析**：每行一個，以第一個冒號切分，去除前後空白；空行與沒有冒號的行忽略；同名（不分大小寫）以最後一個為準。沒有冒號的行另寫入 debug log，只記行號（ommd 自訂）。
- **FR-303-03 適用範圍**：送往模型端點的所有請求，包括模型清單、上下文上限查詢、分類器、壓縮與子代理。不得加到 WebFetch、MCP、更新檢查、外掛下載等其他請求。跨主機重新導向時移除（D-115）。
- **FR-303-04 與內建標頭衝突時**（照 CC，H2、H3、H9～H11）：
  - `Authorization`：ommd 本身以 `Authorization` 送憑證時，自訂值不取代它；ommd 以 `x-api-key` 送憑證時，自訂值照送，兩者並存。
  - `x-api-key`：自訂值照送；ommd 本身以 `x-api-key` 送憑證時，由自訂值取代。
  - `Host`、`anthropic-version`、`User-Agent` 與其他標頭：以自訂值為準。
  - `Content-Length` 忽略。`Transfer-Encoding`、`Connection` 也忽略（CC 未測，由 HTTP 用戶端控制）。
  - 每個標頭名稱在請求中只出現一次。
- **FR-303-05 無效內容**：名稱或值不能作為 HTTP 標頭時，不送出請求，結束碼 1，訊息指出變數名稱、第幾個標頭與原因；不得印出名稱或值。
- **FR-303-06 來源**：設定檔 `env` 的套用時機與信任依 REQ-297。來自專案或 local 層的 `Authorization`、`x-api-key`、`anthropic-version` 忽略並警告一次；任何專案層的值不得引用使用者金鑰（REQ-292）。
- **FR-303-07 保密**：標頭的值不出現在 debug log、錯誤訊息、`/status` 與會話檔；只可顯示名稱。

## B. 逾時
- **FR-303-08 `API_TIMEOUT_MS`**：正整數，為每次嘗試等待回應標頭的時限；非串流請求為整個回應的時限。收到標頭後的串流不受限，仍由 `OMMD_MODEL_READ_TIMEOUT_SECS` 控制閒置。
- **FR-303-09 與現有變數**：
  - 未設 `API_TIMEOUT_MS`：暫時維持 120 秒（OQ-1 裁決）。預設值與 CC 不同。
  - 已設：等待標頭的時限只看 `API_TIMEOUT_MS`，即使大於閒置時限也不得提早中斷。
  - `0`：不限制等待標頭的時間；非串流請求仍有 300 秒上限（CC env-vars 文件，未實測）。
  - 負數、非數字：視為未設並警告一次。超過 2147483647 時以該值計算。
- **FR-303-10 逾時訊息**：指出等待的時間與可調整的變數名稱。逾時仍依 REQ-168 重試，每次嘗試重新計時。

# 驗收條件（AC）
以本機 stub 與假金鑰執行，stub 記錄標頭。
- AC-303-01：H1、H4、H5 的輸入 → 收到的標頭與表中相同。
- AC-303-02：分別以兩種憑證執行，設 `authorization: Bearer Z`、`x-api-key: K`、`Host: evil`、`Content-Length: 3`：
  - ommd 以 `Authorization` 送憑證 → 收到原本的 `Authorization` 與 `x-api-key: K`。
  - ommd 以 `x-api-key` 送憑證 → 收到 `Authorization: Bearer Z` 與 `x-api-key: K`，沒有原金鑰。
  - 兩者的 `Host` 都是 `evil`，`Content-Length` 正確，沒有重複的標頭。
- AC-303-03：值含 `“`、名稱含空白 → 都沒有請求，結束碼 1，訊息含變數名稱與序號，不含名稱與值。
- AC-303-04：設 `X-Tag: SECRETVAL` 執行 `-p`（含一次子代理）與模型清單查詢 → 每個模型端點請求都有該標頭；WebFetch 與 HTTP MCP 健康檢查到另一個 stub 時沒有。
- AC-303-05：模型端點回 307 到另一個主機 → 第二個主機沒有收到 `X-Tag`。
- AC-303-06：AC-303-04 加 `--debug` → 所有輸出、log 與會話檔都搜尋不到 `SECRETVAL`。
- AC-303-07：只設舊名 → 生效且有一次棄用警告；新舊同時設定 → 用新名。
- AC-303-08：已信任專案的 `.claude/settings.json` `env` 設 `X-Proj: 1` 與 `Authorization: Bearer P` → 只有 `X-Proj` 送出，有一次警告。未信任時依 REQ-297。
- AC-303-09：`API_TIMEOUT_MS=2000`、stub 延遲 8 秒、不重試 → 2～4 秒內失敗，訊息含 `API_TIMEOUT_MS`。
- AC-303-10：`API_TIMEOUT_MS=8000`、`OMMD_MODEL_READ_TIMEOUT_SECS=2`，延遲 5 秒送標頭，之後連續串流 → 成功。標頭立即送出但本體停頓 5 秒 → 閒置逾時。
- AC-303-11：`API_TIMEOUT_MS=2000`，標頭立即送出、串流持續 6 秒且沒有停頓 → 成功。
- AC-303-12：`abc`、`-1` → 警告一次，行為與未設相同；`0` 且 `OMMD_MODEL_READ_TIMEOUT_SECS=2`，延遲 5 秒 → 成功。

# 不做
- `apiKeyHelper`（REQ-181）、`CLAUDE_STREAM_*` 系列、雲端供應商專屬標頭。

# 已裁決（PM，2026-12-23）
- **OQ-1**：未設 `API_TIMEOUT_MS` 時，等待標頭暫時維持 120 秒；有 moda 端點超過 120 秒才回標頭的實例時再放寬。CC 的請求時限是 10 分鐘，另有較短的首位元組期限（文件的訊息範例為第一次 3 分鐘、重試 10 分鐘）。

# 建議里程碑
開放線，P2，M。前置 D-115（跨主機重新導向）；FR-303-06 等 SA-320（REQ-297 專案層 `env`）合入後才需驗收 AC-303-08。

# 變更紀錄
- 2026-12-23：初版。來源：官方文件巡檢（README「待下輪查證」的 `ANTHROPIC_CUSTOM_HEADERS`、`API_TIMEOUT_MS`）與 CC 2.1.356 實測。
- 2026-12-23：PM 採用並裁決 OQ-1。補測 H9～H11，FR-303-04、AC-303-02 改為照 CC（`x-api-key`、`Host`）；`API_TIMEOUT_MS=0` 的 300 秒上限補上 CC 文件依據。

## 子程序環境中的自訂標頭（D-368；sa 2026-12-31）

CC 2.1.358 實測（`-p`；環境變數來自 shell 或使用者 settings `env`，含 `Authorization` 的值結果相同）：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/d368/out/cc-2.1.358.txt`。

| 子程序 | 預設看得到 `ANTHROPIC_CUSTOM_HEADERS`／`ANTHROPIC_API_KEY` | `CLAUDE_CODE_SUBPROCESS_ENV_SCRUB=1` |
|---|---|---|
| `Bash` 工具 | 看得到 | 未取得輸出（此模式下該指令沒有執行紀錄），依文件為移除 |
| hook（`SessionStart`、`PreToolUse`、`Stop`） | 看得到 | 移除 |
| stdio MCP server | 看得到 | 移除 |
| CC 自己呼叫的 `git`（啟動時的 git 狀態） | **看不到**（同一行程看得到 `ANTHROPIC_BASE_URL`） | 移除 |

`gh` 在此情境沒有被呼叫，未實測。文件：https://code.claude.com/docs/en/env-vars 的 `CLAUDE_CODE_SUBPROCESS_ENV_SCRUB`。

- FR-303-D368-1：`Bash`、hook、stdio MCP server 預設保留 `ANTHROPIC_CUSTOM_HEADERS` 與 `OMMD_CUSTOM_HEADERS`（照 CC，不移除）；`docs/usage.md` 寫明這些子程序讀得到。本條只管自訂標頭，**不改金鑰**：`ANTHROPIC_API_KEY`、`OMMD_API_KEY` 等照既有防護移除（`SENSITIVE_ENV_VARS`；D-116、D-153、D-280）。
  - 待 PM 裁決：CC 預設保留金鑰、ommd 移除，是否維持這項差異（上表「看得到」的金鑰只是 CC 實測事實，不是 ommd 需求）。
  - **PM 裁決（2026-12-31）：維持移除。** 核准為與 CC 的刻意差異，理由是安全（repo 的 hook 與 MCP server 可能是第三方程式）。自訂標頭照 CC 保留。
- FR-303-D368-2：ommd 自己為內部用途呼叫的 `git`（及 `gh`，未實測，比照）不帶自訂標頭與 API 金鑰變數（含 `OMMD_*`）。
- FR-303-D368-3：`CLAUDE_CODE_SUBPROCESS_ENV_SCRUB` ommd 目前未實作（`crates/` 搜尋無結果），不在 D-368 範圍；是否另立任務由 PM 決定（預設：另立，Medium）。
- AC-303-D368-1：設 `ANTHROPIC_CUSTOM_HEADERS`，假端點收到該標頭；`Bash`、hook、stdio MCP 三者讀得到該變數（對照 CC）。
- AC-303-D368-2：以 PATH 上的假 `git` 記錄環境 → ommd 啟動時呼叫的 `git` 沒有上述變數、仍有 `ANTHROPIC_BASE_URL`。對照：`Bash` 工具裡執行 `git` 看得到。

> 2026-12-31（sa）：新增 D-368 子程序環境段落。
