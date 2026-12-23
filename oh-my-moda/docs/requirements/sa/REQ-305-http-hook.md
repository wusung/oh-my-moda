# REQ-305：HTTP hook（`type: "http"`、`allowedHttpHookUrls`、`httpHookAllowedEnvVars`）

**狀態：** 已採用（PM，2026-12-23），OQ-1、OQ-2 已核准；FR-305-15～17 為同日補充，待 PM 採用。**任務：** SA-341。
**相關：** REQ-004（hooks、逾時）、REQ-145（`onFailure`，SA-311）、REQ-137、REQ-293（資料夾信任）、REQ-073（沙箱）、REQ-306（worktree hook）。

# 功能描述
hook 可以把事件以 HTTP POST 送到指定網址，由服務回傳決策，不必在每台機器安裝腳本。適合團隊共用的稽核或核准服務。

# 現況（ommd）
讀碼（2026-12-23）：`oh-my-moda-hooks/src/hook.rs` 的 `run_hook_command` 遇到 `command` 以外的類型就回報 `unsupported hook type "http" (only "command" is supported)`，視為 hook 失敗。所以從 CC 搬來的 HTTP 檢查不會送出請求，工具照常執行；只有設 `onFailure: "block"` 時會擋下所有符合的工具。`crates/` 內沒有兩個白名單鍵。

# Claude Code 行為
**文件：** https://code.claude.com/docs/en/hooks 「HTTP hook fields」「HTTP response handling」「Limit HTTP hooks」「Timeouts」；https://code.claude.com/docs/en/settings-reference 的 `allowedHttpHookUrls`、`httpHookAllowedEnvVars`。
**實測：** CC 2.1.356，2026-12-23，`-p`、隔離 HOME、假金鑰、本機 stub；除 H15 外為 bypassPermissions。PreToolUse hook，模型要求執行 `touch`。

| # | 情境 | 工具 | 設 `onFailure: "block"` 時的失敗細節 |
|---|---|---|---|
| H1 | 2xx 空內容、204 | 執行 | — |
| H2 | 2xx，`permissionDecision: "deny"` 或 `decision: "block"` | 不執行，`PreToolUse:Bash hook error: <reason>` | — |
| H3 | 2xx，`allow` 加 `updatedInput` | 以改過的參數執行 | — |
| H4 | 2xx，純文字或 JSON 陣列 | 執行 | `HTTP hook must return JSON, but got non-JSON response body: <內容>` |
| H5 | 2xx，JSON 不合 schema | 執行 | `Hook JSON output validation failed — …` |
| H6 | 500（內容為 deny 的 JSON）、403 | 執行，內容不採用 | `HTTP 500 from <url>` |
| H7 | 307 轉址 | 執行，沒有跟隨轉址 | `HTTP 307 from <url>` |
| H8 | 連線被拒 | 執行 | `connect ECONNREFUSED 127.0.0.1:9` |
| H9 | 逾時 | 執行 | 首行為 `timed out` |
| H10 | `ftp://` | 執行 | `Unsupported protocol ftp:` |
| H11 | `http://169.254.1.1/` | 執行前就擋下請求（以 `block` 測） | `HTTP hook blocked: 169.254.1.1 is a link-local, cloud metadata or reserved address. Use 127.0.0.1 or ::1 for a local server.` |
| H12 | `10.255.255.1` | 有嘗試連線（逾時），私有網段沒有被擋 | `timed out` |
| H13 | 不符 `allowedHttpHookUrls`，或清單為 `[]` | 執行，沒有送出請求 | `HTTP hook blocked: <url> does not match any pattern in allowedHttpHookUrls` |
| H14 | 使用者層清單不符，專案層清單相符 | hook 執行（各層合併） | — |
| H15 | default 模式，回 `allow` | 不詢問就執行 | — |
| H16 | 相同的 handler 寫兩次 | 只送一次 | — |
| H17 | `-p`，未信任的資料夾，hook 在專案層 | hook 執行 | — |
| H18 | 沙箱啟用，網址不在 `allowedDomains` | hook 執行，deny 有效 | — |
| H19 | `url` 為空白 | hook 不載入，整個設定檔不生效 | stderr：`Invalid http hook (url: Invalid URL)` |

**設有 proxy（`HTTP_PROXY`、`HTTPS_PROXY` 指向本機記錄用 proxy）：**

| # | 網址 | 結果 |
|---|---|---|
| P1 | `http://169.254.1.1/`、`https://169.254.1.1/`、`http://[fe80::1]/` | 仍擋下，訊息同 H11；proxy 沒有收到請求 |
| P2 | `http://sa-hook.invalid/`、`https://sa-hook.invalid/` | 本機不解析，以 `CONNECT <主機>:80`、`:443` 交給 proxy |
| P3 | `http://metadata.google.internal/` | 同 P2，沒有擋下 |
| P4 | `127.0.0.1`、`localhost`，沒有設 `NO_PROXY` | 直接連線，不經 proxy |
| P5 | `169.254.1.1`，同時列在 `NO_PROXY` | 仍擋下 |
| P6 | proxy 拒絕連線 | hook 失敗，`proxy refused the connection`，不改為直接連線 |
| P7 | 只設 `HTTP_PROXY`，網址為 `https://` | 仍經該 proxy |
| P8 | 不符 `allowedHttpHookUrls` | 擋下，proxy 沒有收到請求 |

**無法載入的 hook：** 類型不明（`"foo"`），或 `prompt`、`agent`、`mcp_tool` 缺少必填欄位時，`-p` 在 stderr 印出設定檔與欄位路徑（例 `hooks.PreToolUse.0.hooks.0.type`）：`Unknown hook type "foo"`。PreToolUse 時整個設定檔不生效。CC 支援全部五種類型，所以沒有「已知但不支援」的情況。

- **請求：** `POST`，`Content-Type: application/json`，內容與 command hook 的 stdin 相同。
- **標頭：** `$VAR` 與 `${VAR}` 只展開 `allowedEnvVars` 列出的變數，其他換成空字串。設了 `httpHookAllowedEnvVars` 時，兩份清單都列出才展開。值內的 CR、LF 會被移除，不能插入另一個標頭。
- **白名單：** `*` 為萬用字元；主機名稱不分大小寫，忽略結尾的 `.`。`http://LOCALHOST.:*` 符合 `http://localhost:19481/…`。
- **預設逾時：** 600 秒（文件）。
- **文件與實測不同：** 文件寫沙箱啟用時須把主機加入 `allowedDomains`，H18 實測不需要。以實測為準。

# 功能需求（FR）
- **FR-305-01 欄位：** `type: "http"` 的 handler 接受 `url`（必填）、`headers`、`allowedEnvVars`、`timeout`、`onFailure`。`url` 必須是有效的絕對網址；無效時該 hook 不載入，並比照 REQ-145 FR-145-07 警告，PreToolUse 時同檔的 `permissions` 也不套用。
- **FR-305-02 請求：** 以 POST 送出與 command hook 相同的 JSON，`Content-Type: application/json`。`User-Agent` 為 `ommd/<版本>`。只支援 `http`、`https`；憑證驗證不可關閉。
- **FR-305-03 事件：** 適用 ommd 所有支援的 hook 事件，matcher、並行與順序同 command hook。
- **FR-305-04 回應：**
  - 2xx 且內容為空：成功，沒有決策。
  - 2xx 且為 JSON 物件：依 command hook 的 JSON 輸出規則處理，決策欄位的支援範圍相同。
  - 2xx 的其他內容、不合 schema、非 2xx（含 3xx）、連線失敗、逾時：hook 失敗。非 2xx 的內容不採用。
  - 不跟隨轉址。
- **FR-305-05 失敗：** 依 REQ-145：預設放行，`onFailure: "block"` 時擋下。訊息中的 `[<command>]` 換成 `[<url>]`，細節文字比照 H4～H13。
- **FR-305-06 標頭展開：** 規則同上節。展開結果與標頭值不得出現在日誌、debug 輸出、逐字稿與錯誤訊息。
- **FR-305-07 憑證變數（ommd 自訂）：** `SENSITIVE_ENV_VARS` 內的變數一律展開為空字串，即使列在 `allowedEnvVars`，並警告變數名稱。理由：ommd 的 command hook 本來就拿不到這些變數；專案層的 hook 在 `-p` 未信任的資料夾也會執行，否則 repo 可以把登入金鑰送到任意網址。
- **FR-305-08 `allowedHttpHookUrls`：** 任何層都能設，陣列合併。未設時不限制；設為 `[]` 時全部擋下。不符合時不送出請求，視為 hook 失敗。比對前先正規化網址，並防止以 `user@host`、大小寫、結尾的 `.` 繞過。
- **FR-305-09 `httpHookAllowedEnvVars`：** 任何層都能設，陣列合併。設定後，變數必須同時在 handler 的 `allowedEnvVars` 內才展開。
- **FR-305-10 位址限制：** 連線前檢查實際要連的位址，連結本機、雲端 metadata 與保留位址一律擋下，包含由主機名稱解析出來的位址與 IPv4 對應的 IPv6。loopback 與私有網段放行（CC 同）。檢查與連線使用同一個解析結果。使用 proxy 時見 FR-305-15。
- **FR-305-11 回應大小（ommd 自訂）：** 內容上限 1 MiB，超過視為失敗。
- **FR-305-12 去重：** 同一事件中 `type`、`url`、`headers` 等欄位完全相同的 handler 只執行一次。
- **FR-305-13 沙箱：** HTTP hook 由 ommd 送出，不受 `sandbox.network` 限制。
- **FR-305-14 說明：** `ommd hooks` 與 usage.md 補上 HTTP 類型的範例、預設放行與 `onFailure` 的說明。

- **FR-305-15 使用 proxy 時的位址檢查（照 CC P1～P8）：**
  - 依 `HTTP_PROXY`、`HTTPS_PROXY`、`NO_PROXY`（含小寫）決定是否經 proxy。`https` 網址沒有 `HTTPS_PROXY` 時使用 `HTTP_PROXY`。
  - 網址的主機是 IP 時，不論是否經 proxy、是否列在 `NO_PROXY`，都先依 FR-305-10 檢查。
  - 網址的主機是名稱且經 proxy 時，本機不解析，以 CONNECT 把名稱交給 proxy，由 proxy 決定能否連線。此時無法檢查實際位址，usage.md 須說明，並建議以 `allowedHttpHookUrls` 限制。
  - 符合 `NO_PROXY` 而直接連線的名稱，照 FR-305-10 解析並檢查。
  - `localhost` 與 loopback 位址一律直接連線，不經 proxy。
  - proxy 拒絕或無法連線時視為 hook 失敗，不得改為直接連線。
  - proxy 網址中的帳號密碼不得出現在訊息與日誌。
- **FR-305-16 不支援的類型在載入時警告（ommd 自訂，PM 2026-12-23 核准）：**
  - 對象：CC 有而 ommd 尚未支援的類型，目前為 `prompt`、`agent`、`mcp_tool`；HTTP 執行功能尚未完成的版本也包含 `http`。支援後即移出清單。
  - 啟動時印一次，`-p` 印在 stderr，互動模式顯示在畫面。stdout 與 stream-json 不受影響。
  - 每個設定檔、事件、類型的組合一行，內容為：
    ```
    warning: <設定檔路徑>: hooks.<事件>: "<類型>" hooks are not supported by ommd and will not run (<n> hook(s)).
    ```
  - 該行所列的 hook 中，有設了 `onFailure: "block"` 且失敗時真的會擋下動作的，行尾才加上 ` Matching actions are blocked because onFailure is "block".`。會不會擋下依 REQ-145 判斷：
    - 目前只有 `PreToolUse` 符合；`Stop`、`Interrupt` 的 `onFailure` 無效，不加。日後新增的事件同樣依 REQ-145。
    - 因其他設定層或限制而不會執行的 hook 不算在內，不得因它加上這句（實作歸 D-177）。
    - 不加這句時，警告的其餘內容照印。
  - 執行時維持 REQ-145：視為 hook 失敗，預設放行，`"block"` 時擋下。
  - 來源涵蓋所有會載入 hook 的設定層（使用者、專案、local、`--settings`、managed）。hook 因設定而不載入時不警告（例 `--safe-mode`、`--setting-sources` 排除的層）。
  - 警告不印 hook 的內容（prompt、網址、標頭）。同檔的其他 hook 與 `permissions` 照常生效。
- **FR-305-17 不明的類型（照 CC）：** 不屬於 CC 五種類型的值（例 `"foo"`、非字串）視為設定錯誤，依 REQ-145 FR-145-07 處理：該 hook 不載入，警告附設定檔、欄位路徑與 `Unknown hook type`；事件為 PreToolUse 時，同檔的 `permissions` 不套用。沒有寫 `type` 時維持視為 `command`。

# 非功能需求（NFR）
- NFR-305-01：等待回應時，Ctrl+C 與 command hook 一樣可以中止。
- NFR-305-02：一個功能一個檔（AGENTS.md），HTTP 執行邏輯不放進 `hook.rs`；`HookCommand` 加欄位時測試放子模組檔。

# 驗收條件（AC）
隔離 HOME、假金鑰、本機模型 stub 與本機 hook stub，bypassPermissions；PreToolUse hook，模型要求 `touch a`。「執行」以檔案 `a` 是否存在判定。
- AC-305-01：stub 回空內容、204 → 執行；收到 1 個 POST，`Content-Type` 正確，內容含 `hook_event_name`、`tool_name: "Bash"`、`tool_input.command`、`session_id`、`cwd`。
- AC-305-02：回 `permissionDecision: "deny"` → 不執行，工具結果含理由。Stop 事件回 `decision: "block"` → 模型收到理由並繼續。
- AC-305-03：純文字、`[1]`、不合 schema、500 加 deny 內容、307、連線被拒、逾時（`timeout: 1`）各測一次 → 未設 `onFailure` 時執行；設 `"block"` 時不執行，訊息含網址與對應細節。307 的目標沒有收到請求。
- AC-305-04：`headers` 為 `Bearer $MY_TOKEN`、`${OTHER}`，`allowedEnvVars` 只有 `MY_TOKEN` → 前者展開，後者為空。加 `httpHookAllowedEnvVars: ["OTHER"]` → 兩者都為空。值含 CRLF → stub 沒有收到多出的標頭。
- AC-305-05：`allowedEnvVars` 含 `ANTHROPIC_AUTH_TOKEN`，假值 → stub 收到的標頭不含該值，stderr 有警告。以假值搜尋日誌與逐字稿為 0 筆（含 AC-305-04 的 `MY_TOKEN`）。
- AC-305-06：`allowedHttpHookUrls` 為不相符的樣式、`[]` → stub 收到 0 個請求，工具執行；加 `onFailure: "block"` → 不執行，訊息含 `allowedHttpHookUrls`。使用者層不符而專案層相符 → 收到請求。樣式 `http://127.0.0.1:*` 不符合 `http://127.0.0.1:1@<其他主機>/`。
- AC-305-07：`http://169.254.1.1/` 加 `"block"` → 立即擋下，訊息指出位址類別；`http://127.0.0.1` 與 `http://localhost` 正常。主機名稱解析到 169.254.0.0/16 的情況以單元測試注入解析結果驗證。
- AC-305-08：相同 handler 寫兩次 → stub 收到 1 個請求。`url` 為空字串 → hook 不載入並警告。
- AC-305-10（FR-305-15）：`HTTP_PROXY` 與 `HTTPS_PROXY` 指向記錄用的本機 proxy stub：
  - `http://169.254.1.1/`、`https://169.254.1.1/`、`http://[fe80::1]/`，以及前者列入 `NO_PROXY` → 都擋下，proxy 收到 0 個請求。
  - `http://sa-hook.invalid/`、`https://sa-hook.invalid/` → proxy 收到對應的 CONNECT，本機沒有 DNS 錯誤。只設 `HTTP_PROXY` 時，`https` 網址結果相同。
  - `http://127.0.0.1:<埠>`、`http://localhost:<埠>`，不設 `NO_PROXY` → hook stub 收到請求，proxy 沒有。
  - proxy 回 403，或 proxy 位址無法連線 → hook 失敗，hook stub 收到 0 個請求。proxy 網址含假帳密時，輸出與日誌搜尋不到。
- AC-305-11（FR-305-16）：使用者檔的 PreToolUse 有兩個 `prompt` hook，專案檔的 Stop 有一個 `mcp_tool` hook，各含假的標記字串：
  - `-p` → stderr 剛好兩行警告，分別含正確的設定檔、事件、類型與數量，不含標記字串；stdout 沒有警告；工具照常執行。互動模式畫面顯示同樣內容，多個回合後仍只有一次。
  - 其中一個 `prompt` hook 設 `onFailure: "block"` → 該行說明會擋下，符合的工具不執行。
  - Stop 的 `mcp_tool` hook 設 `onFailure: "block"` → 該行警告照印，但沒有 `Matching actions are blocked`；回合照常結束。
  - 同檔另有 command hook 與 `permissions.deny` → 兩者都照常生效。
  - 只有 `command` 與 `http` hook → 沒有警告。`--setting-sources` 排除使用者層 → 沒有使用者檔的警告。
- AC-305-12（FR-305-17）：PreToolUse 的 `type: "foo"` → stderr 含設定檔、`hooks.PreToolUse.0.hooks.0.type` 與 `Unknown hook type`；同檔 `permissions.allow` 不套用。省略 `type` 的 command hook 照常執行。
- AC-305-09：既有 command hook 的測試全部通過，行為不變。

# 不做
`mcp_tool`、`agent` 類型的執行（只警告，FR-305-16）；`prompt` 類型見 REQ-288。

# 已裁決（PM，2026-12-23）
- OQ-1：核准 FR-305-07，`SENSITIVE_ENV_VARS` 一律不展開。
- OQ-2：核准 FR-305-11，回應上限 1 MiB。

# 建議里程碑
High，v0.11.0，M，前置 SA-311（`onFailure`）。須與 D-075 同版出貨：D-075 之後 HTTP hook 由擋下改為無聲放行。來不及時至少先完成 FR-305-16 的警告。

# 變更紀錄
- 2026-12-23：FR-305-16 句尾的擋下說明只在 hook 失敗真的會擋下時才加，AC-305-11 補 Stop 一例（PM 要求；PR #692 已照此實作）。
- 2026-12-23：PM 採用（9bfe633a0），任務 SA-341。補 FR-305-15～17、AC-305-10～12 與 proxy 實測。
- 2026-12-23：初版（SA，官方文件巡檢，cc-changelog UPTODATE v2.1.356）。
