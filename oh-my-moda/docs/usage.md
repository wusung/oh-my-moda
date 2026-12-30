# ommd 使用指南

> v0.11.0 目前只有候選版 v0.11.0-rc.1，尚未完成驗收。文中「v0.11.0 起」的內容都包含這個候選版。

## 計畫模式（Plan Mode）

計畫模式讓模型在修改程式碼前先研究、製定計畫，經使用者核准後才開始編輯。這對應 Claude Code 的 plan mode 語義，完整規格見 [REQ-203-plan-mode](../docs/requirements/sa/REQ-203-plan-mode.md)。

### 進入計畫模式

- `/plan` 斜線命令：在互動 session 中切換開關（plan ↔ manual）。
- `--permission-mode plan` CLI 旗標：啟動時直接進入 plan mode。
- `EnterPlanMode` 內建工具：模型可呼叫進入 plan mode（已在 plan mode 時為冪等 no-op）。

### 計畫模式下的行為

- 唯讀工具（Read / Glob / Grep / Fs 讀操作）照常執行，供模型探索程式庫。
- 寫入工具（Write / Edit）不執行也不詢問，本會話的計畫檔與暫存目錄（scratchpad）除外；非唯讀的 Bash 依一般權限規則。完整說明見根目錄 `docs/usage.md` 的「計畫模式（SA-203）」（v0.12.0 起，D-314）。

### 提交計畫與核准

模型準備好後呼叫 `ExitPlanMode(plan)`：

1. 計畫以 markdown 寫入 `~/.moda/plans/<session-id>-<seq>.md`（目錄 0700、檔案 0600）。
2. 可由 `permissions.plansDirectory` 設定項覆寫寫入目錄（預設 `~/.moda/plans`）。
3. 互動 TTY 下顯示審批選單：
   - `accept-auto`：核准並切換到 AcceptEdits 模式。不建議選用，請改選 `accept-manual`：AcceptEdits 可能未經核准就執行命令、寫入工作目錄以外的檔案或刪除檔案（D-134、D-135、D-140）。
   - `accept-manual`：核准並切換到 Manual 模式（逐項核准）。
   - `keep-planning`：不核准，維持 plan mode，將使用者回饋回傳給模型。
4. 核准後 session 權限模式立即切換，後續編輯呼叫走一般權限閘門。

非互動（`-p` / `--print`）下不彈出審批 UI，計畫內容直接作為程序輸出，退出碼 0。

### 設定項

| 設定項 | 類型 | 預設值 | 說明 |
|---|---|---|---|
| `permissions.mode` | string | `"manual"` | 權限模式：manual / plan / accept / auto / ...（不建議使用 accept，原因同上方 `accept-auto`）；`auto` 與 `bypassPermissions` 在專案層設定檔不生效（D-117） |
| `permissions.plansDirectory` | string | `"~/.moda/plans"` | 計畫檔寫入目錄 |

`showClearContextOnPlanAccept` 與 `useAutoModeDuringPlan` 在此批次未實作（見 REQ-203 OQ-7），未知鍵靜默忽略。

### Shift+Tab

`Shift+Tab` 模式循環**本批次不實作**（AC-203-07、OQ-4）。狀態行已明示「Shift+Tab not supported」。計畫模式的正式進入途徑為 `/plan`、`--permission-mode plan`、及 `permissions.mode: "plan"`。

### 相關規格

- [REQ-203-plan-mode](../docs/requirements/sa/REQ-203-plan-mode.md)：計畫模式完整功能需求與驗收條件。

## Bash 沙箱

v0.11.0 起，`sandbox.enabled: true` 時，Linux 與 WSL2 上的 Bash 命令在 bubblewrap 內執行，只能寫入工作目錄、附加目錄、`$TMPDIR` 與 `sandbox.filesystem.allowWrite` 的路徑。需要 `bubblewrap`（不需要 `socat`）。

- **不要當成安全邊界**，仍有已知限制。需要隔離時，請在容器或虛擬機內執行 ommd。
- **v0.12.0 起網路隔離**：沙箱命令只能經 ommd 的 proxy 對外連線；未列入 `network.allowedDomains` 的主機在 bypassPermissions 以外的模式一律拒絕，被擋下的連線會列在工具結果中。Unix socket 預設全部擋下。完整的判斷順序、寫法與限制見主文件的「網路」一節。
- v0.12.0 起，沙箱內預設讀不到常見的憑證位置（SSH、AWS 等）。清單與重新開放的方法見主文件。
- **`/tmp` 不能直接寫**，請改用 `$TMPDIR`。
- 命令換掉與設定檔或可寫目錄有關的符號連結時，結束後會還原；執行期間，同時執行的其他程式仍可能看到被換掉的連結。
- **Git 目錄（v0.12.0 起）**：沙箱內可以提交與操作分支（`add`、`commit`、`branch`、`checkout -b`、`tag`、`stash`、`gc`、`status`），但 `git config`、`git remote add`、`git worktree add` 等會改寫 `.git` 設定的操作會失敗。
- 只從 repo 或 worktree 的根目錄啟動時 `commit` 可用；從子目錄啟動時，錯誤訊息會指出要從根目錄啟動。
- 兩條擋不住的途徑（沙箱外執行 git 時仍會生效）：`rebase-merge/git-rebase-todo`，以及新建巢狀 repo 的索引。不信任的內容請以 `denyWrite` 列入 `.git`。

完整說明見 [主文件的 `ommd sandbox` 一節](../../docs/usage.md)。

### 多層設定與 managed（v0.11.0 起，尚未出版）

- **managed 逐鍵合併**：managed 的 `sandbox` 只覆寫它寫出的鍵，其他鍵沿用使用者層與專案層的值。`enabled`、`failIfUnavailable`、`allowUnsandboxedCommands`、`network.proxy` 以 managed 為準；`excludedCommands`、`filesystem.*`、`network.allowedDomains`、`certificateMasking.paths` 各層聯集去重，managed 寫空陣列不會清除下層。
- **「寫出」以原始設定為準**：managed 明寫 `failIfUnavailable: false` 會覆寫使用者的 `true`；蛇形鍵名（如 `allow_unsandboxed_commands`）與 camelCase 結果相同。
- **專案層放寬的鎖定**：專案層（`.claude/settings.json`、`.claude/settings.local.json`、`ommd.*`）預設可以放寬。當有效的 `sandbox.enabled` 為 `true`，且 managed 或 `--settings` 明確寫出 `allowUnsandboxedCommands: false` 時，專案層的下列內容會被忽略：`enabled`、`failIfUnavailable: false`、`excludedCommands`、`filesystem.allowWrite`、`network.allowedDomains`、`network.proxy`、`allowAllUnixSockets: true`，以及 `permissions.allow` 中的 `SandboxNetworkAccess(…)` 與 `WebFetch(domain:…)`。專案層的 `denyRead`、`denyWrite` 照常生效。只寫在使用者設定檔的 `allowUnsandboxedCommands: false` 不會鎖定。
- **`disallowedTools` 各層聯集**：任一層禁用，該工具就禁用；managed 寫 `[]` 不會解除使用者或專案的禁用。
- 以上不是安全邊界：沙箱只涵蓋 Bash 命令，本節所述的合併規則只決定設定如何疊加。

### `auto-mode reset`：只動使用者層設定檔

`ommd auto-mode reset` 只從使用者層設定檔（`~/.ommd/settings.*` 優先、`~/.claude/settings.*` 後援；json/yaml/yml）移除 `autoMode` 區段，並重設為預設：

- **權限**：重寫後檔案權限與原檔相同。暫存檔在建立時即鎖定與原檔相同的權限，不先寫入再改權限。
- **符號連結**：寫入連結指向的實際檔案，連結本身保留；暫存檔放在實際檔案的目錄。
- **YAML**：檔案含 `autoMode` 且有 `#` 註解時，不改任何檔，列出檔案路徑並請使用者手動移除，以非零結束碼結束；字串值裡的 `#` 不視為註解。
- **先檢查再寫**：所有檔案檢查完才開始寫入；任何一檔不能處理時，全部不改。
- **`--settings`**：指向使用者層檔案時視為使用者檔（重置並移除其 `autoMode`，不再印「仍然有效」），比對時解析符號連結與相對路徑。managed 與其他 `--settings` 永不作為重置目標，其規則重置後仍然有效。

## 專案 `.mcp.json` 伺服器的核准

專案的 `.mcp.json` 會指定要執行的命令，因此每個伺服器都要由使用者核准才會載入。

- **互動模式**：啟動時逐一詢問。回答 `y`／`a`（使用）或其他輸入（不使用）會記在 `~/.ommd.json` 的 `projects.<目前目錄>`，只對該目錄有效。
- **非互動（`-p`）**：不詢問。請先在互動模式回答，或在使用者設定中核准；未核准者不載入，stderr 印一行提示。
- **`ommd mcp list`／`ommd mcp get`**：未核准者顯示 `⏸ Pending approval`，不執行其命令。

| 設定鍵 | 作用 | 可放的位置 |
|---|---|---|
| `enabledMcpjsonServers` | 核准列出的伺服器 | managed 設定、使用者設定（`~/.ommd/settings.json`）、`--settings` |
| `enableAllProjectMcpServers` | `true` 核准所有 `.mcp.json` 伺服器 | 同上 |
| `disabledMcpjsonServers` | 拒絕列出的伺服器，優先於核准 | 任何設定檔，包括專案內的檔案 |

專案內的檔案（`ommd.json`／`ommd.yaml`／`ommd.yml`、`.claude/settings.*`、`.claude/settings.local.json`）只能拒絕、不能核准；其中的核准會被忽略，stderr 印一行說明。先前記在 `.claude/settings.local.json` 的核准不再採用，會重新詢問一次。

`ommd mcp reset-project-choices` 清除目前專案的核准與拒絕紀錄。

核准機制只涵蓋 `.mcp.json`。專案的 hooks、statusLine 與 `allow` 規則由資料夾信任控管，見下一節。

## 資料夾信任

第一次在某個資料夾啟動互動模式時，ommd 會先詢問是否信任它；選 Yes 之前，不執行 hooks、statusLine、git 或 MCP 伺服器，也不呼叫模型。

- **互動模式**：選 Yes 後記住，之後不再詢問。git repo 以根目錄為準，子目錄與 worktree 都適用。
- **`-p`／CI**：不詢問，但專案設定檔的 `permissions.allow` 不生效，stderr 印一行提示。要讓它生效，加 `--trust-workspace` 或設 `OMMD_TRUST_WORKSPACE=1`。
- **以管線餵輸入但沒加 `-p`**：未信任時以結束碼 1 結束，同樣加上述旗標或環境變數。

**注意：** `-p` 不詢問，仍會執行專案的 hooks。在不可信的 repo 執行 `-p` 時，加 `--setting-sources user` 或 `--safe-mode`。

完整說明見 [usage.md 的「資料夾信任」](../../docs/usage.md#資料夾信任d-114)。

## 檔案路徑的權限規則

`permissions.deny`、`ask`、`allow` 的 `Read(路徑)` 與 `Edit(路徑)` 比對的是實際檔案。`secret.txt`、`./secret.txt`、`sub/../secret.txt`、絕對路徑與 `~/…` 只要指向同一個檔，結果就相同。

**要保護檔案，請寫 `Read(路徑)`：**

```json
{ "permissions": { "deny": ["Read(.env)", "Read(secrets/**)", "Read(~/.ssh/**)"] } }
```

這會擋下讀取、搜尋，以及 Write、Edit 工具的寫入。**Bash 命令仍可覆寫或刪除這些檔案**；要防止修改，請同時 `deny` `Edit(路徑)`。只寫工具名的 `Read` 不夠：它停用 Read 工具，但 Grep、Glob 仍會顯示檔案內容或名稱。

### 規則適用哪些工具

| 規則 | 適用 |
|---|---|
| `Read(路徑)` | Read、Grep、Glob；在 `deny` 中另外擋 Write、Edit |
| `Edit(路徑)` | Write、Edit |
| `Read`、`Edit`、`Write`（只寫工具名） | 該工具。`deny` 的 `Read` 也擋寫入 |

搜尋上層目錄時，結果會略過被 `deny` 的檔案，不另外提示。

### 工具清單與受限模式（v0.12.0 起，尚未出版）

- **`--tools <工具…>`**：決定模型可用的內建工具，`-p`、互動模式、子代理與子命令都用同一份清單。`--tools ""` 表示沒有內建工具；`--tools default` 與未指定相同。未知名稱靜默忽略。名稱不分大小寫（`Read`、`read` 相同）。MCP 工具不受 `--tools` 影響，要關閉請用 `--disallowed-tools "mcp__*"`。
- **設定檔 `tools`（已棄用）**：仍與 `--tools` 同效，互動模式與 `-p` 都生效，`--tools` 出現時覆寫設定檔；每個含此鍵的設定層在 stderr 印一行棄用警告。保留一版，下一個 minor 版本移除。請改用 `--tools`，或改用 `permissions.deny` 限制工具。
- **`--disallowed-tools <工具>`**（裸名）：移除該工具，模型看不到。`--allowed-tools` 只影響是否要求核准，不會新增工具。
- **`--restricted`**（部分實作）：移除內建的 `bash` 與 `webfetch`；只有 `--tools` 逐一指名才恢復。也可以用環境變數 `OMMD_RESTRICTED=1` 或 `CLAUDE_CODE_RESTRICTED=1` 啟用；設定檔的 `env` 不能啟用或關閉。
  - **尚未限制**：設定來源（使用者、專案、local 設定檔仍會讀取）、檔案工具的範圍（仍可讀寫工作目錄以外的檔案）、以旗標帶入的 hooks、外掛與 MCP 伺服器（仍可執行命令）。
  - **不要當成安全限制使用。** 需要隔離時，請在容器或虛擬機內執行 ommd。

### `fs` 工具已移除（D-182）

v0.11.0 起，ommd 專有的 `fs` 工具已移除，主會話與子代理都不再提供。它的讀取、寫入、列出分別改用 Read、Write、Glob。

| 原本寫 `fs` 的地方 | v0.11.0 起的行為 | 請改成 |
|---|---|---|
| `--tools`、settings 的 `tools`、自訂代理的 `tools` | 換成 Read、Write、Glob，每次執行在 stderr 警告一次；這個換算只保留一版 | 直接列出需要的工具 |
| `permissions` 的 `allow`、`deny`、`ask`，`--allowed-tools`、`--disallowed-tools` | 可以保留，不影響其他工具 | 刪除，或改用 `Read(路徑)`、`Edit(路徑)` |

- 換算後的工具仍受 deny 規則與 hook 限制。例如 `"tools": ["fs"]` 加上 deny `Write`，只會得到 Read 與 Glob。
- 自訂代理換算後，仍只能使用主會話有的工具。
- 含 `fs` 呼叫的舊會話可以照常用 `--resume` 繼續。

### 路徑寫法

| 寫法 | 涵蓋範圍 |
|---|---|
| `Read(secret.txt)`、`Read(*.pem)` | 啟動目錄下任何深度 |
| `Read(config/prod.json)` | 啟動目錄下的這個路徑 |
| `Read(secrets/**)` | 整個目錄。`deny`、`ask` 比對任何深度的 `secrets`；`allow` 只比對啟動目錄下的 |
| `Read(~/.ssh/**)` | 家目錄下 |
| `Read(//etc/hosts)` | 絕對路徑，以**兩個**斜線開頭 |
| `Read(//**/secret.txt)` | 任何位置的這個檔名 |

- `*` 不跨越 `/`，`**` 才會；`?`、`[…]` 是萬用字元，`{a,b}` 是一般文字。
- **相對規則只涵蓋啟動目錄**，在 `deny`、`ask` 中另含附加目錄（`--add-dir`、`additionalDirectories`），不擋其他位置的檔案。要擋所有位置，請用 `Read(//**/檔名)`；要擋所有檔案，請用 `Read(//**)`、`Edit(//**)`。
- **不分大小寫**，Linux 也是。`allow` 的 `Edit(X.txt)` 也會放行 `x.txt`。
- `allow` 規則不會讓模型免核准寫入 `.git`、`.claude`、`.bashrc` 等受保護路徑。

### 會出現啟動警告的寫法

| 寫法 | 行為 | 請改用 |
|---|---|---|
| `Write(路徑)`、`NotebookEdit(路徑)` | `allow` 不生效；`deny`、`ask` 只比對文字 | `Edit(路徑)` |
| `Grep(路徑)`、`Glob(路徑)` | 不生效（`deny`、`ask` 的 `**` 除外） | `Read(路徑)` |
| `fs(路徑)` | 不生效；`fs` 工具已移除 | `Read(路徑)` 或 `Edit(路徑)` |
| `Read(/絕對路徑)`（單一斜線） | v0.11.0：`deny`、`ask` 照舊生效。v0.12.0 起（尚未出版）單一斜線不是絕對路徑，詳見 [主文件的「單一斜線與 `!` 例外」](../../docs/usage.md) | `Read(//絕對路徑)` |
| 含 `..` 的路徑 | `allow` 不生效；`deny`、`ask` 只比對文字 | `//` 開頭的絕對路徑 |
| `Read(!路徑)` | v0.11.0 不支援，不生效。v0.12.0 起（尚未出版）可以使用 | — |

「只比對文字」表示模型換一種路徑寫法就可能擋不住，請依警告改寫。

### 目前的限制

`deny` 的檔案仍可能經由下列方式讀到或改到：

- **符號連結**：v0.11.0 起同時比對連結路徑與實際位置；v0.10.0 以前（含）只比對連結的名稱。
- **Bash 指令**：v0.11.0 起，`deny` 與 `ask` 也適用常用的檔案指令與重新導向，但不是隔離機制；v0.10.0 以前（含）完全不檢查。請另外限制 Bash 工具，或使用作業系統的檔案權限。詳見 [主文件的「檔案路徑的權限規則」](../../docs/usage.md)。

## 規則檔 `.claude/rules/`

> v0.12.0 起。ommd 與 Claude Code 行為不一致時以 Claude Code 為目標。

### 發現與啟動載入

會話建立時，自 `<root>/.claude/rules/`（`<root>`＝最近含 `.git` 之祖先，沿用 `find_project_root`）與 `~/.claude/rules/` 遞迴掃描副檔名為 `.md` 的檔案。user 層規則先載入，project 層規則後載入，各依路徑字典序；每個檔案每會話最多載入一次，以標記包覆（`<!-- user rule: <絕對路徑> -->` / `<!-- project rule: <絕對路徑> -->`），區塊接在 `.claude/CLAUDE.md`（local 層）之後。無 `paths` frontmatter 的規則於啟動時一併注入；帶 `paths` 的規則不於啟動載入，改在 Read/Write/Edit 碰到匹配檔案時按需注入（見下方「Bash 觸發」）。

單一規則檔讀取失敗（不可讀、非 UTF-8）→ 一行警告（不含內容）、其餘檔案照常載入。符號連結的規則檔照常載入；循環連結偵測後跳過；指向網路路徑的連結不跟隨。

### Bash 觸發（path-scoped 規則）

帶 `paths` 的規則在下列情況將該檔案全文注入當前上下文（每會話每檔一次）：

- Read／Write／Edit 工具操作的目標路徑（絕對化後）匹配任一 pattern。
- Bash 工具執行「計入讀取的命令」，且其讀取的檔案匹配。正面列舉，未列出的命令、選項、語法一律不計入：

| 命令 | 計入的寫法 |
|---|---|
| `cat` | 沒有選項，或 `-n` |
| `head`、`tail` | 沒有選項，或 `-n 5`、`-n5`、`-5`、`--lines=5`、`--lines 5`（數字須為正整數） |
| `sed` | 有 `-n`（或 `--quiet`），可加 `-E`，可寫成 `-ne`；腳本只能是單一的 `5p` 或 `1,5p` |
| `nl` | 沒有選項 |
| `bat` | 沒有選項，或 `-n` |
| `grep`、`egrep`、`fgrep` | 樣式加檔案；選項限 `-n`、`-i`、`-w`、`-E`、`-F`、`-H`、`-h`、`-A`、`-B`、`-C`（加數字）、`--line-number`、`--ignore-case`、`--color=never`，短選項可合併；樣式不含 `\|` |
| `rg` | 樣式加檔案；選項限 `-n`、`-i`、`-A`（加數字）；樣式不含 `\|` |

命令必須直接寫名稱（`/bin/cat`、`command`、`timeout`、`time`、`!`、`xargs`、`bash -c` 之後不計入）；引號與跳脫照常解析；`~/` 展開為家目錄，相對路徑以執行時目錄解析。含變數、命令替換、未加引號的萬用字元、管線、`||`、任何重新導向、或 `if` 等控制結構一律不計入。`echo`、`printf`、`true` 僅在複合命令中做為合法段落，本身不讀檔。

整個命令的結束碼必須為 0，且非背景執行、無逾時或中斷；`sed` 的起始行號大於檔案行數時不算。`cat` 空檔算。符合者以檔案絕對路徑做 path-scoped 匹配；`--debug` 對每個檔案印 `bash-read-match <絕對路徑>`，不計入者印 `bash-read-nomatch <原因類別>`，兩者皆不含命令內容。

### `claudeMdExcludes` 排除

settings 鍵 `claudeMdExcludes`：字串陣列，元素為絕對路徑或 glob 樣式（用既有的 `path_rules::Globs`，支援 `/abs/proj/.claude/rules/**`、`/abs/proj/AGENTS.md`、`**/other/AGENTS.md`；開頭的 `/` 不跨越不同根目錄）。所有設定層合併（managed、使用者、專案、local、`--settings`），`!` 開頭的項目與非字串項目皆略過，不影響其他設定。

比對絕對路徑；連結路徑與解析後的路徑任一符合就排除。先判斷排除，再判斷位置與讀取，被排除的檔案不印任何警告，其匯入的 `@<路徑>` 檔案也不載入。`code_review` 使用的 `load_injection` 不套用排除。

```json
{ "claudeMdExcludes": ["/home/user/monorepo/other-team/.claude/rules/**", "/home/user/proj/AGENTS.md"] }
```

### `--add-dir` 指示檔

環境變數 `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1`（後援 `OMMD_ADDITIONAL_DIRECTORIES_CLAUDE_MD`，兩者均只有 `1`、`true` 算開啟）才生效。一般模式（非 `--bare`）開啟時，接在專案規則之後，依 `--add-dir` 旗標順序載入每個目錄的 `CLAUDE.md`、`.claude/CLAUDE.md`、`AGENTS.md`、`.claude/AGENTS.md`、`CLAUDE.local.md`、`AGENTS.local.md`，以及 `.claude/rules/**/*.md`；同一檔案不重複載入。帶 `paths` 的規則不載入，debug 記錄 `rule loaded (add-dir-scoped): <路徑>`。

`--bare` 行為不變；未開啟變數時，請求內容逐位元組不變。`claudeMdExcludes` 同樣適用；safe mode 不載入。

```sh
CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1 ommd --add-dir /path/to/dir -p "..."
```

## 互動模式的 markdown 顯示

> v0.11.0 起。

互動模式把助手回覆的 markdown 轉成終端樣式：

| 元素 | 顯示方式 |
|---|---|
| `# 標題` | 粗體、斜體加底線；二級以下只有粗體 |
| `**粗體**`、`*斜體*` | 粗體、斜體 |
| `` `程式碼` `` | 程式碼色 |
| `[文字](網址)`、`![替代文字](網址)` | `文字 (網址)` |
| `www.` 開頭的網址 | 前面補上 `http://` |
| `&nbsp;` | 空白 |
| 清單 | `- ` 或 `1. `。編號清單的第二層用 `a.`、第三層用 `i.`，更深用數字；下一層對齊上一層的內容 |
| `> 引用` | `▎ ` 開頭的斜體 |
| 程式碼區塊 | 只顯示內容。長的行折行顯示，Tab 顯示為空白；要取得原文請用 `/copy` |
| 表格 | 以框線繪製，每欄至少三格寬。太寬時先在儲存格內折行，仍放不下就逐列列出 `欄名: 內容` |

下列內容原樣顯示：`~~文字~~`、`---`、HTML 標籤、`&nbsp;` 以外的 HTML 實體、工作清單的 `[ ]` 與 `[x]`、註腳、`[文字][參照]`，以及沒有配對的符號，例如 `2 * 3`、`a_b_c`。

### 顏色

- `COLORTERM` 為 `truecolor` 或 `24bit` 時使用 24 位元色；否則 `TERM` 含 `256color` 時使用 256 色；其他終端使用 16 色。
- 設定 `NO_COLOR`（非空）時，回覆不使用顏色、粗體、斜體與底線；縮排、`▎` 與表格框線仍會顯示。

### 取得原始 markdown

- `/copy` 複製最近一則回覆的原文。
- `-p` 與 `--output-format` 輸出原文，不做轉換。

## 互動模式的工具呼叫顯示

> v0.11.0 起。

每次工具呼叫顯示一列標頭與結果摘要，相鄰的呼叫之間空一列：

```
● Bash(cargo test)
  ⎿  running 12 tests
     test a ... ok
     test b ... ok
     … +10 lines

● Update(src/main.rs)
  ⎿  Added 2 lines, removed 1 line
      1  fn main() {
      2 -    old();
      2 +    new();
      3 +    more();
      4  }
```

- **標記 `●`**：執行中為灰色，成功為綠色，失敗為紅色。執行期間有其他輸出（例如核准詢問）、改變視窗大小，或終端太小而沒有固定底部區時，標記維持灰色；Agent 工具與含 `/dev/tty` 的命令也是。結果以 `⎿` 之後的文字為準。
- **路徑**：工作目錄內顯示相對路徑，其他顯示絕對路徑。經由符號連結指向工作目錄外時，顯示實際位置。
- **結果**：顯示前 3 行，失敗時前 5 行，其餘以 `… +N lines` 標示。每行最多 500 字元。
- **新檔案（Write）**：顯示行數與前 3 行內容。
- **修改檔案（Edit、Write 覆寫）**：顯示增刪行數與差異，最多 50 列。內容相同時顯示 `No changes`；只改換行格式時只顯示行數與說明。原檔超過 10 MB 或不是 UTF-8 時不顯示差異。

顏色依「[顏色](#顏色)」一節的規則。沒有顏色時仍以 `+`、`-` 分辨增刪。終端不是 UTF-8 時，`●`、`⎿`、`…` 改為 `*`、`|`、`...`。

這裡只影響畫面。送給模型的結果、會話紀錄，以及 `-p` 與 `--output-format` 的輸出不變。

> v0.11.0 起。`stream-json` 輸出下，主對話的工具每執行滿 30 秒會多送一則 `tool_progress` 事件（`heartbeat: true`），`tool_use_id` 為 `<工具呼叫 id>-heartbeat-<n>`，`parent_tool_use_id` 為該工具呼叫 id；工具結束後停止，30 秒內結束的不送。subagent 內部的工具不送心跳（D-111）。間隔可用 `OMMD_TOOL_HEARTBEAT_MS` 環境變數覆寫（僅測試用，正式預設 30 秒）。subagent 因 API 錯誤等待重試前會多送一則不含 `heartbeat` 的 `tool_progress`，`tool_name` 為 `Agent`，並含 `subagent_retry`（`agent_id`、`attempt`、`max_retries`、`retry_delay_ms`、`error_status`、`error_category`）；重試恢復後再送一則同 `parent_tool_use_id`、不含 `subagent_retry` 的 `tool_progress`（D-111）。

## 互動模式的訊息與底部區

> v0.11.0 起。

- **你送出的訊息**：以 `❯ ` 開頭，整列灰底。折行與多行訊息的後續列縮排兩格，訊息與回覆之間空一列。改變視窗大小後，新印出的訊息使用新寬度，舊的不重畫。
- **排隊中的訊息**：樣式相同，文字為灰色。
- **輸入列**：閒置時 `❯` 為預設色，工作中為灰色。
- **進度列**：符號與動詞為橘色，括號內為灰色。完成列為灰色，中斷列為灰色斜體。
- **模式列**：縮排兩格，例如 `⏵⏵ accept edits on (shift+tab to cycle)`；plan 與 manual（預設）模式以 `⏸` 開頭。模式名稱依權限模式上色。
  - 模型工作中加上 ` · esc to interrupt`；閒置與等待核准時不顯示。
  - 有執行中的 agent 時加上 ` · 1 agent`、` · 2 agents`。`/goal` 的狀態接在最後。
  - 視窗太窄時截斷並以 `…` 結尾，不會折成兩列。
- **API 錯誤**：模型端點回錯誤時，以紅色斜體顯示 `API Error: <狀態碼> <訊息>`。
  - 回應沒有 `error.message` 時，顯示本文的前 200 個字元；本文是空的時，顯示 `API Error: <狀態碼> status code (no body)`。
  - 串流途中的錯誤沒有狀態碼，顯示 `API Error: <訊息>`。
  - 訊息合併成一段，控制字元會移除；看起來像憑證的內容顯示為 `[redacted]`。
  - 較完整的內容可用 `--debug-file <檔案>` 取得（類別 `api`），同樣經過遮蔽。
  - 連線失敗與設定錯誤仍以 `ommd: ` 開頭。`-p` 的輸出不變。

| 模式 | 顏色 |
|---|---|
| bypass permissions、don't ask | 紅色 |
| accept edits | 紫色 |
| plan | 青綠色 |
| auto | 黃色 |
| 預設 | 灰色 |

顏色依「[顏色](#顏色)」一節的規則。16 色終端沒有灰底；設定 `NO_COLOR` 時只保留 `❯`、`●` 與縮排。

訊息中的終端控制字元不顯示。這裡只影響畫面，送給模型的內容與會話紀錄不變。

## 對話內容移除提示（D-205）

當對話內容因兩個門檻而被移除時，ommd 會顯示提示，不靜默丟棄使用者先前的訊息與安全限制：

### 1. 歷史注入預算（恢復對話時）

續接既有會話（`--resume`/`--continue`/`-c`）時，若儲存的對話超過歷史注入預算，最舊的回合會被整個捨棄，僅保留最近的回合。預設預算為 `min(視窗 × 50%, 32_000)` token（上限 32,000）。

- 移除時會在 stderr（`-p` 非互動模式）或對話區（互動模式）顯示：移除了幾則訊息、約多少 token。
- 提示會建議以 `OMMD_HISTORY_BUDGET` 環境變數調高預算，例如 `OMMD_HISTORY_BUDGET=64000 ommd --resume <id>`。
- 設為 `0` 表示不限（全部保留，無截斷提示）。
- 非法值會回退預設並印出 stderr 警告。
- 每次恢復只顯示一次提示；未發生移除時不顯示。

### 2. 自動壓縮視窗（`--autocompact`）

長對話接近上下文窗口上限時，自動壓縮會把較舊的回合換成一行「context compressed」說明，不保留實際摘要。

- 壓縮時會顯示：移除了幾則舊訊息、約多少 token，並說明「沒有保留摘要」。
- 互動模式顯示在對話區；`-p` 模式寫到 stderr；stdout 與結束碼不變。
- 調整方式：`--autocompact <tokens|N%|0|auto>`、`/autocompact <值>`、環境變數 `CLAUDE_CODE_AUTOCOMPACT_WINDOW`、或 settings 的 `autoCompactWindow`。
- `0` 關閉自動壓縮；視窗已滿時會出現明確提示而非靜默失敗。

這兩項提示均不印出對話內容本身，只說明移除的則數與約略 token 數。

## git 唯讀命令免詢問（v0.12.0 起，尚未出版）

工作目錄內，以下 `git` 命令不詢問就執行，`-p` 也能執行：

- `status`（`-s`、`-b`、`--porcelain`、`--ignored`）、`log`、`show`、`diff`、`shortlog`、`blame`、`grep`、`cat-file`、`rev-parse`、`rev-list`、`merge-base`、`describe`、`for-each-ref`、`ls-files`、`branch`、`tag`、`remote`、`reflog`、`stash list`、`stash show`、`worktree list`、`config --get <鍵>`。
- 只列出的寫法才放行。`log -p`、`show`、`diff` 會印出檔案內容，這些形式照下列規則判斷：
  - 寫明路徑（`--` 之後）時，只看該路徑是否與 `Read(路徑)` 的 deny、ask 規則重疊。
  - 沒有寫明路徑、或版本與路徑不能確定時，範圍為整個 repo；有任何可能涵蓋 repo 內檔案的 `Read` 規則就詢問。
  - `--stat`、`--name-only`、`-t`、`-s` 等不印出內容的形式，不受 `Read` 規則影響。
- 寫入的命令（`commit`、`add`、`push`、`checkout`、`stash push`…）照原流程詢問。
- `git` 命令執行時，Bash 子程序設定 `GIT_OPTIONAL_LOCKS=0`（行程環境已有此變數時不覆寫），唯讀的 `git status` 不搶索引鎖。

**這不是安全邊界。** 需要隔離時，請使用 Bash 沙箱（見上方「Bash 沙箱」一節）。

**注意：** 在不信任的目錄不要用 `-p`。repo 的 `.git/config` 可以設定 `core.fsmonitor`、`diff.<名稱>.textconv`、`filter.<名稱>.clean` 等外部程式，`git status`、`diff`、`log -p`、`show`、`grep`、`blame` 都可能執行它，而且不會詢問。
