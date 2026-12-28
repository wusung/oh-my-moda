# REQ-327：企業網路設定（代理、自訂 CA、用戶端憑證）

**狀態：** PM 已採用（2026-12-24，fd41b3b76），OQ-1～OQ-3 全部裁決。
**來源：** https://code.claude.com/docs/en/network-config （2026-12-24 擷取）。實測：CC 2.1.357、ommd 0.10.0-rc.6，斷網命名空間、假金鑰、測試 CA、本機 stub。
**相關：** REQ-255（CA 憑證政策）、REQ-297 FR-297-10（專案層代理與憑證變數）、REQ-292（端點與金鑰）、REQ-305 FR-305-15（HTTP hook 的代理）、REQ-319 FR-319-14（MCP）、REQ-097／127（`/status`）。

# 功能描述
在使用代理、TLS 檢查設備、私有 CA 或雙向 TLS（mTLS）的網路中，ommd 能依與 Claude Code 相同的環境變數連線，設定錯誤時說明原因。

# 使用者故事
- 我的單位以私有 CA 簽發端點憑證。我設定 `NODE_EXTRA_CA_CERTS` 後就能連線，不必修改系統憑證庫。
- 我的端點要求用戶端憑證，我以環境變數提供憑證與私鑰。
- 我把代理網址打錯時，ommd 應該直接告訴我，而不是繞過代理連線。

# 現況與 Claude Code 行為
輸出存於 `sa-tmp/patrol-1224/net-cc.txt`、`net-om.txt`、`net2-cc.txt`、`net3-cc.txt`、`net3-om.txt`，測試程式為同目錄的 `net.py`、`net2.py`、`net3.py`。K1～K11 為 `net4-cc.txt`、`net4-om.txt`、`net4.py`，K5b、K5c 為 `net5-cc.txt`、`net5.py`；PM 的探針在 `/home/ubuntu/Workspace/ommd-sandbox/pa/socks/`。

| 編號 | 情境 | CC | ommd |
|---|---|---|---|
| T1 | 端點憑證由測試 CA 簽發，沒有設定 | 失敗，訊息建議設定 `NODE_EXTRA_CA_CERTS` | 失敗，只有 `invalid peer certificate: UnknownIssuer` |
| T2 | `NODE_EXTRA_CA_CERTS` 指向該 CA | 成功 | **失敗**，變數沒有作用 |
| T3 | `SSL_CERT_FILE` 指向該 CA | 成功 | TLS 與請求成功；結尾另有 S1 的問題 |
| T4 | `NODE_EXTRA_CA_CERTS` 是無法解析的檔案 | stderr 警告整個檔案被忽略，並說明格式要求；繼續執行 | 沒有警告 |
| T5 | 檔案不存在 | stderr 警告 `No such file or directory`；繼續執行 | 沒有警告 |
| T6 | 第一張憑證有效、第二張損壞 | 使用有效的憑證並警告；連線成功 | 失敗，沒有警告 |
| T7 | `CLAUDE_CODE_CERT_STORE=bundled` 加上 `NODE_EXTRA_CA_CERTS` | 成功 | 失敗 |
| T8 | `NODE_TLS_REJECT_UNAUTHORIZED=0` | 不驗證憑證，成功 | 仍驗證 |
| M0 | 端點要求用戶端憑證，沒有設定 | 失敗 | 失敗 |
| M1 | 設定憑證與私鑰 | 成功，端點收到該憑證 | **失敗** |
| M2 | 只設定憑證 | 失敗，訊息指出兩個變數 | 失敗，訊息沒有說明 |
| M3 | 私鑰加密，提供正確密碼 | 成功 | **失敗** |
| M4 | 密碼錯誤 | 失敗，訊息指出私鑰、憑證與密碼 | 失敗，訊息沒有說明 |
| P1 | `https` 端點，只設 `HTTP_PROXY` | 經代理 | **直接連線** |
| P2 | `http` 端點，只設 `HTTPS_PROXY` | 經代理 | **直接連線** |
| P3 | 兩個都設，指向不同代理 | `https`、`http` 端點都用 `HTTPS_PROXY` | 依端點協定選擇 |
| P4 | `NO_PROXY` 以空白分隔 | 不經代理 | **仍經代理** |
| P4b、P4c | `NO_PROXY` 以逗號分隔；列母網域 `test` | 不經代理 | 相同 |
| P5 | 代理沒有寫 `http://` | 經代理（`-p`，沒有終端） | 相同 |
| P6 | 代理網址無法解析 | 啟動時報錯並結束，exit 1；訊息有變數名，值以 `[REDACTED]` 取代 | **沒有警告，改為直接連線** |
| P7 | 代理網址含帳號密碼 | 送出 `Proxy-Authorization` | 相同 |
| P8 | 大小寫都設 | 使用小寫 | 使用大寫 |
| P9 | 只設 `ALL_PROXY` | 經代理 | 相同 |
| P10 | `HTTPS_PROXY=socks5://` | 失敗，`UnsupportedProxyProtocol` | 失敗，`unsupported scheme socks5` |
| L1 | loopback 端點，設有 `HTTPS_PROXY` | 經代理 | 相同 |
| L2 | `NO_PROXY=*` | 不經代理 | 相同 |
| L3 | `ALL_PROXY` 與 `HTTP_PROXY` 都設，`https` 端點 | 使用 `HTTP_PROXY` | 使用 `ALL_PROXY` |
| L4 | `CLAUDE_CODE_CERT_STORE=foo`，系統憑證庫含測試 CA | 成功，沒有警告 | 變數沒有作用 |
| L5 | 同上，值為 `bundled` | 失敗 | **變數沒有作用**，仍信任系統憑證庫 |
| L6 | 同上，值為 `system` | 成功 | 變數沒有作用 |
| K1～K3 | `ALL_PROXY` 或 `all_proxy` 為 `socks5://`，非本機的 `https`、`http` 端點 | 忽略該值，直接連線，沒有警告 | 失敗 |
| K10 | 同上，loopback 端點 | 同上 | 失敗 |
| K4 | `ALL_PROXY=socks5://`，另設 `HTTP_PROXY` | 使用 `HTTP_PROXY` | 失敗 |
| K5 | `ALL_PROXY` 無法解析 | 啟動時不結束；請求失敗（`ENOTFOUND`），沒有改為直接連線 | 直接連線 |
| K5b | K5 加上 `NO_PROXY` 涵蓋端點 | 直接連線，成功 | 未測 |
| K5c | K5 另設可用的 `HTTP_PROXY` | 使用 `HTTP_PROXY`，成功 | 未測 |
| K6、K11 | `HTTPS_PROXY` 或 `HTTP_PROXY` 為 `socks5://`，`https` 端點 | 第一次請求失敗 | K6 失敗；K11 直接連線 |
| K7 | K6 加上 `NO_PROXY` 涵蓋端點 | 直接連線 | 相同 |
| K8 | `HTTPS_PROXY=socks5://`，另設可用的 `ALL_PROXY` | 失敗，不改用 `ALL_PROXY` | 失敗 |
| K9 | `all_proxy` 與 `ALL_PROXY` 都設 | 使用小寫 | 使用大寫 |
| PM | `HTTPS_PROXY` 無法解析，`NO_PROXY` 涵蓋端點 | 啟動時報錯並結束 | 直接連線 |
| S1 | 端點送完 `message_stop` 後關閉連線，沒有送 TLS `close_notify` | 成功 | **失敗**，回覆沒有顯示，exit 1（T3、P3、P5、P7～P9、L3～L6） |

**原始碼（main，31adb4c63）：**
- `crates/oh-my-moda-model/src/tls.rs`：只讀系統憑證庫，且固定 `with_no_client_auth()`。
- 代理完全由 `reqwest` 預設規則決定。HTTP hook 另有自己的規則（`oh-my-moda-hooks/src/http/proxy.rs`）。
- `crates/oh-my-moda-cli/src/commands/usage/plan.rs:65`、`crates/oh-my-moda-agent/src/device_code_flow.rs:91` 直接建立 `reqwest` client，沒有使用 `tls.rs`，因此也沒有套用 REQ-255。
- `crates/oh-my-moda-model/src/anthropic/sse.rs` 的 `read_sse` 收到 `message_stop` 後仍讀到連線結束，造成 S1。

# 功能需求（FR）
## 共用
- **FR-327-01 單一入口：** ommd 自己發出的 HTTP 請求（模型、模型清單、用量、登入、MCP 等）都使用 `tls.rs` 的 client，套用本 REQ 的代理、CA 與用戶端憑證。上述兩處直接建立的 client 一併改用。
  - HTTP hook 的代理選擇維持 REQ-305 FR-305-15，不受 FR-327-07～10 影響。CA 與用戶端憑證仍適用。
  - 帶金鑰的請求維持 D-115 的重新導向限制。
- **FR-327-02 變數來源：** 環境變數與設定檔 `env` 都有效。專案層與 local 層依 REQ-297 FR-297-10：未信任時不用於 ommd 自己的請求。FR-327-05 的三個變數與 `CLAUDE_CODE_CERT_STORE` 加入該清單。

## CA 憑證
- **FR-327-03 `NODE_EXTRA_CA_CERTS`：** 檔案內所有 PEM 憑證加入信任清單，不取代系統憑證庫。
  - 有憑證無法解析：使用其餘憑證，stderr 警告一次。
  - 沒有任何可用憑證、檔案不存在或無法讀取：stderr 警告一次，說明原因與格式要求（PEM），繼續執行。
  - 加入的憑證同樣受 REQ-255 的 CA 政策限制。
- **FR-327-04 `CLAUDE_CODE_CERT_STORE`：** 以逗號分隔的 `bundled`、`system`，預設 `bundled,system`。`bundled` 是隨執行檔附帶的 Mozilla 憑證。只選 `system` 但系統沒有可用憑證時，使用 `bundled`。無法辨識的值略過，沒有剩下有效值時使用預設（L4）。略過時 stderr 警告一次（ommd 自訂：CC 沒有警告）。

## 用戶端憑證
- **FR-327-05 mTLS：** `CLAUDE_CODE_CLIENT_CERT`、`CLAUDE_CODE_CLIENT_KEY` 是 PEM 檔案路徑，`CLAUDE_CODE_CLIENT_KEY_PASSPHRASE` 是加密私鑰的密碼。端點要求時送出憑證。
  - 只設其中一個、檔案無法讀取、憑證與私鑰不相符或密碼錯誤：寫 debug log；連線失敗時，錯誤訊息指出要檢查的變數。
  - 密碼比照金鑰，不傳給 Bash、hooks、MCP、`statusLine` 等子程序（D-116）；兩個路徑變數照常傳遞。（CC 未測）
- **FR-327-06 憑證輪替：** 模型請求因連線層錯誤失敗（連線重設、TLS 交握失敗）時，重新讀取兩個檔案；內容有變且相符時，以新憑證重試該請求。新檔案無法使用時保留原憑證。`CLAUDE_CODE_DISABLE_MTLS_RELOAD_ON_STALE_CONNECTION=1` 關閉此行為。（文件；未實測）
  - 只在 REQ 既有重試規則允許重試時重送，已輸出內容後不重送。

## 代理
- **FR-327-07 選擇：** 依 `https_proxy`、`HTTPS_PROXY`、`http_proxy`、`HTTP_PROXY` 的順序，使用第一個非空的值，不分端點是 `http` 或 `https`。四者都沒有時使用 `all_proxy`、`ALL_PROXY`。兩者都設時使用小寫。（文件；P1～P3、P8、P9、L3、K9）
- **FR-327-08 `NO_PROXY`：** 以逗號或空白分隔，`*` 表示全部。項目涵蓋該網域與子網域。loopback 端點沒有例外，要直接連線須列入 `NO_PROXY`（L1）。
- **FR-327-09 格式錯誤：** 代理網址無法解析時，不得改為直接連線。錯誤訊息含變數名稱與正確格式，不含變數的值。沒有協定的 `主機:連接埠` 視為 `http://`。
  - `https_proxy`、`HTTPS_PROXY`、`http_proxy`、`HTTP_PROXY`：啟動時以 exit 1 結束，不送出任何請求，`NO_PROXY` 涵蓋端點時也一樣。
  - `all_proxy`、`ALL_PROXY`：啟動時不結束，只有請求要經過它時才失敗（K5）。`NO_PROXY` 涵蓋端點，或前四個變數已有值時不受影響（K5b、K5c）。
- **FR-327-10 不支援的協定：** 只支援 `http`、`https` 代理。網址可解析但為其他協定（例如 `socks5`）時，不在啟動時結束：
  - `all_proxy`、`ALL_PROXY`：略過該值，視同沒有設定，端點是否為本機都相同（K1～K4、K10）。stderr 警告一次，說明變數名稱與支援的協定（ommd 自訂：CC 沒有警告）。
  - 其餘四個變數：只有請求要經過該代理時才失敗，不改用其他變數，也不改為直接連線。錯誤訊息含變數名稱與支援的協定。`NO_PROXY` 涵蓋端點時正常連線。（K6～K8、K11）
  - 訊息都不含變數的值。

## 診斷
- **FR-327-11 錯誤訊息：** 憑證驗證失敗時，除原因外，提示可用 `NODE_EXTRA_CA_CERTS` 或系統憑證庫加入私有 CA。
- **FR-327-12 debug log：** 記錄載入的 CA 檔、用戶端憑證與私鑰的路徑，以及失敗原因。
- **FR-327-13 `/status`：** 有設定時顯示 `Proxy`、`mTLS client cert`、`mTLS client key`、`Additional CA cert(s)`。代理網址的帳號密碼以 `***` 取代。

## 串流結尾
- **FR-327-14：** 收到 `message_stop` 後即視為回覆完成，不等連線關閉；之後的讀取錯誤不影響結果。收到帶 `stop_reason` 的 `message_delta` 之後才中斷，視為回覆完成；在那之前中斷，依 REQ-168 FR-168-27、FR-168-28 處理（D-109）。

# 非功能需求（NFR）
- NFR-327-01：任何輸出與 log 都不得含私鑰內容、私鑰密碼、代理帳號密碼。
- NFR-327-02：四個目標平台都能建置，不得引入 OpenSSL（SA-261）。

# 驗收條件（AC）
以執行時產生的測試 CA、本機 TLS stub 與代理 stub 驗收，隔離 HOME、假金鑰，不連外網。非 loopback 主機用 `endpoint.test`，由代理 stub 轉到本機。

- AC-327-01（FR-03）：T2 → exit 0，stdout 有回覆。T6 → 成功且 stderr 有一次警告。T4、T5 → 連線失敗，stderr 有對應警告；同樣的設定連到系統憑證庫信任的端點 → 成功。
- AC-327-02（FR-03）：`NODE_EXTRA_CA_CERTS` 指向未標示 CA 的自簽憑證，端點使用它簽發的憑證 → 失敗（REQ-255 不變）。
- AC-327-03（FR-04）：`SSL_CERT_FILE` 指向測試 CA → 成功；再加 `CLAUDE_CODE_CERT_STORE=bundled` → 失敗；再加 `NODE_EXTRA_CA_CERTS` → 成功。值為 `foo` → 有警告，行為與未設定相同。
- AC-327-04（FR-05）：M1、M3 → 成功，stub 記錄到用戶端憑證的主體名稱。M0、M2、M4 → 失敗；M2、M4 的訊息含變數名稱，不含密碼。
- AC-327-05（FR-05）：設定三個變數後，Bash 工具執行 `env` → 沒有 `CLAUDE_CODE_CLIENT_KEY_PASSPHRASE`，有兩個路徑變數。
- AC-327-06（FR-06）：互動會話第 1 輪成功後，stub 改為只接受新憑證，並在同一路徑替換檔案 → 第 2 輪成功。設定關閉變數 → 第 2 輪失敗。只替換憑證、不替換私鑰 → 不當機，保留原憑證。
- AC-327-07（FR-07）：P1、P2、P9 → 代理收到請求。L3 → 只有 `HTTP_PROXY` 的代理收到。P3 → 兩種端點都只有 `HTTPS_PROXY` 的代理收到。P8 → 只有小寫變數的代理收到。
- AC-327-08（FR-08）：P4、P4b、P4c 與 `NO_PROXY=*` → 代理收到 0 個請求。端點為 `localhost` 且設有代理 → 代理收到請求；加上 `NO_PROXY=localhost` → 0 個。
- AC-327-09（FR-09、10）：`-p` 執行，代理網址都含假帳號密碼；所有輸出都不得出現帳號密碼。
  - P6，以及 P6 加上 `NO_PROXY` 涵蓋端點 → exit 1，端點與代理都收到 0 個請求，stderr 有變數名稱。P5 → 經代理。
  - K5（`http`、`https` 端點各一次）→ exit 1，端點與代理都收到 0 個請求，訊息含 `ALL_PROXY` 與正確格式。K5b → 成功，直接連線。K5c → 成功，只有 `HTTP_PROXY` 的代理收到。`ALL_PROXY` 無法解析時，互動模式仍能啟動到提示框。
  - K1、K2、K10 → 成功，端點直接收到請求，stderr 恰有一次警告，含 `ALL_PROXY`。K4 → 只有 `HTTP_PROXY` 的代理收到。
  - K6、K8、K11 → exit 1，端點與兩個代理都收到 0 個請求，訊息含對應的變數名稱。K7 → 成功，直接連線。
  - `HTTPS_PROXY=socks5://` 下執行不發出請求的命令（`ommd --version`、互動模式啟動到提示框）→ 正常，不報錯。
- AC-327-10（FR-01）：設定 `HTTPS_PROXY` 與 `NODE_EXTRA_CA_CERTS` 後，模型請求、模型清單、`ommd usage` 的方案查詢、`ommd mcp list` 的健康檢查都經過代理且 TLS 成功。HTTP hook 的 REQ-305 既有測試全部通過。
- AC-327-11（FR-02）：專案層 `env` 設定 FR-327-05 的變數與 `CLAUDE_CODE_CERT_STORE`：未信任的 `-p` → 不用於模型請求；已信任 → 套用。
- AC-327-12（FR-11～13）：T1 的訊息含 `NODE_EXTRA_CA_CERTS`。debug log 有 CA 與憑證的路徑。`/status` 顯示四列，代理帳號密碼為 `***`；都沒設定時不顯示這四列。
- AC-327-13（FR-14）：TLS stub 送完 `message_stop` 後直接關閉 TCP → `-p` exit 0 且有回覆，只有 1 次模型請求。stub 送完 `message_stop` 後保持連線 10 秒 → 2 秒內完成。收到帶 `stop_reason` 的 `message_delta` 之後、`message_stop` 之前關閉 → exit 0 且有回覆，只有 1 次模型請求；在那之前關閉 → 依 AC-168-34～40 判定。

# 開放問題
PM 2026-12-24 都依建議採用。

| 編號 | 問題 | 裁決 |
|---|---|---|
| OQ-1 | `NODE_TLS_REJECT_UNAUTHORIZED=0`（T8）是否支援 | **不支援**。它讓任何中間人取得金鑰，而 `NODE_EXTRA_CA_CERTS` 已能處理私有 CA。設定時在 stderr 說明一次。屬 ommd 自訂的較嚴格行為，PM 已核准。 |
| OQ-2 | 環境變數是否另提供 `OMMD_*` 名稱 | 不提供。`NODE_EXTRA_CA_CERTS` 是通用名稱；`CLAUDE_CODE_*` 沿用 REQ-184 對 CC 相容變數的處理。 |
| OQ-3 | `ALL_PROXY` 無法解析時，是否也適用 FR-327-09（啟動時結束） | CC 啟動時不結束，而是在請求時失敗，也不改為直接連線（K5）。**建議：** 照 CC，`ALL_PROXY` 只在請求要經過它時報錯；`HTTPS_PROXY` 等四個變數維持啟動時結束。已寫入 FR-327-09。 |

# 分批建議
| 批 | 內容 | 理由 |
|---|---|---|
| 1 | FR-327-14 | 改動小，影響任何經過 TLS 檢查設備的使用者；可單獨列為缺陷 |
| 2 | FR-327-01～04、07～12 | 代理與 CA |
| 3 | FR-327-05、06、13 | mTLS 與 `/status` |

# 不在範圍
OpenTelemetry 匯出的憑證（REQ-162）、`CLAUDE_CODE_PROCESS_WRAPPER`、NTLM／Kerberos 代理、WebSocket 的代理（REQ-190 OQ-7）、`CLAUDE_CODE_GZIP_REQUEST_BODIES`（ommd 不壓縮請求）。

# 變更紀錄
- 2026-12-24：依 OQ-3 裁決修訂 FR-327-09，AC-327-09 補 K5、K5b、K5c。
- 2026-12-24：修訂 FR-327-10 與 AC-327-09，不支援的協定不在啟動時結束；補測 K1～K11；記錄裁決。
- 2026-12-24：初版。
- 2026-12-29：D-109 依 PR #913 已合入行為（213ceacbd，以 REQ-168 AC-168-40 為準）：FR-327-14 與 AC-327-13 改為收到帶 `stop_reason` 的 `message_delta` 之後才中斷視為回覆完成，在此之前中斷依 FR-168-27、FR-168-28 與 AC-168-34～40 判定。
