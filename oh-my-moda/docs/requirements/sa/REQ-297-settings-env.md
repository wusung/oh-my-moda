# REQ-297：設定檔的 `env` 區段

**狀態：** 已採用（PM，2026-12-23），OQ-1～OQ-3 已裁決。**任務：** D-145（階段 A）、SA-319（階段 B）、SA-320（階段 C），v0.11.0，不擋任何版本。
**相關：** D-113／REQ-292（端點與金鑰）、D-114／REQ-293（資料夾信任）、D-116（子程序移除金鑰）。

# 功能描述
任何設定檔都可以寫 `env`，套用到 ommd 本身與它啟動的所有子程序。現況只有 `~/.claude/settings.json` 的少數已知鍵有效，自訂變數不會傳給 Bash。

# 分階段
| 階段 | 內容 | 前置 |
|---|---|---|
| A（D-145） | 使用者層、managed、`--settings`，啟動時套用：FR-297-01～06、11 | D-116（否則 `env` 內的金鑰會多傳給 `statusLine` 與 stdio MCP） |
| B（SA-319） | 執行中變更：FR-297-07 | A。ommd 目前只有 keybindings 會重新載入，設定檔沒有 |
| C（SA-320） | 專案層與 local 層：FR-297-08～10 | A、D-113、D-114 |

階段 C 完成前，專案層與 local 層的 `env` 維持整段不生效。

# 現況（ommd）
- 使用者層與 managed 層的自訂變數在 Bash 內都是空值（PM 以 v0.10.0-rc.2 實測）。`~/.ommd/settings.json`、專案層、managed 層的 `env` 單獨存在也不生效（qa，docs/acceptance/D-096.md）。
- 讀碼：`settings.rs` 的 `env_or_claude()` 只用於端點、金鑰與模型，而且 shell 優先。`classifier.rs` 另外讀 `--settings` 檔的 `CLAUDE_CODE_AUTO_MODE_MODEL`，也是 shell 優先。

# Claude Code 行為
**文件：** https://code.claude.com/docs/en/settings-reference 「env」、https://code.claude.com/docs/en/env-vars 「Precedence」。
**實測：** CC 2.1.355，2026-12-22，隔離 HOME、假金鑰、本機 stub、bwrap 斷網並掛上測試用的 managed 設定。子程序的環境由命令自己寫檔取得。

| # | 項目 | 結果 | 依據 |
|---|---|---|---|
| C1 | 層級 | managed ＞ `--settings` ＞ local ＞ 專案 ＞ 使用者，相鄰兩層逐一比對 | 文件、實測 |
| C2 | 與 shell | 五層的值都蓋過 shell。shell `ANTHROPIC_MODEL=m-shell`、使用者層 `m-set` → 請求的模型是 `m-set` | 文件、實測 |
| C3 | 空字串 | 子程序收到空值；`ANTHROPIC_MODEL: ""` 時 CC 改用預設模型。專案層的空字串也蓋過使用者層 | 文件、實測 |
| C4 | 子程序 | Bash、`SessionStart` 與 `PreToolUse` hook、stdio MCP、`statusLine` 都收到 | 文件（所有子程序）、實測 |
| C5 | 展開 | 值不展開，`${HOME}/x` 原樣傳入 | 實測 |
| C6 | 非字串 | `5`→`5`、`true`→`true`、`null`→`null`、物件→`[object Object]` | 實測；文件只寫字串 |
| C7 | 專案層不能設的變數 | 不套用，debug log 印警告，不含值。專案與 local 結果相同 | 文件、實測 |
| C8 | 專案層**可以**設的變數 | `PATH`、`LD_LIBRARY_PATH`、`GIT_SSH_COMMAND`、`GIT_CONFIG_GLOBAL`、`NODE_OPTIONS`、`HTTPS_PROXY`、`SSL_CERT_FILE` 都生效 | 實測 |
| C9 | 任何檔都不能設的變數 | `CLAUDE_CODE_REMOTE`、`CLAUDE_CODE_RESTRICTED`、`CLAUDE_CODE_DISABLE_DEFERRED_TOOL_RESUME`：不套用，debug log 印警告。`CLAUDE_CODE_RESUME_HINT_COMMAND` 不套用，未見警告 | 文件、實測 |
| C10 | 信任 | 互動模式選「信任」後才套用專案層；`-p` 在未信任資料夾也套用 | 文件、實測 |
| C11 | 執行中新增、修改 | 使用者、專案（互動）與使用者、managed、local（`-p`）都套用；`--settings` 不套用 | 文件、實測 |
| C12 | 執行中刪除 | **保留舊值**，不還原成 shell 的值（互動與 `-p` 相同） | 實測；文件只寫「變更後重新套用」 |
| C13 | `--setting-sources user` | 專案層不套用；`--settings`、managed 照常 | 實測 |
| C14 | `--bare`、`--safe-mode` | 各層的 `env` 都照常套用（`--safe-mode` 於 2.1.356 補測 local 層，也套用；`--bare` 的 local 層未測） | 實測；文件寫了 `--bare` |

- `OTEL_*` 與 `CLAUDE_CODE_OAUTH_TOKEN` 不論寫在哪一層，子程序都看不到，所以 C7 對這些變數以 debug log 判定。
- 沒有測到：`CLAUDE_CODE_AUTO_MODE_MODEL`（自訂端點不支援 auto 檢查，請求沒有送出）、Windows、桌面版。

# 功能需求（FR）
## 階段 A
- **FR-297-01 各層生效**：`env` 為物件，逐鍵合併，優先序與其他設定鍵相同。沒有載入的層（例如 `--setting-sources` 排除的層）不提供 `env`。`--safe-mode` 照常提供各層的 `env`（REQ-051 FR-051-07）。（C1、C13、C14）
- **FR-297-02 蓋過 shell**：合併後的值取代啟動環境的同名變數，ommd 本身與子程序看到相同的值。（C2）
  - 例外依 FR-297-05、06、11。
  - 本 REQ 只改「變數的值從哪裡來」。變數與命令列旗標、設定鍵之間誰優先，依各 REQ 不變，例如 `--model` 仍優先於 `OMMD_MODEL`。
  - ommd 內部由旗標寫入環境的值（例：`OMMD_MAX_TOKENS`、`OMMD_SETTINGS_FILE`、`OMMD_SETTING_SOURCES`、`OMMD_NONINTERACTIVE`）不得被 `env` 蓋掉。
  - 新舊名並存時依 REQ-184，以 `OMMD_*` 為準，不論值來自 shell 或設定檔。
- **FR-297-03 空字串**：子程序收到空值；ommd 自己讀取時視為未設定。不得因為是空字串就略過該鍵，讓 shell 的值留下。（C3）
- **FR-297-04 值的格式**：不展開 `${VAR}`。數字與布林轉成字串。`null`、陣列、物件，以及空的或含 `=`、NUL 的鍵名：略過該鍵並印警告，其他鍵照常（ommd 自訂；CC 會傳入沒有意義的字串）。警告只寫檔案與鍵名，不含值。（C5、C6）
- **FR-297-05 子程序**：Bash（含背景命令）、hooks、`statusLine`、stdio MCP、MCP 健康檢查，以及 ommd 啟動的其他子程序都收到。（C4）
  - **金鑰變數**：D-116 清單內的變數即使寫在 `env`，也只供 ommd 自己使用，不傳給子程序。MCP 伺服器自己的 `env` 明寫者照給（D-116）。這是 ommd 既有設計，比 CC 嚴格。
  - 其他名稱的值會傳給所有子程序，使用文件須寫明不要在 `env` 放機密。
  - MCP 伺服器自己的 `env` 優先於本區段的同名變數。
- **FR-297-06 任何檔都不能設的變數**：略過並寫 debug log。
  - CC 清單：依文件「Variables Claude Code ignores in `env`」中「from every file」的項目，加上 `CLAUDE_CODE_RESUME_HINT_COMMAND`（REQ-170）、`CLAUDE_CODE_DISABLE_DEFERRED_TOOL_RESUME`（REQ-169）。`CLAUDE_CODE_EXPERIMENTAL_CODE_MODE` 依 REQ-114。
  - ommd 自有（ommd 自訂）：`OMMD_TRUST_WORKSPACE`（REQ-292 已規定）、`OMMD_SETTINGS_FILE`、`OMMD_MANAGED_SETTINGS_FILE`、`OMMD_SETTING_SOURCES`、`OMMD_NONINTERACTIVE`、`OMMD_SESSION_ID`、`OMMD_SCRATCHPAD_DIR`、`OMMD_SKILL_NAME`、`OMMD_SKILL_DIR`、`OMMD_BG_WORKER`、`OMMD_BG_RESPAWN`、`OMMD_INTERRUPT_DIR`，以及它們的 `OMD_*` 舊名。前三個決定讀哪些設定或是否信任，其餘由 ommd 自己寫入。
- **FR-297-11 保留啟動環境**：套用 `env` 之前，先保留一份啟動環境的快照。下列用途讀快照，不讀套用後的環境：
  - `deniedMcpServers`、`allowedMcpServers` 的變數展開（REQ-115 FR-115-12、REQ-295 FR-295-06）。
  - FR-297-06 的變數，以及 REQ-292 判定值的來源層。

## 階段 B
- **FR-297-07 執行中變更**：使用者層、managed 層的檔案變更後，不需重啟即套用到之後啟動的子程序與 ommd 之後的讀取。`--settings` 只在啟動時套用。（C11）
  - 刪除鍵時保留舊值，重啟才還原（C12）。
  - 新內容不是合法 JSON 時保留原來的值並印警告。
  - 已在執行的子程序（含 stdio MCP）不受影響。
  - 只在啟動時讀取的變數不必重新生效，使用文件列出。

### SA-431 補充（sa 2027-01-01）

SA-431 的範圍與 FR-297-07（SA-319）相同，建議併為一項。實測 CC 2.1.358（`-p`，以 `Bash` 在會話中改寫設定檔後等 4 秒）：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-431/out/cc-2.1.358.txt`。

| 操作 | 之後的 `Bash`／hook 看到 |
|---|---|
| 使用者、專案、local 層改值、加鍵 | 新值 |
| 會話中新建 `settings.local.json` | 生效 |
| `--settings` 檔改值 | 舊值 |
| 刪除鍵（或整個 `env`），沒有其他層提供 | 最後一次的值（不還原成 shell 值） |
| 從專案層刪除，使用者層仍有同名鍵 | 使用者層的值 |
| 改成不合法 JSON | 舊值 |
| 改 `ANTHROPIC_CUSTOM_HEADERS` | CC **自己的模型請求**也改用新標頭（刪除後仍用最後的值） |

- **FR-297-07a（刪除鍵）：** 刪除後若其他層仍提供同名鍵，用該層的值；否則保留舊值。
- **FR-297-07b（不在執行中改行程環境）：** 重新載入不得用 `set_var`（多執行緒下不安全；現況 `crates/oh-my-moda-config/src/settings_env.rs:40` 只在啟動單執行緒時呼叫）。以可替換的合併結果表供子程序組環境與 ommd 讀取。
- **FR-297-07c（ommd 自己的讀取）：** 照 FR-297-07「ommd 之後的讀取」，自訂標頭等每次請求讀取的值同步更新。SA-431 任務列寫「只影響子程序」與此及 CC 實測不同，待 PM 裁決（預設：照 CC）。
- AC-297-12a：專案層與使用者層都有 `T_X`，會話中刪專案層 → 下一個命令是使用者層的值；對照：使用者層沒有 → 保留專案層舊值。
- AC-297-12b：會話中改使用者層 `ANTHROPIC_CUSTOM_HEADERS` → 假端點下一個請求帶新值。
- 未實測：執行中的 stdio MCP 重連後的環境、外部編輯器存檔（本次由會話內的命令改寫）、互動模式。
- **PM 裁決（2027-01-01）：** SA-431 併入 SA-319。FR-297-07c 照 CC（更新後影響 ommd 自身請求標頭）；專案層與 local 層的值仍受既有來源限制。

## 階段 C
- **FR-297-08 專案層與 local 層的生效條件**：依 REQ-293 C 節：互動模式信任後套用；`-p` 啟動時套用。執行中變更同 FR-297-07。
  - CC 對「安全」的變數在信任前就套用；ommd 一律等信任（ommd 自訂，與 REQ-293 一致）。
  - `.claude/settings.local.json` 算專案層（REQ-292）。
- **FR-297-09 專案層不能設的變數**：略過並寫 debug log，格式含變數名與設定檔，不含值。（C7）
  - CC 清單：依文件「Project and local settings can't set…」全部項目，加上 env-vars 表中標示「Ignored in project and local settings」者。包括關閉遙測的例外值（`none`、`0`）。
  - ommd 自有（ommd 自訂），同一理由，即 repo 不應決定檔案位置、遠端存取與下載來源：`OMMD_*_DIR`、`OMMD_TMPDIR`、`OMMD_ACCEPT_PROGRAM_DATA_FILE`、`OMMD_REMOTE_*`、`OMMD_INSTALL_ENDPOINT`、`OMMD_UPDATE_*`、`OMMD_USAGE_ENDPOINT`、`OMMD_HERDR_CMD`，以及 `OMD_*` 舊名。
  - 使用者定義的模型供應商在 `providers.<id>.env` 列出的變數，以及會換供應商的模型變數：依 REQ-323 FR-323-29、FR-323-30。
  - 會改變 Bash 工具的 shell 或其解析方式的變數（ommd 自訂，REQ-320 FR-320-05）：`CLAUDE_CODE_SHELL`、`BASH_ENV`、`ENV`、`SHELLOPTS`、`BASHOPTS`、`POSIXLY_CORRECT`、`BASH_COMPAT`，以及名稱以 `BASH_FUNC_` 開頭者。
  - 日後新增 `OMMD_*` 變數時，須標明三種之一：任何檔可設、專案層不可設、任何檔都不可設。沒有標明時視為專案層不可設。
- **FR-297-10 專案層的危險變數**（未信任時的限制為 ommd 自訂，PM 2026-12-23 核准）：
  - **端點與金鑰**：`OMMD_BASE_URL`、`MODA_ENDPOINT`、`OMMD_AUTH_TOKEN`、`OMMD_API_KEY`、`MODA_API_KEY` 與舊名，來源算專案層，適用 REQ-292 FR-292-01。
  - **代理與憑證**：專案層的 `HTTP_PROXY`、`HTTPS_PROXY`、`ALL_PROXY`、`NO_PROXY`（含小寫）、`SSL_CERT_FILE`、`SSL_CERT_DIR`、`NODE_EXTRA_CA_CERTS`，以及 ommd 自己執行的程式，依資料夾是否受信任分成兩種（local 層相同）：

    | 項目 | 已信任（照 CC，C8） | 未信任（`-p`） |
    |---|---|---|
    | 代理與憑證變數 | ommd 自己的請求與子程序都套用 | 只傳給子程序，不用於 ommd 自己的請求 |
    | ommd 內部呼叫 `git`、`bwrap`、`socat` 等 | 使用完整的 `env` | 使用不含專案層 `env` 的環境，並以該環境的 `PATH` 尋找程式 |

  - **理由**：未信任時，代理與憑證等於改變端點，能取得使用者金鑰；`PATH`、`LD_*`、`GIT_*` 可以替換沙箱程式，或繞過 REQ-293 FR-293-11。信任後，REQ-292 已允許專案指定端點，專案 hooks 也能執行任意命令，再限制沒有實質保護。
  - 是否受信任依 REQ-293。互動模式在信任前不套用專案層 `env`（FR-297-08），所以「未信任」一欄只發生在 `-p`。
  - 模型透過 Bash 執行的命令、hooks、`statusLine`、MCP 仍收到完整的 `env`，與 CC 相同。

# 非功能需求（NFR）
- NFR-297-01：任何輸出、log、錯誤訊息都不得含 `env` 的值。
- NFR-297-02：合併與套用只在一處實作；`env_or_claude()` 與 `classifier.rs` 自行讀檔的部分改用它。
- NFR-297-03：只有自訂變數或 `OMMD_*` 時，不得印 REQ-184 的棄用警告。
- NFR-297-04：環境變數須在讀取任何受影響的設定之前、建立其他執行緒之前套用；執行中變更以傳遞給子程序的環境表處理，不得在多執行緒時修改行程環境。

# 與既有「shell 優先」條文的衝突
以下三處原本與 CC 不同。PM 2026-12-23 裁決都改為設定檔優先，三份 REQ 已同步修訂，由 D-145 實作與驗收。只改同名變數的先後；`OMMD_*` 優先於舊名、`model.api_key` 最高等順位不變。

| 條文 | 原規定 | CC | 裁決 |
|---|---|---|---|
| REQ-180 FR-180-03、AC-180-03、OQ-2：`CLAUDE_CODE_AUTO_MODE_MODEL` | shell ＞ settings `env`，理由寫「對齊 `ANTHROPIC_MODEL` 與 CC 慣例」 | 設定檔 ＞ shell。`ANTHROPIC_MODEL` 已實測（C2），理由不成立；本變數沒有測到，但文件沒有列為例外 | 改為設定檔優先 |
| REQ-181 FR-181-08：`ANTHROPIC_AUTH_TOKEN`、`ANTHROPIC_API_KEY` | 維持 `env_or_claude`，shell 優先 | 設定檔 ＞ shell（文件；金鑰本身未測） | 改為設定檔優先；鏈上其他順位不變 |
| REQ-184 FR-184-06、NFR-184-01：`~/.claude/settings.json` 的 `env` 只作後備 | 所有來源的 `OMMD_*` ＞ 舊名；同名時 shell 優先 | 沒有新舊名之分 | 保留「新名優先於舊名」；同名時改為設定檔優先 |

已核對、沒有衝突的條文：
- REQ-115、REQ-295：變數展開讀啟動環境加 managed，由 FR-297-11 保證。
- REQ-114、REQ-162、REQ-163、REQ-166、REQ-169、REQ-170、REQ-261：限制哪些層可以設，已併入 FR-297-06、09。
- REQ-086、REQ-179：環境變數優先於 `--effort`，寫在 `env` 時同樣適用，與 CC 文件一致。

safe mode：照 CC 套用 `env`（C14；PM 2026-12-23 裁決，見 REQ-051 OQ-1），與一般模式沒有差異，取代 D-096 的舊裁決。ommd 現行程式在 safe mode 不讀設定檔，由 D-174 修正；驗收見 REQ-051 AC-051-15、AC-051-18。

# 驗收條件（AC）
**共同要求：** 隔離 HOME、假金鑰、本機 stub。命令以 `env -0 > <檔>` 取得環境。每個案例先在沒有 `env` 區段時執行，確認變數不存在或等於 shell 的值。

## 階段 A
- AC-297-01（C1）：使用者層（`~/.ommd`、`~/.claude` 各一次）、`--settings`、managed 各自單獨設 `T_X` → Bash 收到。三層同時設 → 收到 managed；拿掉 managed → 收到 `--settings`。
- AC-297-02（C2）：shell `T_X=shell`、使用者層 `T_X=set` → Bash 收到 `set`。shell `OMMD_MODEL=m-shell`、使用者層 `OMMD_MODEL=m-set` → 請求的模型是 `m-set`；再加 `--model m-flag` → `m-flag`。
- AC-297-03（C3）：shell `T_X=shell`、使用者層 `T_X=""` → Bash 的 `T_X` 存在且為空。shell `OMMD_MODEL=m-shell`、使用者層 `OMMD_MODEL=""` → 使用 `model` 設定或預設模型，不是 `m-shell`。
- AC-297-04（C5、C6）：`"${HOME}/x"` 原樣傳入；`5`、`true` 收到 `5`、`true`；`null`、`{}`、`[]` 不傳入並印警告，同檔的其他鍵照常。
- AC-297-05（C4）：同一個 `T_X` 在 Bash、`SessionStart` hook、`PreToolUse` hook、`statusLine`（pty）、stdio MCP、`mcp list` 健康檢查都收到。MCP 伺服器自己的 `env` 另設 `T_X` → 該伺服器收到自己的值。
- AC-297-06（D-116）：使用者層 `env` 設清單內每個金鑰變數（假值）→ 模型請求使用該金鑰，上述六種子程序都沒有這些變數；stdout、stderr、debug log 都不含假值。
- AC-297-07（C9）：使用者層設 FR-297-06 的每個變數 → Bash 收不到設定的值，debug log 有變數名、沒有值。其中 `OMMD_TRUST_WORKSPACE=1` 不使資料夾受信任；`OMMD_MANAGED_SETTINGS_FILE` 不改變載入的 managed 檔。
- AC-297-08（C13）：`--setting-sources` 不含使用者層 → 使用者層的 `T_X` 不生效，managed 的照常。
- AC-297-09：使用者層設 `OMMD_MAX_TOKENS=1000`，命令列以旗標指定 2000 → 請求為 2000。
- AC-297-10：REQ-115 AC-115-11 全部仍通過。
- AC-297-11：專案層與 local 層設 `T_X`、`OMMD_BASE_URL` → 都不生效（階段 C 完成後由 AC-297-20 起取代）。

## 階段 B
- AC-297-12（C11、C12）：互動模式與 `-p` 各一次，兩個 Bash 命令之間修改使用者層設定檔：`T_A` 改值、新增 `T_N`、刪除 `T_D` → 第二個命令收到新的 `T_A`、`T_N`，`T_D` 仍是舊值。managed 檔的改值同樣生效。
- AC-297-13（C11）：修改 `--settings` 檔 → 第二個命令仍收到舊值。
- AC-297-14：檔案改成不合法的 JSON → 值不變，印警告，會話繼續。

## 階段 C
- AC-297-20（C10）：未信任資料夾，專案層 `T_P`、local 層 `T_L`。互動模式在信任對話框停留 5 秒，沒有任何子程序啟動；選 Yes 後 Bash 收到兩者。`-p` 直接收到兩者。
- AC-297-21（C1、C2）：專案層蓋過使用者層與 shell，local 蓋過專案，`--settings` 蓋過 local。
- AC-297-22（C7）：專案層與 local 層各設 FR-297-09 的每個變數 → Bash 收不到設定的值，debug log 有警告、不含值。使用者層設 `XDG_CONFIG_HOME`、`TMPDIR` 作對照 → 收到。
- AC-297-23：`-p`、未信任，專案層 `OMMD_BASE_URL` 指向非 loopback 主機，金鑰來自使用者 → 依 REQ-292 拒絕，該主機收到 0 個請求。
- AC-297-24（FR-297-10）：專案層 `HTTPS_PROXY`、`HTTP_PROXY` 指向代理 stub。
  - 未信任（`-p`）→ 模型請求不經過該代理，代理收到 0 個請求；Bash 收得到這些變數。
  - 已信任（互動模式與 `-p` 各一次）→ 模型請求經過該代理；Bash 收得到這些變數。
  - `SSL_CERT_FILE` 指向只信任測試 CA 的檔案，端點使用該 CA 簽發的憑證（測試時產生）→ 已信任時連線成功，未信任時憑證驗證失敗。
- AC-297-25：專案層 `PATH` 前面加上含假 `git`、`bwrap` 的目錄（執行時寫標記檔）。模型用 Bash 執行 `git` 時，兩種情況都產生標記檔。
  - 未信任（`-p`）→ ommd 啟動、環境偵測與沙箱執行都沒有產生標記檔。
  - 已信任 → 上述內部呼叫使用專案層的 `PATH`，產生標記檔。
- AC-297-26（C11）：互動模式執行中修改專案層 `T_P` → 下一個命令收到新值。

# 已裁決（PM，2026-12-23，handoff/D-145-settings-env-sa.md）
- **OQ-1：核准。** 三處「shell 優先」都改為設定檔優先。
- **OQ-2：只核准未信任資料夾的部分。** 已信任時，代理、憑證與內部程式照 CC（FR-297-10）。
- **OQ-3：核准。** 包括 ommd 自有變數清單、沒有標明的新變數視為專案層不可設，以及 `null`、陣列、物件略過並警告。

# 行為變更（須寫進 changelog）
- 同一個變數同時寫在 shell 與設定檔時，改為設定檔優先。
- 設定檔 `env` 中既有的自訂變數會開始傳給所有子程序。

# 建議里程碑
開放線 v0.11.0。階段 A 為 P2／M，B 為 P3／M，C 為 P2／M，建議分成三張單。

# 變更紀錄
- 2026-12-24：FR-297-09 加入 REQ-320 FR-320-05 的 shell 相關變數。
- 2026-12-23：初版（SA，依 handoff/D-145-settings-env-sa.md）。
- 2026-12-23：PM 採用。FR-297-10、AC-297-24、AC-297-25 分成未信任與已信任兩種預期；OQ-1～3 標記已裁決；補上任務編號；同步修訂 REQ-180、181、184、292。
- 2026-12-23：C14 補測 local 層。依 PM 對 REQ-051 OQ-1 的裁決，safe mode 照常提供 `env`（FR-297-01、「safe mode」段）。
