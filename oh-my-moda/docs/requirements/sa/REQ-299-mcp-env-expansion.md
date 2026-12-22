# REQ-299：MCP 設定的 `${VAR}` 展開

**狀態：** 待 PM 採用（SA，2026-12-23）。**任務：** D-151，High，v0.11.0，與 D-116 同版。
**相關：** D-116（子程序移除金鑰）、REQ-115（`deniedMcpServers`）、REQ-295（`allowedMcpServers`）、REQ-292（端點與金鑰）、REQ-297（設定檔的 `env`）、REQ-066（`mcp` 子命令）。

# 功能描述
MCP 伺服器設定可用 `${VAR}`、`${VAR:-default}` 引用環境變數，不必把金鑰明文寫進設定檔。送往遠端主機的欄位不得帶出使用者的憑證。

# 現況（ommd）
- `args`、`env` 原樣傳給伺服器（PM 實測，v0.9.0-rc.7、v0.10.0-rc.2）。
- 讀碼：
  - 展開只存在於政策比對（`denied_mcp.rs` 的 `expand_env()`），未設與空字串都換成空字串或預設值，與 CC 不同。
  - 會話只連線 stdio 伺服器；只有 `url` 的伺服器會被拒絕，錯誤訊息印出 `url`（`oh-my-moda-mcp/src/client.rs`）。目前只有健康檢查與 `mcp login` 會用到 `url`。
  - 健康檢查沒有送出設定的 `headers`（`commands/mcp/health.rs`）。
  - 核准詢問只顯示名稱、`command`（或 `url`）與 `args`，不顯示 `env` 與 `headers`（`session_load.rs`）。

# Claude Code 行為
**文件：** https://code.claude.com/docs/en/mcp 「Environment variable expansion in `.mcp.json`」、https://code.claude.com/docs/en/managed-mcp 「Environment variables in `serverCommand` and `serverUrl` entries」。
**實測：** CC 2.1.355，2026-12-23，隔離 HOME、假金鑰、斷網、本機 stub。stdio 由伺服器寫下收到的 `argv` 與環境，遠端由 stub 記錄路徑與標頭。

## 語法
`V1=one`、`EMPTY=`（空字串）、`NEST='${V1}'`，`UNSET` 未設。`args` 與 `env` 的結果相同。

| # | 寫法 | 結果 | 依據 |
|---|---|---|---|
| C1 | `${V1}`、`x${V1}y` | `one`、`xoney` | 文件、實測 |
| C2 | `${UNSET}` | 保留原文 `${UNSET}`，照樣載入 | 文件、實測 |
| C3 | `${UNSET:-dflt}`、`${UNSET:-}`、`${UNSET:-a:-b}` | `dflt`、空字串、`a:-b` | 文件（第一項）、實測 |
| C4 | `${EMPTY}`、`${EMPTY:-dflt}` | 都是空字串 | 文件、實測 |
| C5 | `$V1`、`${V1`（未閉合）、`${}`、`${ V1 }`、`${1X:-d}`、`${V-1:-d}` | 都保留原文 | 實測 |
| C6 | `${V1-d}`、`${UNSET:=d}`、`${V1:+z}` | 都保留原文，不支援其他 shell 語法 | 實測 |
| C7 | 巢狀 `${UNSET:-${V1}}` | `${V1}`：預設值到第一個 `}` 為止，不再展開 | 實測 |
| C8 | `${NEST}`（值內含 `${V1}`） | `${V1}`，不再展開 | 實測 |
| C9 | `$${V1}`、`\${V1}` | `$one`、`\one`，沒有跳脫寫法 | 實測 |
| C10 | `env` 的鍵名、標頭名稱內的 `${V1}` | 不展開 | 實測 |
| C11 | 值含空白 | 仍是同一個參數，不拆開 | 實測 |

## 變數來源
| # | 項目 | 結果 | 依據 |
|---|---|---|---|
| C20 | 使用者層、`--settings`、managed 的 `env` | 參與展開，蓋過 shell 的同名變數；managed 優先於使用者層 | 實測 |
| C21 | 專案層的 `env` | **不參與**，即使資料夾已信任：shell `T=shell`、專案層 `T=pset`，`${T}` 得到 `shell`。伺服器行程的環境則是 `pset`。user、local、project 三種 scope 的伺服器相同 | 實測 |
| C22 | 伺服器自己的 `env` | 不參與展開，也不互相引用 | 實測 |
| C23 | user、local、project、`--mcp-config` | 都展開 | 實測 |

## 遠端伺服器的憑證類變數
| # | 項目 | 結果 | 依據 |
|---|---|---|---|
| C30 | `url`、`headers`（HTTP、SSE、WebSocket） | 憑證類變數一律為空，不論有沒有設定；忽略預設值。沒有警告，debug log 寫出名稱 | 文件、實測 |
| C31 | 變數名稱的大小寫 | 不分大小寫，`anthropic_api_key` 也為空 | 實測 |
| C32 | `ANTHROPIC_BASE_URL` | 照常展開；值內含帳號密碼時為空 | 文件、實測 |
| C33 | 清單外的名稱（`API_KEY`、`GITHUB_TOKEN`、`OPENAI_API_KEY`、`AWS_ACCESS_KEY_ID`） | 照常展開 | 文件（`API_KEY`）、實測 |
| C34 | 以自訂名稱存放同一個值 | 照常展開 | 文件、實測 |
| C35 | stdio 的 `command`、`args`、`env` | 憑證類變數照常展開 | 實測 |

## 顯示與寫入
| # | 項目 | 結果 | 依據 |
|---|---|---|---|
| C40 | `mcp list`、`mcp get` | 顯示 `${VAR}`。寫有預設值時**只顯示 `${VAR}`**，不顯示預設值 | 文件、實測 |
| C41 | 缺少變數 | `mcp list` 結尾警告 `Missing environment variables: UNSET`，含設定檔與伺服器名稱；`mcp get` 不顯示 | 文件、實測 |
| C42 | 連線錯誤 | 不含展開後的值 | 文件、實測 |
| C43 | debug log | **含**展開後的 `url` | 實測 |
| C44 | `mcp add`、`mcp add-json` | 設定檔保留原文，包括預設值 | 實測 |
| C45 | 核准畫面 | **只顯示伺服器名稱**，不顯示指令、網址與引用的變數（單一 stdio、單一 HTTP、兩個同時，三種都測） | 實測 |

## 政策比對
stub 網址為 `B`，`ANTHROPIC_API_KEY=FAKE-B`。

| # | 項目 | 結果 | 依據 |
|---|---|---|---|
| C50 | deny `B/${UNSET}` | 只擋寫成 `B/${UNSET}` 的伺服器，不擋 `B/`。`serverCommand` 相同 | 實測 |
| C51 | deny `B/`；deny `B/e` | 前者不擋 `B/${UNSET}`；後者擋 `B/e${EMPTY:-zz}`（空字串算已設定） | 實測 |
| C52 | deny `B/`，伺服器 `B/${ANTHROPIC_API_KEY}` | 擋下：伺服器端以空值比對，與實際連線相同 | 實測 |
| C53 | deny `B/${ANTHROPIC_API_KEY}` | 同時擋 `B/` 與 `B/FAKE-B`：規則端的空值與實際值都比對 | 實測 |
| C54 | deny `serverCommand` 含 `${ANTHROPIC_API_KEY}` | 以實際值比對 | 實測 |

# 功能需求（FR）
- **FR-299-01 適用欄位**：`command`、`args`、`env` 的值、`url`、`headers` 的值。鍵名與標頭名稱不展開。適用所有來源：user、local、project、`--mcp-config`、外掛，以及日後支援的 managed 伺服器。（C10、C23）
- **FR-299-02 語法**：變數名稱為 `[A-Za-z_][A-Za-z0-9_]*`，只支援 `${VAR}` 與 `${VAR:-default}`。（C1～C9、C11）
  - 預設值到第一個 `}` 為止。展開只做一次，結果不再展開。
  - 不符合語法的文字一律保留原文，不報錯。
  - 未設且沒有預設值：保留原文，照樣載入。空字串算已設定，不用預設值。
- **FR-299-03 變數來源**：ommd 的啟動環境，加上使用者層、`--settings`、managed 層設定檔的 `env`；同名時依 REQ-297 FR-297-02。（C20～C22）
  - 專案層與 local 層的 `env` 永遠不參與，SA-320 完成後也一樣。
  - D-145 完成前，只有啟動環境。
  - 伺服器自己的 `env` 不參與。
- **FR-299-04 stdio 伺服器**：`command`、`args`、`env` 照常展開，包括憑證類變數（PM 裁決）。順序為：移除繼承的金鑰（D-116），再套用展開後的 `env`。未在 `env` 寫明的金鑰仍不傳入。
- **FR-299-05 遠端伺服器的憑證類變數**：`url`、`headers` 中，下表的變數一律讀成空字串，不論有沒有設定，並忽略預設值；名稱不分大小寫。不顯示警告，debug log 寫出伺服器與變數名稱。（C30～C34）

  | 來源 | 名稱 |
  |---|---|
  | CC：自身憑證 | `ANTHROPIC_API_KEY`、`ANTHROPIC_AUTH_TOKEN`、`ANTHROPIC_CUSTOM_HEADERS`、`ANTHROPIC_IDENTITY_TOKEN`、`ANTHROPIC_IDENTITY_TOKEN_FILE`、`CLAUDE_CODE_OAUTH_TOKEN`、`CLAUDE_CODE_OAUTH_REFRESH_TOKEN`、`CLAUDE_CODE_OAUTH_SCOPES`、`CLAUDE_CODE_MESSAGING_TOKEN`、`CLAUDE_CODE_CLIENT_CERT`、`CLAUDE_CODE_CLIENT_KEY`、`CLAUDE_CODE_CLIENT_KEY_PASSPHRASE`、`CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR`、`CLAUDE_CODE_OAUTH_TOKEN_FILE_DESCRIPTOR`、`CLAUDE_CODE_WEBSOCKET_AUTH_FILE_DESCRIPTOR`、`CLAUDE_TRUSTED_DEVICE_TOKEN`、`MCP_CLIENT_SECRET` |
  | CC：雲端供應商 | `ANTHROPIC_AWS_API_KEY`、`ANTHROPIC_FOUNDRY_API_KEY`、`ANTHROPIC_FOUNDRY_AUTH_TOKEN`、`AWS_BEARER_TOKEN_BEDROCK`、`AWS_SECRET_ACCESS_KEY`、`AWS_SESSION_TOKEN`、`AWS_CONTAINER_AUTHORIZATION_TOKEN`、`AWS_CONTAINER_CREDENTIALS_FULL_URI`、`AWS_WEB_IDENTITY_TOKEN_FILE`、`AZURE_CLIENT_SECRET`、`AZURE_CLIENT_CERTIFICATE_PATH`、`AZURE_CLIENT_CERTIFICATE_PASSWORD`、`AZURE_PASSWORD`、`AZURE_FEDERATED_TOKEN_FILE`、`GOOGLE_APPLICATION_CREDENTIALS`、`GOOGLE_OAUTH_ACCESS_TOKEN`、`CLOUDSDK_AUTH_ACCESS_TOKEN` |
  | CC：代理與套件庫 | `HTTP_PROXY`、`HTTPS_PROXY`、`ALL_PROXY`、`NPM_TOKEN`、`NODE_AUTH_TOKEN`、`PYPI_TOKEN`、`TWINE_USERNAME`、`TWINE_PASSWORD`、`PIP_INDEX_URL`、`PIP_EXTRA_INDEX_URL`、`UV_INDEX_URL`、`UV_EXTRA_INDEX_URL`、`UV_DEFAULT_INDEX`、`UV_PUBLISH_TOKEN`、`UV_PUBLISH_PASSWORD`、`POETRY_PYPI_TOKEN_*`、`POETRY_HTTP_BASIC_*_PASSWORD`、`CARGO_REGISTRY_TOKEN`、`CARGO_REGISTRIES_*_TOKEN`、`GEM_HOST_API_KEY`、`COMPOSER_AUTH` |
  | CC：CI 與其他 | `ACTIONS_ID_TOKEN_REQUEST_TOKEN`、`ACTIONS_ID_TOKEN_REQUEST_URL`、`ACTIONS_RUNTIME_TOKEN`、`DEFAULT_WORKFLOW_TOKEN`、`OVERRIDE_GITHUB_TOKEN`、`INPUT_ANTHROPIC_API_KEY`、`SSH_SIGNING_KEY`、`VAULT_TOKEN`、`GIT_CONFIG_PARAMETERS`、`OTEL_*` |
  | **ommd 自訂** | `MODA_API_KEY`、`OMMD_API_KEY`、`OMMD_AUTH_TOKEN`、`OMMD_REMOTE_KEY`、`OMMD_REMOTE_KEYS`，以及 `OMD_API_KEY`、`OMD_AUTH_TOKEN`、`OMD_REMOTE_KEY`、`OMD_REMOTE_KEYS` |

  - CC 沒有公開完整清單。CC 各列是以約 600 個名稱逐一實測的結果；含 `*` 的項目各只測了一個名稱（`OTEL_*` 測了多個），前綴寫法是推論。
  - CC 另外把 `CLAUDE_CODE_RESUME_*` 等續接用的變數也讀成空值。它們不是憑證，ommd 不納入。
  - D-116 移除清單的每個名稱都必須在本表內，以測試保證；日後新增金鑰變數時兩邊一起涵蓋。
  - `ANTHROPIC_BASE_URL`、`OMMD_BASE_URL`、`MODA_ENDPOINT` 照常展開；值內含帳號密碼時讀成空字串。後兩者為 ommd 自訂。
- **FR-299-06 同一份展開結果**：政策比對、健康檢查、`mcp login`、會話連線使用同一個展開函式與同一份結果。`denied_mcp.rs` 不再自行展開伺服器端的值。規則端依 REQ-115 FR-115-12。
- **FR-299-07 健康檢查**：遠端伺服器送出展開後的 `headers`；stdio 使用展開後的 `command`、`args`、`env`。
- **FR-299-08 顯示**：`mcp list`、`mcp get`、`/mcp`、連線與啟動錯誤、會話內回給模型的錯誤，都只顯示設定的寫法，不顯示展開後的值。
  - 寫有預設值時只顯示 `${VAR}`（C40）。預設值可能含機密。
  - 底層錯誤文字含有展開後的 `url` 或 `command` 時，須先移除。
  - debug log 同樣不得含展開後的值（ommd 自訂，比 CC 嚴格；C43）。
- **FR-299-09 缺少變數的警告**：`mcp list` 與 `/mcp` 列出設定檔、伺服器與變數名稱。會話啟動時寫入 debug log。憑證類變數依 FR-299-05 不警告。（C41）
- **FR-299-10 核准畫面**（ommd 自訂；CC 只顯示名稱，C45）：核准專案 `.mcp.json` 伺服器時，顯示未展開的原文：`command`、`args`、`env`、`url`、`headers`，並另列一行引用的環境變數名稱。
  - 理由：核准後伺服器就能取得它引用的金鑰，使用者須在核准前看得到。
  - 預設值也要顯示，因為 `${X:-指令}` 會決定實際執行的內容。
  - 引用的變數屬於 FR-299-05 的清單時，標示為金鑰；用在 `url`、`headers` 時註明「不會送出」。
  - 控制字元與換行以跳脫形式顯示，避免設定檔偽造畫面。內容過長時換行，不得截斷。
- **FR-299-11 寫入**：`mcp add`、`add-json`、`add-from-claude-desktop` 與其他會改寫設定檔的操作都保留原文。成功訊息也只顯示原文。（C44）
- **FR-299-12 `MCP_CLIENT_SECRET`**：加入 D-116 的移除清單。`ommd mcp add`、`mcp login` 自己讀取不受影響；MCP 伺服器的 `env` 明寫 `${MCP_CLIENT_SECRET}` 時照給。

# 非功能需求（NFR）
- NFR-299-01：展開函式只有一份，放在獨立模組，輸入為字串與變數來源，可單元測試。
- NFR-299-02：展開不執行指令、不讀檔案、不使用網路。
- NFR-299-03：展開後的值不得寫入設定檔、會話紀錄或背景工作的狀態檔。

# 驗收條件（AC）
**共同要求：** 隔離 HOME、假金鑰、本機 stub。stdio 伺服器寫下收到的 `argv` 與環境；遠端 stub 記錄路徑與標頭。除非寫明，以 `ommd mcp list` 觸發。

## 展開
- AC-299-01（FR-299-02）：C1～C9、C11 的每個寫法各放在 `args` 與 `env` → 結果與表相同。
- AC-299-02（FR-299-01）：stdio 的 `command` 寫 `${PY}`、`${NOCMD:-python3}` → 啟動成功。遠端的 `url` 寫 `http://${HOSTP}/${V1}`、標頭寫 `<${V1}>` → stub 收到 `/one`、`<one>`。`env` 鍵名與標頭名稱含 `${V1}` → 不展開。
- AC-299-03（FR-299-01）：user、local、已核准的 project、`--mcp-config`（以 `ommd -p` 測）四種來源的 stdio 伺服器都收到展開後的值。`ommd -p` 會話內呼叫工具，與健康檢查收到的值相同。
- AC-299-04（FR-299-03）：shell `T=shell`，專案層與 local 層 `env` 各設 `T=pset` → `${T}` 為 `shell`；資料夾已信任與未信任各一次。D-145 完成後另測：使用者層、`--settings`、managed 的 `T` → 蓋過 shell。
- AC-299-05（C22）：伺服器 `env` 設 `OWN=x`、`REF=${OWN}` → `REF` 收到 `${OWN}`。

## 憑證
- AC-299-06（FR-299-04）：啟動環境設 D-116 清單的每個變數（假值）。
  - stdio 伺服器的 `env` 寫 `"K": "${MODA_API_KEY}"`、`"ANTHROPIC_API_KEY": "${ANTHROPIC_API_KEY}"` → 收到這兩個假值，其他金鑰變數都不存在。
  - 沒有寫 `env` 的伺服器 → 清單內的變數都不存在。
- AC-299-07（FR-299-05）：FR-299-05 表中每個名稱各寫進標頭 `<${NAME}>` 與 `<${NAME:-d}>`，已設與未設各一次 → stub 都收到 `<>`，stdout、stderr 沒有警告。含 `*` 的名稱各取一個實例。小寫的 `moda_api_key`、`https_proxy` 相同。
- AC-299-08（FR-299-05）：`url` 寫 `?k=${MODA_API_KEY}&t=${MY_TOKEN}` → stub 收到 `?k=&t=<假值>`。debug log 有 `MODA_API_KEY` 這個名稱，沒有任何假值。
- AC-299-09（C32、C33）：`${API_KEY}`、`${GITHUB_TOKEN}` 照常展開。`OMMD_BASE_URL=http://127.0.0.1:<port>` → `${OMMD_BASE_URL}` 照常展開；改為 `http://u:p@127.0.0.1:<port>` → 空字串。`MODA_ENDPOINT`、`ANTHROPIC_BASE_URL` 相同。
- AC-299-10（FR-299-12）：啟動環境設 `MCP_CLIENT_SECRET` → Bash、hook、`statusLine`、stdio MCP、健康檢查、外掛安裝命令六種子程序都沒有這個變數；`ommd mcp add … --client-id x` 仍能取得它，不詢問。

## 顯示與寫入
- AC-299-11（FR-299-08）：假值 `MY_TOKEN=FAKE-D`，預設值 `DFLT-S`。伺服器各一：連線成功、連線遭拒、網址無效、指令不存在，都引用 `${MY_TOKEN}` 與 `${UNSET:-DFLT-S}`。`mcp list`、`mcp get`、`ommd -p` 的 stdout、stderr、stub 收到的模型請求與 `--debug-file` → 都不含 `FAKE-D`、`DFLT-S`；`mcp list` 顯示 `${MY_TOKEN}`、`${UNSET}`。
- AC-299-12（FR-299-09）：`${UNSET}` → `mcp list` 警告含設定檔、伺服器名稱與 `UNSET`。`${UNSET:-d}`、`${EMPTY}` 與遠端的 `${MODA_API_KEY}` → 沒有警告。
- AC-299-13（FR-299-10）：互動模式（pty），未核准的 `.mcp.json`。
  - stdio 伺服器：`command` 為 `${X:-python3}`，`args` 含 `${MY_TOKEN}`，`env` 含 `${MODA_API_KEY}` → 核准前畫面顯示這些原文與三個變數名稱，`MODA_API_KEY` 標示為金鑰；沒有任何假值，伺服器尚未啟動。
  - 遠端伺服器：標頭 `Bearer ${MODA_API_KEY}` → 顯示原文，註明不會送出。
  - `args` 含 `ESC[2J` 與換行 → 以跳脫形式顯示，畫面沒有被清除。
- AC-299-14（FR-299-11）：`T=tv`，`mcp add` 以 `-e K='${T}'`、參數 `${T}`、`--header 'X-1: ${T:-d}'` 新增，`add-json` 以 `url` 含 `${T:-d}` 新增 → 設定檔逐字保留，不含 `tv`；之後 `mcp remove` 另一個伺服器，其餘項目仍是原文。

## 政策
- AC-299-15（FR-299-06，C50～C54）：managed `deniedMcpServers`，每列單獨執行。

  | 規則 | 不出現的伺服器 | 仍出現的伺服器 |
  |---|---|---|
  | `B/${UNSET}` | `B/${UNSET}` | `B/` |
  | `B/` | `B/`、`B/${ANTHROPIC_API_KEY}`、`B/${MODA_API_KEY}` | `B/${UNSET}` |
  | `B/tv`、`B/${T}` 各一次 | `B/tv`、`B/${T}` | `B/ok` |
  | `B/df` | `B/df`、`B/${UNSET:-df}` | `B/ok` |
  | `B/e` | `B/e`、`B/e${EMPTY:-zz}` | `B/ok` |
  | `B/${MODA_API_KEY}`（已設假值 `FAKE-C`） | `B/`、`B/FAKE-C`、`B/${MODA_API_KEY}` | `B/ok` |
  | `serverCommand ["false","${UNSET}"]` | 相同寫法 | `["false",""]` |

  另以 `ommd -p` 確認第 3 列：被擋的 stdio 等價伺服器沒有啟動。
- AC-299-16：REQ-115 AC-115-09、AC-115-11 全部仍通過。

# 待裁決（PM）
- **OQ-1（專案層 `env`）：** 交接單寫「專案層 `env` 不得影響展開，直到 SA-320 完成」。CC 實測是永遠不影響（C21），所以 FR-299-03 寫成 SA-320 之後也不影響。建議照 CC。
- **OQ-2（debug log）：** CC 的 debug log 含展開後的網址（C43）。SA 建議 ommd 不寫出（FR-299-08），因為 debug log 常附在回報中。
- **OQ-3（核准後的修改）：** 核准以伺服器名稱記錄。專案日後修改 `.mcp.json`、改為引用 `${MODA_API_KEY}` 時，不會再次詢問。SA 建議本項照 CC，不加重新詢問，使用文件提醒；理由是已核准的 stdio 伺服器本來就能以使用者權限執行任意程式。若要補強，建議另立任務。

# 行為變更（須寫進 changelog）
- MCP 設定中的 `${VAR}`、`${VAR:-default}` 開始展開。設定中原本就要傳遞 `${…}` 字面文字、且該變數已設定的使用者會受影響，沒有跳脫寫法。
- 遠端伺服器的 `url`、`headers` 引用上表憑證時得到空值；要交給遠端伺服器的憑證，請存成自訂名稱的變數。
- `deniedMcpServers` 比對未設的變數時保留原文，不再當成空字串；空字串不再改用預設值。
- 子程序不再繼承 `MCP_CLIENT_SECRET`。

# 建議里程碑
開放線 v0.11.0，High／M。前置 D-116（PR #636）。FR-299-01～12 建議同一張單；遠端連線的 `url`、`headers` 目前只由健康檢查與 `mcp login` 使用，日後實作 HTTP 傳輸時直接沿用。

# 變更紀錄
- 2026-12-23：初版（SA，依 handoff/D-151-mcp-env-expand-sa.md）。
