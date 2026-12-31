# REQ-409：`CLAUDE_CODE_SUBPROCESS_ENV_SCRUB`（SA-430）

SA 2027-01-01。自 D-368 分出。依據：https://code.claude.com/docs/en/env-vars 「What the subprocess environment scrub removes」。實測 CC 2.1.358（`-p`，bwrap 斷網、假值）：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-430/out/`（`cc-2.1.358.txt`、`cc-shim.txt`、`cc-names.txt`）。

實測限制：啟用後 CC 把 `Bash` 包進 `bwrap`，在測試沙盒內無法再建 namespace（D-368 時 `Bash` 沒有紀錄的原因，錯誤為 `bwrap: No permissions to create a new namespace`）。`Bash` 的結果以放在 `PATH` 前面的假 `bwrap` 取得：它記錄參數後不建 namespace 直接執行。所以 `Bash` 的環境內容是實測，namespace 效果只看參數與文件。

## 現況
ommd 沒有這個開關。金鑰類 `SENSITIVE_ENV_VARS`（`crates/oh-my-moda-config/src/env.rs:116`）本來就不傳給第三方子程序；自訂標頭、一般憑證變數照傳（REQ-303 D-368 段）。

## CC 行為
值 `1` 或 `true` 啟用，`0` 不啟用。`Bash`、hook、stdio MCP server 三者結果相同：

| 類別 | 例 | 處理 |
|---|---|---|
| 模型憑證與標頭 | `ANTHROPIC_API_KEY`、`ANTHROPIC_CUSTOM_HEADERS`、`OMMD_API_KEY` | 移除 |
| 名稱像憑證 | `TOKEN`、`*_TOKEN`、`TOKEN_*`、`*_KEY`、`KEY_*`、`APIKEY`、`*_SECRET`、`SECRET_*`、`PASSWORD`、`*_PASSWD`、`*_PWD`、`*_PASS`、`*_PASSPHRASE`、`*_PRIVATE_KEY`、`*_CREDENTIAL(S)`、`*_AUTH`、`*_COOKIE`、`*_PAT`、`*_DSN`（不分大小寫） | 移除 |
| 特定名稱 | `AWS_ACCESS_KEY_ID`、`AWS_SESSION_TOKEN`、`GOOGLE_APPLICATION_CREDENTIALS`、`SSH_AUTH_SOCK`、`KUBECONFIG`、`CLAUDE_CONFIG_DIR` | 移除 |
| 看來像但保留 | `FOO_TOKENS`、`MAX_THINKING_TOKENS`、`PWD_X`、`AUTHOR`、`FOO_SESSION` | 保留 |
| 值含憑證 | 網址帶 `user:pw@` 或 `:pw@`、查詢字串 `token=`、PEM 私鑰、JWT | 移除 |
| 套件來源網址 | `PIP_INDEX_URL`、`NPM_CONFIG_REGISTRY` 帶帳密 | 保留網址、去掉帳密 |
| 不辨識的值 | 名稱無特徵的 `ghp_…`、`sk-ant-…`、`AKIA…`、`Bearer …`；`https://u@host` | 保留 |
| 明確保留 | `GITHUB_TOKEN`、`GH_TOKEN`、`HTTP(S)_PROXY`（含帳密）、`GIT_CONFIG_*` | 保留 |

- settings `env` 提供的憑證變數同樣移除。
- MCP 設定檔裡該 server 自己的 `env` 照給（使用者明確指定）。
- CC 程序本身仍用原值呼叫模型（實測標頭照送）。
- 權限：以 `--permission-mode bypassPermissions` 啟動時被改回預設模式，stderr 印 `⚠ Permission mode forced to default — CLAUDE_CODE_SUBPROCESS_ENV_SCRUB is set (allowed_non_write_users hardening). Declare allowedTools explicitly, or set CLAUDE_CODE_SUBPROCESS_ENV_SCRUB=0 to opt out`。
- Linux：`Bash` 以 `bwrap` 執行，含 `--unshare-pid`、`--unshare-user`、`--cap-drop ALL`、根目錄唯讀、工作目錄與 `/tmp` 可寫；不隔離網路。無法建 namespace 時命令失敗（不退回未隔離執行）。

## 功能需求
- FR-409-01：`CLAUDE_CODE_SUBPROCESS_ENV_SCRUB` 為 `1`／`true` 時，`Bash`（含背景與 `!`）、hook、stdio MCP server 依上表清理環境；未設或 `0` 時行為不變。`!`、背景 `Bash`、statusline、`headersHelper` 是否同樣處理 CC 未實測，預設一併清理。
- FR-409-02：`OMMD_*` 別名與其對應名稱同樣處理。
- FR-409-03：清理只作用在子程序環境，不改 ommd 自身行程。
- FR-409-04：啟用時繞過權限的啟動方式改回預設模式並印上述警告（變數名照印）。
- FR-409-05：Linux／WSL2 上 `Bash` 於獨立 PID namespace 執行（沿用 REQ-073 的沙盒機制）；建不起來時命令失敗並說明原因。非 Linux 只清環境。

## 驗收條件
- AC-409-01：設 `NPM_TOKEN`、`DB_PASSWORD`、`ANTHROPIC_CUSTOM_HEADERS`、`MY_PLAIN`，啟用後三種子程序只看得到 `MY_PLAIN`；假端點仍收到標頭。對照：值 `0` → 四者都在。
- AC-409-02：上表每一類各取一例核對移除／保留／改寫；`FOO_TOKENS` 保留與 `FOO_TOKEN` 移除成對。
- AC-409-03：MCP 設定 `env` 指定的 `X_TOKEN` 該 server 看得到；同名變數只在 shell 時看不到。
- AC-409-04：啟用並帶 bypass 旗標 → 警告一行，需核准的命令在 `-p` 不執行。對照：不啟用 → 執行。
- AC-409-05：啟用時，`Bash` 內看不到 ommd 行程的 `/proc/<pid>` 目錄（`test -d /proc/<ommd pid>` 失敗）；對照：同一環境不設旗標（且沒有另外啟用沙盒）時該目錄存在。不以 `environ` 可否讀取判定：ommd 已設 `PR_SET_DUMPABLE=0`（`cli/src/proc_privacy.rs:15`），不設旗標時本來就讀不到。

## 待決事項
- OQ-409-1（PM）：是否照 CC 一併做 FR-409-04、05，或只清環境。預設：照 CC 全做。
- OQ-409-2（PM）：名稱樣式是否比上表更嚴（例如移除無特徵名稱但值像 `ghp_…` 者）。預設：照 CC，不加嚴。

## 相依與規模
REQ-303（D-368）、REQ-073（沙盒）、REQ-297（settings `env`）。M；Medium。

> 2027-01-01（sa，lead 指正）：AC-409-05 的對照改為 `/proc/<pid>` 目錄是否存在。
