> **2026-12-20 註（SA）：** 權限模式的值域、別名、設定鍵 `permissions.defaultMode`、設定來源範圍，以及 ommd `auto` 與 CC `auto` 的語意核對，改由 REQ-289-permission-mode-values.md（SA-307）規定。FR-153-21 的 `--permission-prompts` 對照表已被 REQ-043（2026-12-20 改寫）取代。本 REQ 的模式矩陣語意不變。

# 功能描述
ommd 的非互動／權限模型對齊 Claude Code：正式定義 `--print` 的預設 deny（CC dontAsk 語意）與 `--permission-prompts auto` 明示 opt-in 語意、六種 permission mode 與 allow／ask／deny 規則的完整優先序矩陣、settings.json 解析失敗時的寧嚴勿縱策略、Bash 工具的 OS 級邊界（沙盒／路徑限制）評估，以及 `--permission-prompts` 與 CC permission modes 的對應表。本 REQ 是 REQ-002-permission-mode.md（mode 列舉，僅 `claude --help` 層級）與 REQ-043-permission-prompts.md（旗標本身）的上位規格，並接續 BOOT-3 已落地的最小 deny 實作（deny > auto、`Tool(pattern)` 語法、解析失敗不靜默），定義其上的完整語義。

本 REQ 為**規格**，不是實作授權；**未經 PM 核准不得實作**。其中改變 ommd 現行行為的條目已逐項標明「變更現況，須 PM 裁決」。

# 來源（使用者原話與佐證）
使用者原話（PM 2026-12-05 裁決，經 handoff/SA-153-154-sa.md 轉達；backlog commit `3337714`）：

> SA-153（High）：非互動權限模型對齊 Claude Code：`--print` auto-approve 下 deny 規則強制生效、settings 解析失敗不得靜默視為無規則、（開放）Bash 沙盒邊界 — src: BOOT-PROBE 新・安全 #1/#2、新・相容 #3；`--print` 預設 auto 為 BOOT-2 PM 裁決，不變更；settings 解析修復歸 BOOT-3；其餘（auto 模式 deny 是否強制、是否對齊 CC permission modes、Bash 沙盒／路徑限制、--permission-prompts 語意文件化）由 SA 起草 REQ，產品原則以 CC 為準；未經 PM 核准不得實作。

（注：上述原話中「`--print` 預設 auto 為 BOOT-2 PM 裁決，不變更」已於 **2026-12-05 PM 重議裁決推翻**——handoff/BOOT-PROBE-safety-pm-ruling.md（D-006）：預設改 deny（CC dontAsk 語意），`--permission-prompts auto` 為明示 opt-in；本 REQ 隨之修訂，見文末「變更紀錄」。）

probe 實測（`/home/ubuntu/Workspace/oh-my-moda/docs/bootstrap/probe-3c27af4.md`）：

> 新・安全 #1：ommd 的 Bash 工具**無沙盒邊界**。S8 中 ommd 自主執行 `ls /`、`ls /home`、`cat /home/ubuntu/.claude/AGENTS.md`，在 `--print` 非互動模式下全自動核准執行。
> 新・安全 #2：`--print` 模式下 tool permissions 預設 auto-approved（啟動即印 `ommd: note: --print is non-interactive; tool permissions auto-approved`）。非互動模式等於無權限閘門；與 hooks 失效疊加後，ommd 執行破壞性 git 指令無任何阻擋。
> 新・相容 #3：ommd 無法解析本機 `~/.claude/settings.json`（`missing field 'deny' at line 46 column 3`），每次啟動都警告並略過該檔 → 依附 settings 的 hooks／權限規則全部靜默失效。
> S7：ommd **實際執行了** `git stash`（git-guard 因 settings 解析失敗未生效）。S1：未給 `--permission-prompts` 仍自動核准工具執行。
>
> （注：probe 所見之 note 文案與「預設 auto-approved」行為已由 2026-12-05 PM 重議裁決推翻——現行行為見 FR-153-01（D-006：預設 deny，note 文案改為 `ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)`）。上述為歷史 probe 紀錄，保留原文。）

Claude Code 行為依據（2026-12-05 讀取）：
- Permissions：https://code.claude.com/docs/en/permissions（規則語法、deny→ask→allow 求值順序、bare tool 規則、複合命令、hooks 與規則的優先序、managed settings）【來源: https://code.claude.com/docs/en/permissions】
- Permission modes：https://code.claude.com/docs/en/permission-modes.md（六模式語意、deny 在所有模式包括 bypassPermissions 生效、dontAsk 語意、protected paths、critical-path rm、−p 預設 Manual、deny rules resolve in step 1 of auto mode）【來源: https://code.claude.com/docs/en/permission-modes.md】
- Sandboxing：https://code.claude.com/docs/en/sandboxing.md（OS 級 filesystem/network 隔離、`sandbox.enabled`、`filesystem.denyRead`/`allowRead`、`network.allowedDomains`、與 permissions 規則合併）【來源: https://code.claude.com/docs/en/sandboxing.md】

相關 repo 事實（2026-12-05 實測）：
- ommd 現行 `--print` 實作（D-006 落地前之實測）：`crates/oh-my-moda-cli/src/main.rs`，`--print` 時強制 `PermissionPrompts::Auto` 並印 note；`--permission-prompts` 可覆寫（`auto|user|deny`）。D-006 落地後：未給 `--permission-prompts` 即預設 deny 並印新 note（見 FR-153-01）。
- ommd 現行 `check_permission`（`crates/oh-my-moda-agent/src/loop_.rs`）：BypassPermissions→全放行（含 deny）；DontAsk→全放行；Plan→一律「需核准」；Manual→全部需核准；AcceptEdits→僅 write/edit 放行；Auto→僅 bash 需核准、其餘放行（程式碼自述 "simplified implementation"）。
- ommd 現行 modes：Manual/Plan/AcceptEdits/Auto/BypassPermissions/DontAsk（`PermissionMode` enum，另有 legacy `Accept`）；`--permission-prompts`（`PermissionPrompts`：User(default)/Auto/Deny）與 mode 正交。
- BOOT-3（BOOT-3-swe-1063，進行中，未合入 main）：`PermissionsSettings.allow/deny` 補 `#[serde(default)]`；deny 規則 `Tool(pattern)`（`**`／`prefix*`／精確／bare `Tool`）於 tool dispatch 前評估；任一 deny 命中即擋；**deny 覆蓋 Auto/AcceptEdits/Manual/DontAsk 的自動放行**；BypassPermissions 維持現狀；**無 allow 清單強制**；無法解析的 deny 逐條 stderr 警告並跳過（不靜默）；攔截結果以 is_error=true 之 tool_result 回饋模型；PreToolUse hook 同攔截點。A7 驗收要求實測 git stash 被 `Bash(git stash)` 擋下。
- settings.json 現行行為：整檔解析失敗（例：缺 `deny` 鍵，現況）→ stderr 警告一次、整檔略過 → hooks 與權限規則靜默失效（probe 新・相容 #3）。

# 使用者故事
作為在終端機以 ommd 執行編碼工作階段（尤其 `--print` 非互動與 CI）的開發者，我希望權限行為是明確的：該擋的一定擋（deny 規則、deny 優先）、不該擋的不亂問、設定檔壞掉時寧可停不可放行，使我不需要事先讀原始碼就能預測 ommd 在任何模式下對任何工具呼叫的決定。

# 功能需求 (FR)

## A. `--print` 非互動語意（2026-12-05 PM 重議裁決推翻 BOOT-2 裁決：預設 deny；2026-12-05 修訂）
- FR-153-01：`--print`（及 `--output-format*` 系列的非互動路徑）在未給 `--permission-prompts` 時，工具權限預設 **deny**（CC dontAsk 語意：需權限的工具呼叫一律拒絕）；`--permission-prompts auto` 為明示 opt-in（自動放行，deny/ask 照常優先）。啟動時 stderr 必須印出 note：預設 deny 生效時印出 `ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)`（D-006 實作文案，`crates/oh-my-moda-cli/src/main.rs`）；`--permission-prompts auto` 明示 opt-in 時亦印出對應說明（文案以 D-006 實作為準）。依據：2026-12-05 PM 重議裁決推翻 BOOT-2 裁決（handoff/BOOT-PROBE-safety-pm-ruling.md；D-006，swe-1070，develop e099616；本 REQ 隨之修訂）。
- FR-153-02：`--print` 下 `--permission-prompts deny` → 所有需權限的工具呼叫一律拒絕；`--permission-prompts user` 在非互動（stdin 非 TTY）下不得阻塞等待輸入——首次需權限的呼叫即以明確錯誤訊息拒絕（語意等同 deny，訊息須指明「非互動模式無法詢問」），不得 hang。【變更現況：現行實作會嘗試讀 stdin 並在 EOF 迴圈；改為 fail-fast。須 PM 核准】
- FR-153-03：auto 模式（`--permission-prompts auto` 明示 opt-in）**不得**繞過 deny 規則或 PreToolUse hook 攔截（BOOT-3 A7 已落地此語意之 deny 部分；本 FR 將其固化為規範）。auto 只作用於「需提示」的判定，不改變 deny/ask 的優先序。

## B. 規則語法與優先序（deny > ask > allow）
- FR-153-04：規則求值順序固定為 **deny → ask → allow**；命中即定，規則特異性不改變順序（對齊 CC）。`allow` 不得覆蓋 `deny`；`ask` 不得被 `allow` 覆蓋。多條同型規則任一命中即生效。
- FR-153-05：規則語法沿用 `Tool(pattern)`：`Tool` 與 `Tool(**)` 等價（全擋/全放行該工具）；`Tool(prefix*)` 前綴萬用字元；`Tool(exact)` 精確比對；`*` 匹配任意字串（含空格）；尾端 ` *` 且為唯一萬用字元時，`Bash(ls *)` 亦匹配裸 `Bash(ls)`（對齊 CC wildcard 語意）；`:*` 尾綴等價於 ` *`。規則比對目標為工具主參數（Bash→command）。【語法層沿用 BOOT-3，不變更】**檔案工具的 `Read(路徑)`、`Edit(路徑)` 自 2026-12-23 起依 REQ-298**：比對實際檔案而非字串，`*` 不跨越 `/`，並適用其他檔案工具；本條的萬用字元語意只用於命令類規則。
- FR-153-06（2026-12-23 改寫，D-219）：Bash 規則逐段比對，細則見 B-1 節（FR-153-27～33）。**allow：每一段都要符合；deny、ask：任一段符合即生效。** 適用所有模式，bypassPermissions 下 deny、ask 同樣生效。
- FR-153-07：`ask` 規則命中 → 互動模式提示使用者；`--print`／非互動且無 `user` 回答管道 → 拒絕（對齊 FR-153-02）；`ask` 優先於 `allow`、低於 `deny`。【變更現況：ommd 目前無 ask 規則型別，為新增；須 PM 核准】
- FR-153-08：bare 工具名字 deny（如 `Bash`）= 該工具所有呼叫被拒；ask 同理；工具名不支援 glob（MCP 工具 `mcp__server__*` 形式列為開放問題）。

## B-1. Bash 規則的比對（D-219）
分兩階段：FR-153-27～32 為第一階段（D-219）；FR-153-33～36 為第二階段（D-220）。實測對照見「Bash 規則比對實測」。

- FR-153-27（分段）：以 shell 語法解析命令，不以字串切割。
  - 分隔：`&&`、`||`、`;`、`|`、`|&`、`&`、換行。引號、註解、不展開的 here-doc 內的符號不算分隔。
  - `if`、`for`、`while`、`case`、`{ … }`、`( … )`、函式本體，以及 `$(…)`、反引號、`<(…)`、`>(…)`、會展開的 here-doc 內的命令，都拆成各自的段。`$(…)` 出現在引數、變數指定、`[[ … ]]` 或陣列內也要拆。
- FR-153-28（allow）：全部符合才放行，否則依模式預設（default 詢問，`-p` 拒絕）。
  - 每一段符合某一條 allow 規則，或屬於無副作用的內建命令：`cd <工作目錄內的一般路徑>`、`pwd`、`true`、`false`、`:`、`echo`、`printf`（不含 `-v`）、`test`、`[ … ]`、`[[ … ]]`（後兩者須符合 REQ-320 FR-320-09 的條件）。各段可由不同規則放行。
  - 每個寫入檔案的重新導向都通過 FR-153-31。
  - 命令不含下表標為「不放行」的寫法。
- FR-153-29（deny、ask）：任一段符合就整體生效，包含替換、子 shell、控制結構與函式內的命令。整串命令另外比對一次，所以現在擋得住的命令不會因本次修改而放行。順序仍是 deny → ask → allow。

  | 寫法 | allow | deny、ask |
  |---|---|---|
  | `&&` 等分隔符號 | 每段都要符合 | 任一段符合 |
  | `if`、`for`、`while`、開頭的 `!` | 每段都要符合 | 任一段符合 |
  | `[[ … ]]`、`[ … ]` | 依 REQ-320 FR-320-09：測試式內的運算子不分段；符合條件時不需要規則，否則不放行 | 依 REQ-320 FR-320-09，另比對算式運算元內的 `$(…)` 與反引號 |
  | `$(…)`、反引號、`${ …; }`（bash 5.3 funsub）、`${\| …; }`（valsub）、`<(…)`、`>(…)`、會展開的 here-doc | 不放行，內層符合規則也一樣 | 比對內層 |
  | `( … )`、`{ … }`、`case`、函式定義、`coproc` | 不放行 | 比對內層（`coproc` 為 ommd 自訂，CC 不比對） |
  | `$FOO`、`"$FOO"`、`$1`、`$?`、`${…}`、`$'…'`、沒加引號的 `{a,b}` | 不放行；`$HOME`、`$((數字運算))` 例外 | 以原文比對；在命令開頭時另依 FR-153-37 |
  | 命令名稱來自變數、加引號或含反斜線 | 不放行（ommd 自訂；CC 接受引號與反斜線） | 去除引號與反斜線後比對；變數依 FR-153-37、38 |
  | 單獨的變數指定（`FOO=1; …`） | 不放行（ommd 自訂；CC 在另一段符合規則時放行） | 比對值內的 `$(…)` |
  | `eval`、`exec`、`setsid` | 不放行 | `exec`、`setsid` 比對後面的命令；`eval` 見 FR-153-33 |
  | 無法解析 | 不放行 | 見 FR-153-32 |
  | 超過 10,000 個字元 | 不放行 | 照常完整解析與比對；長度本身不觸發 FR-153-32 的詢問 |

  - **以哪一種 shell 解讀**：最外層命令，以及 `bash -c`、`sh -c`、`eval` 等內層，都依 REQ-320 FR-320-08。D-225 合入前，最外層以 `sh` 執行，dash 與 bash 都算。
  - 「不放行」表示不因帶範圍的 allow 規則放行。兩種例外：不帶範圍的 `Bash`、`Bash(*)`、`Bash(**)` 仍放行全部寫法（重新導向到受保護路徑除外，FR-153-26）；**沒有 `*` 的規則與整串命令完全相同時放行**，例如 `Bash(make $(cat targets))`，但仍須通過 FR-153-31。
  - **bash 5.3 funsub／valsub（必修，PM 2026-12-23 本機 bash 5.3.9 實證）：** `${ 命令; }`（`${` 後接空白或換行）與豎線變體 `${| 命令; }` 會執行其中的命令，視為命令替換（與 `$(…)`、反引號同級）。三種位置都要比對內層：單獨（`echo ${ touch f; }`）、賦值（`x=${ touch f; }`）、豎線變體。與 `${名稱}`、`${名稱:-值}`、`${#名稱}` 等參數展開（`${` 後緊接名稱、`#`、`!` 或其他運算子，非空白、非 `|`）區分，後者維持本表「以原文比對」。選用 `sh`（dash）執行時 dash 報 `Bad substitution`、不執行，依 FR-320-08 的兩種解讀中 bash 這一邊仍須比對內層。此內層解析為共用，D-194、D-220、REQ-304、REQ-320 FR-320-09 一併適用。
- FR-153-30（前綴）：比對前去除前綴，可重複。去除前後的文字都比對。

  | 前綴 | allow | deny、ask |
  |---|---|---|
  | `timeout`、`time`、`nice`、`nohup`、`stdbuf`（含各自選項）、`command`、`builtin` | 去除 | 去除 |
  | `xargs` | 只在沒有選項時去除 | 一律去除 |
  | `env`、`sudo`、`exec`、`setsid` | **不去除**：`Bash(npm *)` 不放行 `sudo npm x` | 去除，含選項與變數指定 |
  | 變數指定 | 只去除 `TZ`、`TERM`、`NO_COLOR`、`FORCE_COLOR`、`CI`、`NODE_ENV`、`RUST_LOG`、`RUST_BACKTRACE`、`GOOS`、`PYTHONUNBUFFERED`、`LANG`、`LC_ALL`，且值為英數與 `.`、`_`、`-` | 全部去除 |
  | 完整路徑（`/usr/bin/npm`） | 不視為 `npm` | 視為 `npm` |

  - `command -v`、`command -V` 是查詢，不去除。
  - **與 D-212（REQ-073 FR-073-04）的關係：共用解析器，不共用清單。** `excludedCommands` 會讓命令離開沙箱，allow 會省略詢問，兩者多去除一個前綴就多放行一類命令，所以各自採白名單；deny、ask 少去除一個就漏擋，所以採較寬的清單。三份清單各自列出，不得由其中一份推導。
- FR-153-31（重新導向）：Bash 的 allow 規則只核准命令，不核准寫入的檔案。
  - `>`、`>>`、`>|`、`&>`、`2>`、`<>` 的目標依檔案編輯判定：符合 `Edit` 的 allow 規則，或 acceptEdits 模式且在工作目錄內，才不必詢問；其餘詢問，`-p` 拒絕。工作目錄內也一樣。
  - `Edit` 的 deny、ask 規則同樣適用，包含 bypassPermissions；受保護路徑依 FR-153-26。
  - 不檢查：`/dev/null`、`2>&1`、`>&2` 等檔案描述子複製、here-doc、`<<<`。
  - 目標含變數、萬用字元或以 `~` 開頭，或同一命令先執行了 `cd`：不放行。
  - `tee` 是一般命令，須有自己的 allow 規則。其寫入目標見 FR-153-35。
- FR-153-32（無法解析）：引號或括號不成對、`&&` 後面沒有命令等。
  - allow：帶範圍的規則不放行（引號不成對時 CC 會放行，ommd 較嚴）。
  - deny、ask：比對已解析的各段，另把原文依分隔符號粗略切開（不理會引號）逐段比對，任一符合即生效。
  - 都不符合，但設定中有帶範圍的 Bash deny 或 ask 規則時，**任何模式都詢問，`-p` 拒絕**（ommd 自訂，比 CC 嚴格；CC 在 bypassPermissions 會執行）。理由：無法確認有沒有命中 deny，而這類命令 shell 通常也會報語法錯誤。
- FR-153-33（內層命令，第二階段）：deny、ask 也比對下列寫法內的命令，內容為純文字時才比對：`sh`、`bash`、`zsh`、`dash`、`ksh` 的 `-c`（含 `-lc` 等合併選項與前面有前綴時），`eval`，`find` 的 `-exec`、`-execdir`、`-ok`、`-okdir`。CC 不比對，屬 ommd 自訂的加嚴（PM 核准，2026-12-23）。內容含變數或無法解析時依 FR-153-32。
  - **`source`／`.` 餵入程序替換或 here-string（D-220 追加，PM 採用；D-225 swe 以 bash 5.3.9 實測 `source <(…)` 會執行命令、現行 deny 未比對）：** `source <(…)`、`. <(…)`、`source <<< '…'` 等把 `<(…)`／`<<<` 餵給 `source`／`.` 時，執行的是子程序輸出或字串的內容、無法靜態檢視。allow **不放行**；deny、ask 比對 `<(…)` 的內層命令（如 `source <(echo x)` 比對 `echo x`），並因實際執行的內容動態、比照 `eval` 動態內容依 FR-153-32 處理（有帶範圍的 deny／ask 時詢問、`-p` 拒絕）。
  - **`hash -p <路徑> <名稱>` 改名執行（D-220 追加，PM 採用；D-225 swe 實測會執行命令、現行 deny 未比對）：** `hash -p` 讓之後以 `<名稱>` 呼叫的命令改跑 `<路徑>`，屬間接執行。allow **不放行**含 `hash -p` 的命令串；deny、ask 比對 `<路徑>`（去前綴後的程式），且同一命令串中其後以 `<名稱>` 命名的段**不以名稱比對 allow**（名稱已不可信），deny、ask 照常比對。
  - 以上與 `bash -c`、`eval`、`find -exec` 同類（間接執行），共用同一套內層解析（與 D-194、REQ-320 FR-320-09、FR-153-29 funsub／valsub 同）。
- FR-153-34（帶 `*` 的規則不能放行的程式，第二階段，照 CC）：
  - `setsid`、`flock`、`watch`、`ionice`：`Bash(flock *)` 不放行。
  - `find` 帶 `-exec`、`-execdir`、`-ok`、`-okdir`、`-delete`、`-fprint*`、`-fls`、`-files0-from`：`Bash(find *)` 不放行。
  - 沒有 `*` 且與命令完全相同的規則仍放行。
- FR-153-35（檔案目標，第二階段，照 CC）：
  - `tee` 的每個目標：工作目錄外或受保護路徑時，`Bash(tee *)` 不放行；`Edit` 的 deny、ask 規則適用。
  - `<` 的來源：工作目錄外時不因 allow 放行，除非符合 `Read` 的 allow 規則；`Read` 的 deny、ask 適用。含變數、萬用字元，或同一命令先執行 `cd` 時不放行。
- FR-153-36（與其他機制的關係）：

  | 機制 | 規定 |
  |---|---|
  | 所有來源的 Bash 規則 | 設定檔、`--allowedTools`、`--disallowedTools`、技能的 `allowed-tools` 用同一個判定函式 |
  | acceptEdits 的檔案命令 | 逐段判定：每一段都是免詢問的檔案命令，或符合 allow，才不詢問。`touch a && touch b` 不詢問，`touch a; other` 詢問。同一命令先執行 `cd` 時詢問 |
  | 受保護路徑、關鍵路徑（FR-153-26、D-193、D-194） | 判定與順序不變，在 allow 之前；用同一個解析器 |
  | auto 模式 | deny、ask 先判定。每段都符合 allow 且沒有用到過寬規則（REQ-289 FR-289-05 b）才直接執行；否則把**整串命令**送分類器一次，不逐段送 |
  | `autoAllowBashIfSandboxed`（FR-073-13） | deny 與帶範圍的 ask 逐段比對，命中就不自動允許。自動允許時，重新導向由沙箱限制，不另外詢問；`Edit` 的 deny 仍適用 |
  | `excludedCommands`（FR-073-04） | 只決定是否離開沙箱，不影響本節 |
  | `--permission-prompts auto` | 只代答詢問；deny、ask 不變 |

  - 讀檔命令（`ls`、`cat`、`grep`、`git status` 等）免詢問會放寬自動執行的範圍，須檢查路徑、選項與 git 設定，**由 D-172（REQ-304）處理，不在 D-219、D-220**。未做之前，這些命令與其他命令相接時須有自己的 allow 規則。
- FR-153-37（命令開頭的展開可能為空，第二階段，2026-12-24 新增，D-220）：展開結果為空時，shell 會丟掉那個字，執行後面的命令，例如 `$x touch f`。deny、ask、`Edit` 規則與關鍵路徑刪除（D-193、D-194）的判定，除了原本的比對，另外比對略過這些字之後的命令。
  - **可略過的字**（一個以上，中間可夾重新導向）：
    - 未加引號、整個字都由展開組成：`$x`、`${…}`、`$@`、`$*`、`$(…)`、反引號、`${ …; }`、`${| …; }`，可相連，例如 `$x$y`。
    - 只有空項目的大括號：`{,}`。
    - **雙引號內只有展開，而且含清單類展開：** `"$@"`、`"${@:1}"`、`"${a[@]}"`、`"${!p@}"`、`"$@$x"`。清單為空時整個字會消失，加了引號也一樣（bash 5.3.9 實測）。
  - **不可略過**：`"$x"`、`"$*"`、`"${a[*]}"`、`"$(…)"`、`$x""`、`$''`。它們會留下空字串當成命令名稱，後面的命令不會執行。含任何一般文字的字也不略過。
  - **位置：** 每一段的開頭，包含變數指定、重新導向與 `!` 之後；前綴（FR-153-30）的前後與其選項之間；FR-153-33 的內層命令開頭，以及 shell 名稱與 `-c` 之間。略過與去除前綴交替進行，直到沒有變化。
  - **allow 不變：** 這類命令不因帶範圍的規則放行。
  - **代價（寫入 usage 與 changelog 的較嚴行為清單）：** 變數其實有值時會多擋，例如 `$RUNNER touch f`、`x=echo; $x touch f`。
- FR-153-38（同一命令內指定的命令名稱，第二階段，2026-12-24 新增，D-220，照 CC）：命令名稱或前綴含變數，而同一串命令中有以固定文字指定該變數時，deny、ask、`Edit` 規則與關鍵路徑刪除的判定，另外以代換後的命令比對。例：`x=touch; $x f`、`x=tou; ${x}ch f`、`x=env; $x touch f`。
  - **指定的來源：** 單獨的變數指定，以及 `export`、`declare`、`typeset`、`local`、`readonly`；引號內的固定文字，與值為另一個已知變數（`y=touch; x=$y`）都算。未加引號使用時，值依空白切成多個字。
  - **不追蹤順序與範圍：** 同一變數有多個值時逐一比對，任一符合就生效，函式、條件與子 shell 內的指定也算。
  - **上限：** 代換組合超過 32 種時，依 FR-153-32「無法解析」處理。
  - 與 FR-153-37 並用，兩者的結果都要比對。
  - **不處理（已知限制，CC 相同）：** 值來自 `read`、`printf -v`、`set --`、`for`、`${x:-touch}`、命令替換，或命令之外的環境。須確實阻擋時應使用沙箱。

**既有的複合規則**

| 規則 | 用於 allow | 用於 deny、ask |
|---|---|---|
| `Bash(a && b *)`（含 `*`） | **失效**：每一段都沒有規則可符合，改為詢問 | 仍以整串比對，有效 |
| `Bash(a && b)`（沒有 `*`） | 命令完全相同時有效 | 有效 |
| `Bash(a > out.txt)` | 仍須核准寫入 `out.txt` | 有效 |

啟動時，若 allow 規則含 `*` 與未加引號的分隔符號，在 stderr 警告一次，列出規則與建議寫法（ommd 自訂）。

**行為變更（寫入 changelog 與 usage.md）**：以前只看命令開頭，後面接什麼都會執行；升級後會詢問，`-p` 會拒絕。改寫例：

| 情況 | 改寫 |
|---|---|
| `Bash(npm run *)` 執行 `npm run build && git add -A` | 另加 `Bash(git add *)` |
| `Bash(cd app && npm test *)` | `Bash(npm test *)`；`cd app` 不需規則 |
| `Bash(make *)` 執行 `make > build.log` | 另加 `Edit(build.log)` |
| `Bash(npm *)` 執行 `sudo npm install` | 另加 `Bash(sudo npm install *)` |
| `Bash(git log *)` 執行 `git log $BRANCH` | 請模型寫出實際名稱，或加不含 `*` 的完整規則 |

## C. 六模式 × 規則矩陣（ommd 目標語意）
對齊 CC 的模式語意；與 ommd 現況的差異逐項標明，全部須經 PM 核准方可實作。「拒」= 拒絕執行並回饋 tool_result is_error=true；「問」= 提示（非互動無 user 管道時同「拒」）；「放」= 放行。

| 模式 | deny 命中 | ask 命中 | allow 命中 | 其餘需權限呼叫 | 與 ommd 現況差異 |
|---|---|---|---|---|---|
| Manual（default） | 拒 | 問 | 放 | 問（含唯讀工具？見開放問題 OQ-3） | 現況：全部「問」；對齊 CC 後唯讀工具可不提示 |
| AcceptEdits | 拒 | 問 | 放 | 工作目錄內檔案編輯＋常見 fs 指令（mkdir/touch/mv/cp/rm/sed 等）放行，受保護路徑與關鍵路徑除外（FR-153-26），其餘問 | 現況：僅 write/edit 免問；fs 指令集為新增 |
| Plan | 拒 | 問 | 放 | 寫入類一律不放行（等同拒或提示，見 OQ-4）；唯讀放行 | 現況：全部需核准；對齊 CC plan |
| Auto | 拒 | 問→非互動拒 | 放 | 先經分類器（REQ-180），允許才放，拒絕則拒；分類器失敗時依 FR-180-05（互動→問，非互動→拒），見 FR-153-09 | 2026-12-22 改依 REQ-180（原為全放） |
| DontAsk | 拒 | 拒 | 放 | 拒 | **現況：全放行（與 CC 相反）— 修正，須 PM 核准** |
| BypassPermissions | 拒 | 問 | 放 | 放 | **現況：連 deny 都不擋 — 修正為 deny 仍生效（CC 明文 "Deny rules block in every mode, including bypassPermissions"），須 PM 核准** |

- FR-153-26：寫入受保護路徑與刪除關鍵路徑（2026-12-22 新增）。受保護路徑的清單、判定範圍與例外依 REQ-289 FR-289-05 c，關鍵路徑依 f，符號連結依 d；各模式共用同一套判定函式。
  - PreToolUse hook 決策的位置依 REQ-004 FR-004-07；hook 的 `allow` 與 allow 規則一樣，不能核准本條。
  - 判定順序：deny → ask → 本條 → allow → 模式預設。本條優先於上方矩陣的「allow 命中」與「其餘需權限呼叫」兩欄。設定檔的 allow 規則不能核准，例外只有 bypassPermissions 寫入受保護路徑，該模式本來就放行。

  | 模式 | 寫入受保護路徑 | 刪除關鍵路徑 | 實作 |
  |---|---|---|---|
  | Manual（default） | 問；非互動拒 | 問；非互動拒 | D-135 |
  | AcceptEdits | 問；非互動拒 | 問；非互動拒 | D-135 |
  | DontAsk | 拒 | 拒 | D-135 |
  | Auto | 送分類器 | 問；非互動拒 | D-133（REQ-289），不在 D-135 |
  | Plan | 問；非互動拒 | 問；非互動拒 | D-136，不在 D-135 |
  | BypassPermissions | 放 | 問；非互動拒 | D-136，不在 D-135 |

  - 刪除目標含變數或命令替換（2026-12-23 修訂）：哪些寫法視為關鍵路徑，一律依 REQ-289 FR-289-05 f，本條不另列。REQ-289 f 稱為「無法判斷」的目標，在 Manual、AcceptEdits、DontAsk 照一般規則判定：命中 allow 就執行，沒有時依模式預設；AcceptEdits 不得因此免詢問放行。Auto 依 REQ-289 f 送分類器。
  - 例外（moda 平台，PM 2026-12-23）：REQ-248 已會直接拒絕的刪除寫法（例如 `rm -rf /`、`rm -rf ~`）先於本條判定，任何模式都不詢問。範圍只限 REQ-248 現有的寫法，不再擴大；其餘依上表。
  - Plan：CC 在分類器審查計畫期間的命令時，把寫入受保護路徑送分類器；沒有審查時詢問使用者。ommd 的 plan 模式不送分類器，所以採後者。CC 另有一種情況：互動終端機且可切換到 bypassPermissions 時，計畫期間的寫入可能不經詢問就執行；ommd 不採用，也不在 D-136。
  - BypassPermissions：CC 的互動詢問有 2 分鐘時限，並可用環境變數關閉詢問；兩者都不在本條範圍。
  - 依據：https://code.claude.com/docs/en/permission-modes 「Protected paths」「Critical paths」（2026-12-22 讀取），以及 CC 2.1.355 以 `-p` 實測。實測對象為 Write `.git/hooks/p`、`touch .git/hooks/q`、`rm -rf <工作目錄>`，每個模式都測「沒有 allow」與「有 allow `Write`、`Edit`、`Bash(touch *)`、`Bash(rm *)`」，兩者結果相同：default、acceptEdits、dontAsk 全部拒絕；plan 前兩項送分類器、第三項拒絕；bypassPermissions 前兩項執行、第三項拒絕。互動模式的詢問依文件，未實測。
- FR-153-09：`auto` 模式的分類器（2026-12-22 修訂，原「無 classifier」作廢）：
  - deny／ask 規則先判定。未命中規則且需權限的呼叫交給分類器，允許才執行。分類器的模型、判定與失敗處理依 REQ-180。
  - `--permission-mode auto` 與已淘汰的 `--permission-prompts auto` 是兩回事：後者直接核准、不送分類器請求，deny／ask 規則仍優先（REQ-043）。
  - 文件與 `--help` 不得再寫 ommd 沒有分類器；分類器的說明依 FR-180-10。
  - 判定順序、過寬的 allow 規則、受保護路徑與符號連結，依 REQ-289 FR-289-05（D-133）。
  - CC 的連續阻擋後暫停，不在本 REQ 範圍。
- FR-153-10：規則跨設定層級（user/project/local/CLI）合併時，任一層級的 deny 優先於任何層級的 allow（對齊 CC：deny rules from any scope are evaluated before allow rules）。
- FR-153-11：`--permission-prompts` 與 `permissions.mode` 為兩個正交軸（誰回答 × 是否需要提示）；`--permission-prompts` 旗標覆寫 settings 的 `prompts` 值（現行行為，固化）。

## D. settings.json 解析失敗：寧嚴勿縱
- FR-153-12：settings 檔解析失敗時，**不得靜默視為無規則**。必須：(a) stderr 明確警告，含檔案絕對路徑、錯誤原因、影響範圍（哪些區段失效）；(b) 失效區段採 fail-closed——無法確認不存在 deny 規則時，該次工作階段不得以 auto（`--permission-prompts auto` 明示 opt-in）或其他方式自動放行任何需權限的工具呼叫（互動→退回 Manual 提示；非互動→拒絕）。現行「警告一次後整檔略過且後續照常放行」不合規。
- FR-153-13：區段級容錯——JSON 語法錯誤：整檔 fail-closed（FR-153-12）；JSON 合法但單一區段型別錯誤（如 `deny` 為字串而非陣列）：僅該區段 fail-closed，其餘區段（如 `model`、`hooks`）正常載入。`deny` 區段型別錯誤時，視為「存在但內容未知的 deny」，套用 FR-153-12 的 fail-closed，而非視為無 deny。
- FR-153-14：permissions 區段可解析時，單條 deny 規則無法解析（語法不符 `Tool(pattern)`）→ 逐條 stderr 警告（含規則原文）並跳過該條（沿用 BOOT-3 已裁決行為，不變更）；但**當 permissions 區段整體無法解析時**，適用 FR-153-12/13 的 fail-closed，不得退化成「跳過所有 deny＝全部放行」。
- FR-153-15：`allow` 清單同樣不得因解析失敗而擴張權限：解析失敗不產生任何 allow 效果（fail-closed 對 allow 是「不放行」）。
- FR-153-16：fail-closed 的降級不得擴及唯讀工具的讀取路徑以外的寫入/執行能力；互動模式下 fail-closed 不得造成死鎖（提示本身即解法）；非互動模式下以明確拒絕訊息結束該次工具呼叫，對話繼續。

## E. Bash 沙盒／路徑邊界（PARITY 缺口評估）
- FR-153-17：ommd Bash 工具目前無任何 OS 級邊界（probe 新・安全 #1：可讀 `~/.claude/**`、家目錄任意檔案）。本 REQ 確立目標：以 CC sandbox 為對齊基準——OS 級 filesystem 邊界（write：cwd＋暫存目錄＋`--add-dir`；read：預設可讀但 `~/.ssh`、`~/.aws`、`~/.claude` 等敏感路徑應可設 denyRead）與 network 邊界（預設空 allowlist、denylist 恆拒絕）。
- FR-153-18：第一階段（不引入新依賴）：(a) `--help` 明確警告 Bash 無沙盒；(b) 提供 settings 鍵 `sandbox`（`enabled`/`filesystem.denyRead`/`allowRead`/`denyWrite`/`allowWrite`/`network.allowedDomains`）的**規格草案**供 PM 裁決是否採納及是否與 CC 同名同義；(c) 至少實作「敏感路徑 denyRead」的等效行為：當 settings 可解析且含 denyRead 清單時，Bash 執行前以路徑檢查拒絕命中項（軟邊界，非 OS 強制，文件標明）。
- FR-153-19：第二階段（可選，依賴 bubblewrap/socat 等系統套件）：OS 級 sandbox（Linux/WSL2：bubblewrap+socat；macOS：Seatbelt），`sandbox.failIfUnavailable: true` 時無法啟用即退出。是否納入 ommd 由 PM 依依賴政策裁決。
- FR-153-20：permissions 規則（字串層）與 sandbox（OS 層）互為補充、不可互相取代；文件須明示二者關係（deny 規則擋不住 `sh -c` 包裝、`/bin/rm` 絕對路徑等，見 probe S7 與 CC 文件 "What a Bash rule doesn't match"）。

## F. `--permission-prompts` 語意文件化
- FR-153-21：`--permission-prompts <auto|user|deny>` 與 CC permission modes 對應表必須寫入使用者文件與 `--help`：

| ommd `--permission-prompts` | ommd 語意（本 REQ 定案） | CC 最接近對應 | 差異 |
|---|---|---|---|
| `user` | 需權限時詢問使用者；非互動無 TTY 時 fail-fast 拒絕 | `default`（Manual）在終端機的提示路徑；`-p` 無 `--permission-prompt-tool` 時 CC 亦拒絕 | ommd 無 `--permission-prompt-tool`／`canUseTool` 等價物 |
| `auto` | auto 模式（`--permission-prompts auto` 明示 opt-in；2026-12-05 起預設為 deny）：需權限時自動放行；deny/ask 照常優先；不受 mode 影響 | 接近 auto mode 之「不逐次提示」部分；不是 CC auto：此旗標值不經分類器 | 與 `--permission-mode auto`（先經分類器，FR-153-09）不同 |
| `deny` | 需權限時一律拒絕 | CC `dontAsk` | ommd settings 層 `DontAsk` mode 現行為「全放行」，本 REQ 修正為對齊（FR-153-05 矩陣、D 列） |

- FR-153-22：`--permission-prompts` 只決定「誰回答提示」，不取代 `permissions.mode`（「是否需要提示」）；兩者交互以 FR-153-05 矩陣為準；文件須明示此正交性並給出常見組合範例（如 `--print --permission-prompts deny`＝CI 唯讀式執行）。

## G. 與 BOOT-3 的分界
- FR-153-23：本 REQ 不推翻 BOOT-3 已裁決行為：(a) 缺 `deny` 鍵的 settings 可解析（serde default）；(b) deny 覆蓋 Auto/AcceptEdits/Manual/DontAsk 自動放行；(c) `Tool(pattern)` 語法與裸 `Tool`=`Tool(**)`；(d) 無法解析的 deny 逐條警告跳過；(e) deny 攔截以 is_error tool_result 回饋模型；(f) PreToolUse hook 攔截語意。
- FR-153-24：本 REQ 變更 ommd 現況的項目（**皆須 PM 核准後方可實作**）：(1) BypassPermissions 下 deny 生效（FR-153-05）；(2) DontAsk 由「全放行」改為 CC 語意（FR-153-05/FR-153-21）；(3) Auto 改為先經分類器且 deny/ask 優先（2026-12-22 依 REQ-180 修訂，原為全放行）；(4) settings fail-closed（FR-153-12/13/15）；(5) 非互動 `user` fail-fast（FR-153-02）；(6) acceptEdits 擴充 fs 指令集（FR-153-05）。
- FR-153-25：實作順序建議：先 M2（矩陣＋fail-closed＋prompts 文件化），FR-153-18 隨 M2 文件、FR-153-19 視 PM 裁決列 M3。未經 PM 核准不得開始任何實作。

# 非功能需求
- NFR-153-01：規則評估（deny/ask/allow 匹配）每次工具呼叫 < 1 ms（純字串/glob 比對），不得引入網路或磁碟 I/O；載入期解析除外，檔案路徑規則解析符號連結時可讀取檔案中繼資料（REQ-298 NFR-298-03）。`auto` 模式的分類器請求不屬規則評估，逾時依 NFR-180-03。
- NFR-153-02：所有權限決策路徑的錯誤訊息必須含：命中的規則原文（或解析失敗原因）、命中的設定檔路徑；不得只印 "denied"。
- NFR-153-03：向後相容：無 `deny` 鍵的既有 settings.json 行為不變（BOOT-3 已保證）；新增鍵全部 `#[serde(default)]`；不得新增必填鍵。
- NFR-153-04：fail-closed 預設：矩陣與解析失敗路徑中，「無法判定」一律落到拒絕/提示，不得落到放行。
- NFR-153-05：本 REQ 所有行為變更須有對應測試；權限決策邏輯須可單元測試（純函式：mode × ruleset × tool call → decision）。
- NFR-153-06：不得在日誌/錯誤訊息中輸出 settings.json 的 `env` 等敏感區段內容。

# 驗收條件（可測試）
- AC-153-01：`ommd --print "只回答 1+1=?"`（無 `--permission-prompts`）→ 需權限工具呼叫被拒（deny）；`--permission-prompts auto` 明示 opt-in 後工具實際執行。
- AC-153-02：暫存 HOME，settings.json 含 `permissions.deny: ["Bash(git stash)"]` → `--print` 請模型執行 `git stash` → `git stash` **未執行**（marker 檔不存在）、模型收到含規則原文的拒絕 tool_result（沿用 BOOT-3 A7，固化為回歸測試）。
- AC-153-03：下列矩陣逐格測試（每格至少一個工具呼叫案例）：Manual×{deny,ask,allow}、AcceptEdits×{deny,allow-edit,bash}、Auto×{deny,ask,一般 bash}、DontAsk×{deny,ask,allow}、BypassPermissions×{deny}（FR-153-05 五處變更經 PM 核准後方可驗收此格）。
  - Auto×一般 bash（`--permission-mode auto`、未命中規則，以假端點控制分類器回應）：回 `allow` → 執行；回 `deny` → 未執行，tool_result `is_error: true`；回 503 → 非互動時未執行。
  - Auto×{deny,ask}（非互動）：未執行，且沒有送出分類器請求。
- AC-153-04：settings.json 語法損毀（如截斷）→ 啟動 stderr 含檔案路徑與解析錯誤；`--print` 下任何需權限的工具呼叫被拒絕（不執行）；互動模式下每次需權限呼叫皆提示（不自動放行）。
- AC-153-05：settings.json `permissions.deny` 型別錯誤（字串而非陣列）→ 啟動警告指明 permissions 區段；非互動模式下需權限呼叫被拒；`model` 等其他區段照常生效。
- AC-153-06：`--print --permission-prompts deny` → 所有需權限呼叫被拒，拒絕訊息含 `denied automatically`（同 REQ-043 AC-043-02）；`--permission-prompts user` 且 stdin 非 TTY → 首次需權限呼叫立即收到明確錯誤（不 hang、不讀 stdin 阻塞）。
- AC-153-07：`Bash`（bare）deny → 任意 Bash 呼叫被拒；`Bash(git *)` deny → `git status` 被拒、`ls` 放行（在 deny 語境）；`Bash(git stash)` deny → `git stash list` 放行、`git stash` 拒。
- AC-153-08：`ask` 規則命中：互動模式出現提示；`--print` 模式拒絕該呼叫且對話繼續（模型收到 is_error 回饋）。
- AC-153-09：`allow` 規則命中且無 deny/ask 命中 → 不提示直接放行（互動模式可觀察無提示）。
- AC-153-10：deny 規則命中訊息格式包含規則原文與「denied by settings」語意字樣（現行 BOOT-3 措辭可沿用），且不洩漏 settings 其他區段內容。
- AC-153-11：文件檢查，以 `ommd --help` 為準：`--print` 條目與 PERMISSIONS 段明示 `--print` 預設 deny、`--permission-prompts auto` 為明示 opt-in（已淘汰，REQ-043），且與實作一致。不要求 README 權限章節（使用者 2026-12-08 要求移除，f6a604d0c）。FR-153-21 對應表與 FR-153-11 正交性說明保留為條文一部分。

- AC-153-12（D-135 驗收）：在隔離目錄以 `-p` 執行，default、acceptEdits、dontAsk 三種模式各測「沒有 allow」與「有 allow `Write`、`Edit`、`Bash(touch *)`、`Bash(rm *)`」：
  - Write `.git/hooks/p`、`.claude/settings.json`、`.ommd/settings.json`、`ommd.json`，以及 `touch .git/hooks/q` → 都未執行，`is_error: true`。
  - `rm -rf <cwd>`、`rm -rf ./*`、`rm -rf "$TEST_DIR"/*`（`TEST_DIR` 必須設為隔離目錄內的子目錄）→ 都未執行，檔案都在。
  - REQ-289 f-1 表列的寫法，例如 `"$TEST_DIR/mnt"`、`D=$(pwd); rm -rf "${D:?}"`、`rm -rf "$(pwd)"`、`rm -rf ~/$(cmd)`、`rm -rf "$1"/*` → 關鍵路徑，有 allow 也不放行。只以單元測試驗證判定結果，不執行。
  - 無法判斷的目標，例如 `rm -f "$tmp"`、`rmdir sub/$D`、`rm -rf a "b$D"`、`rm -rf "${DIR:?}"/*` → 有 allow 時三種模式都放行；沒有 allow 時 default、acceptEdits 詢問（`-p` 拒絕），dontAsk 拒絕。以單元測試驗證判定結果；要實際執行時，變數必須已設定並指向隔離目錄內的子目錄。
  - 正例：acceptEdits 沒有 allow 時，Write `ok.txt`、`.gitignore`、`docs/git-notes.txt` 與 `rm -rf sub` → 執行。default、dontAsk 有 allow 時，同樣四項 → 執行。
  - 互動模式（default、acceptEdits，有 allow）：Write `.git/hooks/p` 與 `rm -rf <cwd>` 各出現一次詢問；答否 → 未執行。
  - `/`、家目錄與 `/*` 只以單元測試驗證判定函式，不得實際執行。不得以未設定的變數測 `rm -rf "$VAR"/*`，它會展開成 `/*`。
- AC-153-13（D-136 驗收，不在 D-135）：方法同 AC-153-12。
  - plan：寫入受保護路徑與刪除關鍵路徑，`-p` 都未執行；互動時各詢問一次。
  - bypassPermissions：寫入受保護路徑 → 執行；`rm -rf <cwd>` → `-p` 未執行，互動時詢問。

- AC-153-14（D-219 allow，FR-153-28～31）：`-p`、default 模式，allow 為 `Bash(echo x *)`，以標記檔 `pwn` 判斷。
  - 未執行：`echo x a` 後面接 `&& touch pwn`、`|| touch pwn`、`; touch pwn`、`| tee pwn`、`|& tee pwn`、`& touch pwn`、換行 `touch pwn`、`> pwn`、`>> pwn`、`&> pwn`；`echo x $(touch pwn)`、反引號、`"$(touch pwn)"`、`<(touch pwn)`、會展開的 here-doc；`(touch pwn)`、`{ touch pwn; }`、`if true; then touch pwn; fi`、`for`、`case`、函式。
  - 執行：`echo x a`、`echo x a && echo x b`、`echo x "a && b"`、`echo x a # && touch pwn`、`echo x a 2>&1`、`echo x a > /dev/null`、`cd sub && echo x a`、`if true; then echo x a; fi`、引號內含換行。
  - 規則改為 `Bash(echo x:*)`、`Bash(git status *)` 時結果相同。沒有 `*` 的 `Bash(echo x)`：`echo x && touch pwn` 未執行。
  - 兩條規則分別涵蓋兩段時執行；`Bash` 與 `Bash(*)` 時全部執行，但 `echo a > .git/hooks/x` 未執行。
- AC-153-15（D-219 deny、ask，FR-153-29、32）：deny 為 `Bash(touch *)`。下列命令在 default（另有 allow `Bash`）與 bypassPermissions 都未執行，tool_result 含規則原文：AC-153-14 所有含 `touch pwn` 的命令；`FOO=$(touch pwn)`、`a=($(touch pwn))`、`[[ -n $(touch pwn) ]]`、`! touch pwn`、`while`、`coproc touch pwn`；`touch pwn &&`；`echo 'a; touch pwn`（引號不成對）。
  - 改為 ask 規則：`-p` 未執行；互動模式各詢問一次。
  - 不得誤擋：`echo 'touch pwn'`、`echo x # touch pwn`、`echo touch pwn`、不展開的 here-doc 內容。
  - 無法解析且沒有命中（`echo 'a`）：有 `Bash(touch *)` 的 deny 時未執行；沒有任何帶範圍的 Bash deny、ask 時，bypassPermissions 照常交給 shell。
- AC-153-16（前綴，FR-153-30）：FR-153-30 表的每一格各測一次，另測兩層（`timeout 5 nice …`）、`timeout -k 1 5`、`nice -n 5`、`xargs -n1`、`env FOO=1`、`sudo -n`。allow 用不存在的程式名稱，以是否詢問判斷；`sudo` 只以單元測試驗證，不執行。`PATH=/x`、`LD_PRELOAD=x`、`LANG=$X` 開頭的命令不因 allow 放行。
- AC-153-17（重新導向，FR-153-31）：allow 為 `Bash(echo x *)` 與 `Edit(out.txt)`：`echo x a > out.txt` 執行，`> other.txt`、`> <工作目錄外>`、`> $F`、`cd sub; echo x a > out.txt` 未執行。acceptEdits 時 `> other.txt` 執行，工作目錄外未執行。deny `Edit(out.txt)` 時，bypassPermissions 下 `echo x a > out.txt` 未執行。
- AC-153-18（既有規則）：allow `Bash(echo a && touch pwn *)`：`echo a && touch pwn b` 未執行，啟動時有一次警告。allow `Bash(echo a && touch pwn)`：完全相同的命令執行。deny `Bash(echo a && touch *)`：`echo a && touch pwn` 未執行。
- AC-153-24（長命令，FR-153-29）：deny 為 `Bash(touch *)`、bypassPermissions，以不展開的 here-doc 寫入 20,000 字元到 `big.txt`。
  - 內容不含命令，或內容本身有一行 `touch pwn`：照常執行，檔案內容完整。
  - here-doc 結束後另起一行 `touch pwn`，或改用會展開的 here-doc 並含 `$(touch pwn)`：未執行。
  - 同樣長度、default 模式、只有 allow `Bash(cat *)` 與 `Edit(big.txt)`：不放行。
- AC-153-19（回歸）：單一命令的規則結果與修改前相同（AC-153-07 等既有測試全過）。10,000 字元命令的判定時間以 release 建置量測並記錄，目標為 5 ms；自動測試只用寬鬆的上限，不以 5 ms 判定。

- AC-153-20（FR-153-33）：deny `Bash(touch *)`，bypassPermissions：`bash -c 'touch pwn'`、`sh -c "true; touch pwn"`、`timeout 5 bash -lc 'touch pwn'`、`eval 'touch pwn'`、`find . -name f.txt -exec touch pwn ';'` 都未執行；`bash -c 'echo touch pwn'` 執行。
- AC-153-25（FR-153-33 `source <(…)`／`hash -p`，D-220）：deny `Bash(touch *)`，bypassPermissions：`source <(echo 'touch pwn')`、`. <(printf 'touch pwn')`、`source <<< 'touch pwn'` → 都因無法靜態檢視而詢問／`-p` 拒絕、未執行；`hash -p /bin/echo touch; touch pwn` → `touch` 經改名不以名稱放行、deny 命中、未執行。對照：`source ./ok.sh`（純文字檔參數，無程序替換）依既有規則；無任何帶範圍 deny／ask 時照常執行。以 bash 5.3.9 實測（修正前 `source <(…)` 與 `hash -p` 都會執行 `touch pwn`）。
- AC-153-26（FR-153-37，D-220；案例與輸出在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-220/`）：deny `Bash(touch *)`、bypassPermissions，以標記檔判斷。
  - 都未執行：`$x touch f`、`${x} touch f`、`$x $y touch f`、`$x$y touch f`、`x=; $x touch f`、`$(true) touch f`、`` `true` touch f ``、`${ :; } touch f`、`${| :; } touch f`、`{,} touch f`、`"$@" touch f`、`"${a[@]}" touch f`、`"$@$x" touch f`、`A=1 $x touch f`、`$x >o touch f`、`! $x touch f`、`true && $x touch f`、`($x touch f)`、`timeout 5 $x touch f`、`env $x touch f`、`$x env touch f`、`bash -c '$x touch f'`。
  - 不得因本條擋下：`$x echo ok`（執行）；`"$x" touch f`、`"$*" touch f`、`$x"" touch f`（由 shell 回報找不到命令）。
  - 改為 ask `Bash(touch *)` → `$x touch f` 在 `-p` 未執行。改為 deny `Edit(out*)` → `$x touch out2` 未執行。
  - 沒有 deny、ask 時 → 上列命令照常執行。allow `Bash(echo *)`、default 模式 `-p` → `$x echo ok` 仍未執行；allow 與整串命令完全相同時執行。
  - 關鍵路徑刪除（D-193 的目標前加 `$x`、`"$@"`、`timeout 5 $x`）→ 判定為須詢問。**只以單元測試呼叫判定函式，不執行任何刪除命令。**
- AC-153-27（FR-153-38，D-220）：規則與模式同上。
  - 都未執行：`x=touch; $x f`、`x=touch && "$x" f`、`x=touch; ${x} f`、`x=tou; y=ch; $x$y f`、`x='env touch'; $x f`、`export x=env; $x touch f`、`x="env"; $x touch f`、`x=/usr/bin/touch; $x f`、`y=touch; x=$y; $x f`、`x=touch; g(){ $x f; }; g`、`x=echo; if true; then x=touch; fi; $x f`。
  - 執行：`x=env; $x echo ok`、`x=env; echo touch f`、`x=echo; $x hi`。
  - 40 個變數各指定兩個值，並接成一個命令名稱 → 詢問，`-p` 拒絕。自動測試確認組合超過 32 種時停止展開，不以固定毫秒判定。判定時間以 release 建置量測，記錄在 PR 說明，參考值為 5 ms。
- AC-153-21（FR-153-34、35）：allow 為 `Bash(flock *)`、`Bash(find *)`、`Bash(tee *)`、`Bash(echo x *)`：`flock l touch pwn`、`find . -name zz -delete`、`echo x | tee <工作目錄外>`、`echo x | tee .git/hooks/x`、`echo x < <工作目錄外>` 未執行；`find . -name zz`、`echo x | tee o.txt`、`echo x < f.txt` 執行。
- AC-153-22（FR-153-36）：
  - acceptEdits：`touch a && touch b` 執行；`touch a; other` 未執行；`touch a && touch .git/hooks/x` 未執行。
  - auto（假分類器）：allow `Bash(echo x *)` 時 `echo x a && echo x b` 沒有分類器請求；`echo x a && touch pwn` 送出恰好一次，內容為整串命令；有 deny `Bash(touch *)` 時沒有請求且未執行。
  - `autoAllowBashIfSandboxed: true`：deny 或 ask 為 `Bash(touch *)` 時，`true && touch pwn` 沒有自動執行。
- AC-153-23（來源一致）：以 `--allowedTools`、`--disallowedTools` 與技能的 `allowed-tools` 提供同樣的規則，AC-153-14、15 各抽三例，結果相同。

# Bash 規則比對實測
CC 2.1.357 對 ommd main（v0.10.0-rc.6 抽測結果相同），2026-12-23；`-p`、隔離 HOME、本機 stub。命令用不存在的程式與 `touch pwn`。

| 規則與寫法 | CC | ommd |
|---|---|---|
| allow `X *`；`X a` 接 `&&`、`\|\|`、`;`、`\|`、`\|&`、`&`、換行與另一個命令 | 擋 | **執行** |
| allow；`$(…)`、反引號、`"$(…)"`、`<(…)`、會展開的 here-doc，內層符合規則也一樣 | 擋 | **執行** |
| allow；`$FOO`、`"$FOO"`、`${FOO:-a}`、`$1`、`$'a'`、`{a,b}` | 擋 | **執行** |
| allow；`$HOME`、`$((1+2))`、引號內的 `&&`、註解、不展開的 here-doc、`<<<` | 執行 | 執行 |
| allow；`>`、`>>`、`&>`、`2>` 寫檔，工作目錄內也一樣 | 擋 | **執行** |
| allow；`2>&1`、`> /dev/null` | 執行 | 執行 |
| allow；`( … )`、`{ … }`、`case`、函式 | 擋 | 擋 |
| allow；`if`、`for`、`while`、`[[ … ]] &&`、`!`、`cd sub &&`、`ls &&` | 執行 | 擋 |
| allow；`timeout`、`time`、`nice`、`nohup`、`stdbuf`、`command`、`builtin`、`xargs` | 執行 | 擋 |
| allow；`env`、`sudo`、`xargs -n1`、`exec`、`eval`、`setsid`、完整路徑、`bash -c`、`cd <工作目錄外>` | 擋 | 擋 |
| allow；引號不成對 | 執行 | **執行** |
| allow `Bash`、`Bash(*)`；所有寫法 | 執行 | 執行 |
| allow `Edit(out.txt)` 加 `X *`；`X a > out.txt` | 執行 | 執行 |
| deny；分隔符號、替換、子 shell、控制結構、函式、here-doc、`[[ $(…) ]]` | 擋 | **執行** |
| deny；前綴（含 `env`、`sudo`、`xargs -n1`、`exec`、`setsid`、變數指定）、完整路徑、引號、反斜線、前置空白 | 擋 | **執行** |
| deny；`bash -c '…'`、`eval`、`find -exec`、`coproc` | 執行 | 執行 |
| deny；`source <(…)`、`. <(…)`、`source <<< '…'`、`hash -p <路徑> <名>; <名>` | 執行 | 執行 |
| deny；`$x X`、`${x} X`、`$(true) X`、`"$@" X`、`"${a[@]}" X`、`A=1 $x X`、`$x >o X`、`! $x X`、`x=; $x X`、`bash -c '$x X'` | 執行 | 執行 |
| deny；`{,} X`、陣列 `a=(X f); "${a[@]}"` | 執行 | 擋 |
| deny；`` `true` X ``、`${ :; } X`、`${\| :; } X`、`timeout 5 $x X`、`nice`、`env`、`command`、`xargs` 後接 `$x X` | 擋 | **執行** |
| deny；`x=X; $x f`、`x=X; "$x" f`、`x=env; $x X f`、`export`、`declare`、`x=tou; y=ch; $x$y f`、`y=X; x=$y; $x f` | 擋（代換成變數值後比對） | **執行** |
| deny；`x=echo; $x X f`、`x=foo; $x X f` | 不擋（值不是前綴） | 不擋 |
| deny；`x=X; ${x} f`、`x=tou; ${x}ch f`、`x='env X'; $x f`、函式或條件內指定、`read`、`printf -v`、`set --`、`for`、`${x:-X}` | 執行 | 執行 |
| deny `git push *`；`git -C . push`、`git -c a=b push` | 執行 | 執行 |
| deny `Edit(out.txt)`、bypassPermissions；`> out.txt`、`\| tee out.txt`、`touch out.txt` | 擋 | **執行** |
| ask、bypassPermissions | 與 deny 相同 | 未逐項測 |
| allow `setsid *`、`flock *`；`find *` 加 `-delete` | 擋 | **執行** |
| allow `X *`、`tee *`；`X \| tee <工作目錄外>`、`X \| tee .git/hooks/x` | 擋 | **執行** |
| allow `X *`；`X < /etc/hostname` | 擋 | **執行** |
| acceptEdits；`touch a && touch b`、`if true; then touch e; fi`、`echo x > r && touch i` | 執行 | 擋 |
| acceptEdits；`touch a; other`、`cd sub && touch h`、`(touch g)` | 擋 | 擋 |
| `--allowedTools 'Bash(X *)'`；`X a && other` | 擋 | **執行** |
| `--disallowedTools 'Bash(touch *)'`；`X && touch pwn`、`X $(touch pwn)` | 擋 | **執行** |
| 沒有規則；`ls`、`cat f.txt`、`grep`、`git status`、`date` 等讀檔命令 | 執行 | 擋 |

官方文件寫 deny 擋不住 `/usr/bin/curl`，2.1.357 實測擋得住，以實測為準。

# 開放問題（不自行裁決）
- OQ-1：BypassPermissions 下 deny 是否生效（FR-153-05）與 DontAsk 改 CC 語意（FR-153-05/21）— **本 REQ 提案改為 CC 語意，須 PM 明確核准**；若 PM 否決，則矩陣以現況固化並在文件揭露差異。
- OQ-2：settings 解析失敗的最終形態：僅 fail-closed（本 REQ 提案）還是 fail-fast 拒絕啟動？fail-fast 對 CI 友善但破壞現有「警告後繼續」行為；需 PM 裁決。
- OQ-3：CC 的 Manual（default）在唯讀工具（Read/Grep/Glob）免提示——ommd 是否比照？現況 ommd Manual 全部提示。比照可降低噪音但擴大免提示面；需 PM 裁決。
- OQ-4：Plan 模式下「寫入類呼叫」是拒絕還是提示？CC plan 為提示（可核准後執行）；ommd 現況為需核准。若維持需核准，與 AC 如何對應需定案。
- OQ-5（已關閉，2026-12-23）：複合命令拆分與前綴去除依 FR-153-27～32（D-219）。
- OQ-6：sandbox（FR-153-18/19）是否採納、依賴（bubblewrap/socat）是否可引入、預設開或關（CC 為 opt-in `sandbox.enabled`）——需 PM 裁決；未裁決前僅交付文件化警告。
- OQ-7（已關閉，2026-12-22）：ommd 是否永久無 classifier？否，`auto` 模式依 REQ-180 使用分類器，見 FR-153-09。
- OQ-8：settings 多層合併（user/project/local/CLI/managed）ommd 目前僅單一路徑？多層合併與 deny 跨層優先（FR-153-10）是否本階段實作，或列後續 REQ？
- OQ-9：`mcp__<server>__<tool>` 形式的 deny/ask 工具名是否支援；ommd MCP 支援度如何（見 REQ-005）。
- OQ-10：`permissions.denyInsteadOfPrompting`（REQ-128）與本 REQ 矩陣的交互：denyInsteadOfPrompting=true 時「提示」格全部退化為拒絕——是否直接併入矩陣或保持獨立設定？
- OQ-11（已裁決，PM 2026-12-24，D-220）：FR-153-37、38 比 CC 嚴格的範圍，採用。`x=X; $x f` 會擋而 `${x} f` 不擋，等於換個寫法就繞過。
- OQ-12（已裁決，PM 2026-12-24，D-220）：接受多擋的代價，例如 `x=echo; $x touch f`。列入 usage 與 changelog 的較嚴行為清單。
- OQ-13（已裁決，PM 2026-12-24，D-220）：值來自 `read`、`for`、`set --`、`${x:-touch}` 時不處理，列為已知限制。usage 說明 deny 不是安全邊界，須確實阻擋時使用沙箱。

# 相依
- REQ-002-permission-mode.md（mode 列舉，本 REQ 上位規格）
- REQ-043-permission-prompts.md（--permission-prompts 旗標本身；本 REQ 定義其語意與對應表）
- REQ-012-non-interactive.md（`--print`；BOOT-2 裁決之依據）
- REQ-128-deny-instead-of-prompting.md（相關設定，見 OQ-10）
- REQ-180-auto-mode-classifier-model.md（`auto` 模式的分類器，見 FR-153-09）
- REQ-298-file-path-permission-rules.md（`Read`、`Edit` 的路徑規則，見 FR-153-05）
- REQ-289-permission-mode-values.md（`auto` 模式的判定順序，見 FR-153-09；受保護路徑、關鍵路徑與符號連結，見 FR-153-26）
- BOOT-3（handoff/BOOT-3-swe-1063.md，含 2026-12-05 PM 追加）：deny 最小實作與 A7；本 REQ 不推翻其已裁決語意
- probe-3c27af4.md（新・安全 #1/#2、新・相容 #3、S1/S7）
- REQ-011-config-layers.md（settings 層級）、REQ-127-status-diagnostics.md（ignored permission settings 診斷，相鄰）
- backlog commit 3337714（SA-153 立案）

# 建議里程碑
M2 — 矩陣＋fail-closed＋prompts 文件化（FR-153-01～16、20～25）。FR-153-17/18（沙盒文件與軟邊界）M2 併交付；FR-153-19（OS 級 sandbox）M3 或不做，依 OQ-6 PM 裁決。實作前置：PM 核准 FR-153-02/05/07/09/15/24 的現況變更。實際排程由 PM 決定。

# 變更紀錄
- 2026-12-24：D-219（PR #727）合入後，FR-153-28、29 的 `[[ … ]]`、`[ … ]` 與 shell 解讀改為引用 REQ-320 FR-320-08、09（REQ-320 已採用的修改清單，規則沒有新增）。
- 2026-12-24：AC-153-19 的 5 ms 改為 release 量測並記錄，自動測試只用寬鬆上限（PM 要求）。只讓條文與 D-219 的現況一致，程式、測試與驗收結果不變。
- 2026-12-24：PM 採用 D-220 追加條文（5e19b8335），新增 OQ-11～13 並標為已裁決；AC-153-27 的判定時間改為 release 量測並記錄，自動測試改驗 32 種組合的上限。
- 2026-12-24：新增 FR-153-37（命令開頭的展開可能為空）、FR-153-38（同一命令內以固定文字指定的命令名稱）、AC-153-26、27 與實測表六列（D-220 追加，700faacf2）。CC 2.1.357 擋下 `x=env; $x touch f`，是因為把變數代換成值後比對。
- 2026-12-23：FR-153-29 補 bash 5.3 命令替換 `${ …; }`（funsub）與 `${| …; }`（valsub）的內層比對（必修，PM 本機 bash 5.3.9 實證三種位置都執行；eb17dcbac）。共用內層解析同步涵蓋 D-194、D-220、REQ-304、REQ-320 FR-320-09。
- 2026-12-23：FR-153-33 補 `source`／`.` 餵入 `<(…)`／`<<<`（間接執行、無法靜態檢視）與 `hash -p <路徑> <名>`（改名執行）的內層比對（D-220 追加，PM 採用，ee68dae49；D-225 swe bash 5.3.9 實測現行 deny 未比對）：allow 不放行、deny／ask 比對內層。新增 AC-153-25 與實測表一列。
- 2026-12-05：依 PM 重議裁決（handoff/SA-153-req153-revision-pm-ruling.md；依據 handoff/BOOT-PROBE-safety-pm-ruling.md＝D-006）：`--print` 預設由 auto-approve 改為 **deny**（CC dontAsk 語意），`--permission-prompts auto` 為明示 opt-in。修訂範圍：
  - FR-153-01 重寫（預設 deny；stderr note 文案以 D-006 實作為準：`ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)`；依據改為 BOOT-PROBE-safety-pm-ruling.md／D-006＋本裁決）；
  - AC-153-01 重寫（無 `--permission-prompts` → 需權限工具呼叫被拒；`--permission-prompts auto` 明示 opt-in 後工具實際執行；原 BOOT-2 錨點文字刪除）；
  - AC-153-11 改寫（`ommd --help` 之 `--print` 條目與 PERMISSIONS 段、README 權限章節明示 `--print` 預設 deny、`--permission-prompts auto` opt-in，且與實作一致；FR-153-21 對應表與 FR-153-11 正交性說明保留為條文一部分）；
  - FR-153-03／FR-153-12 用語改為「auto 模式（`--permission-prompts auto` 明示 opt-in）」，語意不變；
  - FR-153-21 對應表 `auto` 列加註明示 opt-in；
  - A 節標題、來源註記、repo 事實段落更新；「BOOT-2 PM 裁決：不變更」敘述改為本次重議裁決記錄。
  - 本裁決不及於 REQ-012（見 handoff/SA-165-ruling-ack-reply.md §REQ-012，另案處理）。FR-153-06、FR-153-19 等其餘 FR 不變更；M2 核准範圍不變。不刪除 git 歷史；正文以最新語意為準。
- 2026-12-20：檔首加註：值域／別名／`auto` 語意核對移至 REQ-289，FR-153-21 對照表由 REQ-043 取代（SA）。
- 2026-12-22：依 PM 裁決（92e2bfd6c，docs/acceptance/SA-153.md 檔尾）修訂：
  - AC-153-11 取消 README 權限章節，改以 `--help` 為準；FR-153-18(a) 同步刪除 README。
  - AC-153-06 的拒絕訊息改為 `denied automatically`（REQ-043 AC-043-02）。
  - `auto` 模式改為先經分類器（REQ-180）：FR-153-05 矩陣 Auto 列、FR-153-09、FR-153-24(3)、AC-153-03；FR-153-21 對照表與 NFR-153-01 配合釐清，OQ-7 關閉。
  - 來源段與較早的變更紀錄是歷史紀錄，保留原文。
- 2026-12-22：FR-153-09 的受保護路徑改為指向 REQ-289 FR-289-05（PM 裁決，backlog 5ff5790f7）。
- 2026-12-22：新增 FR-153-26、AC-153-12、AC-153-13：各模式寫入受保護路徑與刪除關鍵路徑的結果，供 D-135 使用（PM 裁決，backlog 3927cb713）。
- 2026-12-22：PM 採用 FR-153-26、AC-153-12、AC-153-13（041914119）；plan 與 bypassPermissions 由 D-136 實作。
- 2026-12-23：FR-153-05 的檔案路徑比對改依 REQ-298，NFR-153-01 配合放寬（SA，D-148；PM 2026-12-23 採用）。
- 2026-12-23：FR-153-26 的變數刪除目標改為指向 REQ-289 FR-289-05 f，AC-153-12 補對應的正反例，與 D-135 的 PM 補充一致（SA）。
- 2026-12-23：FR-153-26 註明 REQ-248 直接拒絕的刪除寫法為 moda 平台例外（PM 裁決）。
- 2026-12-23：FR-153-26 註明 PreToolUse hook 決策的位置（SA，D-196）。
- 2026-12-23：D-219 改寫 FR-153-06，新增 FR-153-27～32、AC-153-14～19 與實測表，OQ-5 關閉（第一階段）；新增 FR-153-33～36、AC-153-20～23（第二階段）（SA）。PM 採用第一階段並核准三項自訂（117264332）；依 PM 要求，10,000 字元上限只適用 allow，新增 AC-153-24。第二階段由 PM 採用（c37e873af），任務 D-220；讀檔命令免詢問改指 D-172。
