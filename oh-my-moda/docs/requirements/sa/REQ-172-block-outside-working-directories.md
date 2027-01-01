# 功能說明

Claude Code 自 v2.1.257（reads）起提供 `permissions.blockReadsOutsideWorkingDirectories`、自 v2.1.314（writes）起提供 `permissions.blockWritesOutsideWorkingDirectories` 兩個 settings 鍵：設為 `true` 時，檔案工具在**所有 permission mode（含 `bypassPermissions`）**下拒絕存取 working directories 之外的路徑。這是 permission mode 之上的硬性邊界（類似 deny 規則但方向相反：限定工具只能看到 working directories 內），且不可被 repo 層設定關閉。ommd 目前無任何 working-directory 路徑圍欄：Read／Write／Edit／Grep／Glob 對絕對路徑無任何限制，`path_within`（`crates/oh-my-moda-config/src/permission.rs`）僅用於 Bash 路徑引數分析（REQ-153 FR-153-05）與 deny 規則路徑比對，不構成對檔案工具的邊界。本 REQ 規格化這兩個鍵。

# Claude Code 行為（來源）

來源一（settings 參考，`permissions.blockWritesOutsideWorkingDirectories`），逐字原文：

> Make the `Write`, `Edit`, and `NotebookEdit` tools refuse paths outside your working directories in every permission mode, including `bypassPermissions`, apart from some of Claude Code's own files. The key doesn't limit shell commands, MCP tools, or the programs hooks run. To limit where shell commands write, turn on sandboxing. Requires Claude Code v2.1.314 or later.
>
> Scope: Any file. A `true` in any file the session loads applies, so a repository can turn the block on for itself but can't lift yours. In a cloud session, Claude Code might not apply the key, because the file tools run in a container that is itself the boundary.
>
> The key is a Boolean. `true`: turns the block on. `false`: the same as unset; the block still applies if another file sets `true`.
>
> Default: unset, so writes outside the working directories follow your permission mode. **The block is also on while Claude Code can't read the permissions object in your managed settings.**
>
> To test the block, ask Claude to use the Write tool to create a file outside your working directories, such as ~/block-test.txt if your home directory isn't one of them. Claude Code refuses the call, and the refusal says the setting blocks writes outside the working directories. To lift the block, remove the key from every settings file that sets it, then restart Claude Code.
>
> Some of Claude Code's own files stay writable, such as plan files, the scratchpad, a background session's tmp directory, and `.md` files in this project's auto memory.
>
> Along with your own files outside the working directories, the block refuses writes to:
> - Claude Code settings files. Claude Code refuses its own settings files in any case, including inside the working directories, because a settings file can lift the block.
> - A directory that only repository settings add (`additionalDirectories` listed only in `.claude/settings.json`, or in `.claude/settings.local.json` unless git reports that file as untracked).
> - A subagent's worktree (`isolation: worktree`) when its worktree sits outside the working directories.
> - Auto memory in a directory the repository chose (`autoMemoryDirectory` in repository settings).
>
> Settings files stay refused whatever you add. To let a write through in any of the other cases, add a working directory. `/add-dir` needs a directory that exists, so name the `.claude/worktrees` directory at the repository root for subagent worktrees.

【來源: https://code.claude.com/docs/en/settings（settings reference，2026-12-05 讀取）】

來源二（settings 參考，`permissions.blockReadsOutsideWorkingDirectories`），逐字原文：

> Make Claude's file tools refuse reads outside your working directories in every permission mode, including `bypassPermissions`. Claude Code denies `Read`, `Grep`, `Glob`, and `LSP` calls on those paths and tells Claude to ask you to add the directory with `/add-dir`. Files ommd itself needs stay readable, such as your skills, plugins, rules, agents, commands, and the `AGENTS.md` memory file under `~/.claude/`. Requires Claude Code v2.1.257 or later.
>
> Claude Code doesn't refuse shell commands the same way:
>
> A Bash command the shell parser can't trace, such as one that changes directory more than once or runs a subshell, prompts you even in auto mode and `bypassPermissions` mode. The prompt appears even when the command names no path outside the working directories. This prompt doesn't apply when the command runs in the sandbox and the sandbox enforces the block.
>
> Claude Code also writes `true` here when you choose to block such reads on auto mode's prompt before the first read outside the working directories.
>
> Scope: Any file. A `true` in any file applies, so a repository can turn the block on for itself but can't lift yours.
>
> Type: Boolean. `false`: the same as unset; the block still applies if another file sets `true`.
>
> Requires Claude Code v2.1.257 or later.

【來源: https://code.claude.com/docs/en/settings（settings reference，2026-12-05 讀取）】

來源三（settings 參考，sandbox 與 block 的互動），逐字原文：

> When sandboxing is on, the block also covers sandboxed commands. Claude Code denies them read access to your home directory and to the other roots that hold user files: `/Users`, `/home`, `/root`, `/Volumes`, `/mnt`, `/media`, `/run/media`, and `/srv`. It then re-opens the working directories, worktrees Claude Code creates in the session, the session temp directory, and the parts of `~/.claude` that commands need, such as skills and plugins. While the block is in force, `allowRead` and `allowWrite` entries from repository settings don't count.
>
> When the session's working directory is a linked git worktree, including one Claude Code entered mid-session, the repository's common `.git` directory stays readable and writable to sandboxed commands, so git keeps working there.
>
> In these cases the block doesn't reach sandboxed commands, while Claude's file tools keep enforcing it: filesystem isolation is off through `sandbox.filesystem.disabled`; `allowManagedReadPathsOnly` is set; the path of the directory you started Claude Code in contains a glob character such as `*`, `?`, or `[`.
>
> Under the block, Claude Code re-opens your global git configuration files to sandboxed commands so `git` keeps your identity and settings: `~/.gitconfig`, the `config`, `ignore`, and `attributes` files under …
>
> To let Claude reach one directory outside the project while blockReadsOutsideWorkingDirectories or blockWritesOutsideWorkingDirectories is `true`, add it as a working directory. Run `/add-dir <directory>` in the session, pass `--add-dir <directory>` when you start Claude Code, or list it under `additionalDirectories` in your user or managed settings. No allow rule lets Claude's file tools through either block.

【來源: https://code.claude.com/docs/en/settings（settings reference — sandbox 與 block 章節，2026-12-05 讀取）】

來源四（permissions 文件，working directories 定義），逐字原文：

> By default, Claude has access to files in the directory where you launched it. That directory is the session's primary working directory until you move the session with `/cd`. You can extend this access: **During startup**: `--add-dir <path>` CLI argument; **During session**: `/add-dir` command; **Persistent configuration**: add to `additionalDirectories` in settings files
>
> Files in additional directories follow the same permission rules as the original working directory: they become readable without prompts apart from the network path check, and file editing permissions follow the current permission mode.
>
> You can't add most network paths, such as the UNC share `\\server\share`, as working directories… On Windows, map the share to a drive letter instead and pass the drive with `--add-dir` at launch.
>
> If you use `claude --add-dir` or `/add-dir` in an interactive terminal session to add a folder your workspace trust doesn't cover, Claude Code asks you to trust it first. Requires Claude Code v2.1.326 or later.

【來源: https://code.claude.com/docs/en/permissions（2026-12-05 讀取）】

來源五（changelog 版本錨點）：

- `## 2.1.257` — "Added a one-time prompt in auto mode before the first file read outside the working directories, with the option to block such reads (`permissions.blockReadsOutsideWorkingDirectories`)"
- `## 2.1.314` — "Added `permissions.blockWritesOutsideWorkingDirectories`: Write, Edit and NotebookEdit refuse paths outside the working directories in every permission mode"

【來源: https://code.claude.com/docs/en/changelog（2026-12-05 讀取）】

補充脈絡（ommd 現況，2026-12-05 讀取）：
- ommd 無任何 working-directory 圍欄：`crates/oh-my-moda-agent/src/tool/{read,write,edit,glob,grep,memory}.rs` 對路徑參數直接操作，無 canonicalize／cwd 前綴檢查。
- ommd 有 `path_within`（`crates/oh-my-moda-config/src/permission.rs:146`，lexical normalize + 元件邊界），但僅用於 Bash 引數分析與 deny 路徑規則，且**不處理 symlink**。
- ommd settings 層：`$OMD_SETTINGS_FILE` → `./ommd.json` → `./.claude/settings.json` → `./ommd.yaml|yml` → `./.claude/settings.yaml|yml` → `~/.claude/settings.json`；managed：`$OMD_MANAGED_SETTINGS_FILE`，否則 `/etc/oh-my-moda/managed-settings.json`（存在時）。
- ommd 尚無 `--add-dir`（REQ-015 未實作）、無 `/add-dir`、無 `additionalDirectories` 設定鍵；working directories 現況僅 primary cwd。
- ommd 無 NotebookEdit、LSP、EnterWorktree/ExitWorktree 工具；subagent worktree 隔離未實作。
- managed settings 由 `permission_rules.rs`／`settings.rs` 讀取（`ManagedSettings`），解析失敗會產生 warning；不存在「permissions 物件不可讀即全域封鎖」的邏輯。
- auto mode 尚不存在於 ommd（REQ-153 階段僅 permission modes 基礎），CC 的「auto mode 首次讀取外部路徑時的一次性提示」無對應物。

來源六（permissions 文件「Symlinks」與 CC 2.1.356 實測，2026-12-23）。實測方法：隔離 HOME、本機 stub 指定工具呼叫、假金鑰、`bypassPermissions`；`link`→外部目錄、`dang.txt`→尚不存在的外部檔、`l1`↔`l2` 互指。

| 操作 | 開啟 block | 未開啟 block（對照） |
|---|---|---|
| Read `link/g.txt` | 拒絕：`… resolves through a symlink to <實際路徑>, which is outside …`，含鍵名 | 讀到內容 |
| Read `dang.txt`（懸空） | 拒絕，訊息列出連結指向的外部路徑，含鍵名 | 檔案不存在 |
| Read `l1`（迴圈） | 拒絕：`Where … leads on disk could not be determined …`，含鍵名 | 拒絕：無法判斷實際位置 |
| Glob `*`，`path`=`link` | 拒絕，含鍵名 | 列出 `link/g.txt` |
| Glob `link/*` | `No files found` | `No files found` |
| Glob `**/*` | 只列內部一般檔案，不列任何連結 | 同左 |
| Glob 絕對路徑 `<外部>/*` | 拒絕，含鍵名 | 列出外部檔案 |
| Grep，`path`=`link` | 拒絕，含鍵名 | 找到內容 |
| Grep，`path`=工作目錄 | 不進入 `link`，也不搜尋指向外部的檔案連結 | 同左 |
| Write `dang.txt` | 拒絕，含鍵名，外部檔未建立 | 拒絕：目標本身是符號連結，要求改寫實際路徑 |
| Write `link/n.txt` | 拒絕，含鍵名，外部檔未建立 | 外部檔被建立 |
| 兩鍵只寫在 `.claude/settings.local.json` | 外部 Read、Write 都拒絕 | — |
| 拒絕後以 `--resume` 繼續 | 送出的歷史中，該筆 tool_result 仍為 `is_error: true`，訊息不變 | — |

- 文件：「When Claude Code can't determine where a path leads on disk, for example because symlinks on it form a loop, the Read, Edit, and Write tools refuse the operation.」【來源: https://code.claude.com/docs/en/permissions（2026-12-23 讀取）】
- `fs` 工具已移除（D-182，PR #690，a3c578ff8）。本 REQ 不規範 `fs`；原 FR-172-21、AC-172-16 與 `fs` 子句已刪除（2026-12-26，PM 裁決）。移除屬安全修正，恢復 `fs` 會重開 D-182 問題。

# 使用者故事

作為在不可信 repo 中執行 ommd 的使用者（例如 `--dangerously-skip-permissions` 或放行模式），我希望在任何 permission mode 下，檔案工具都無法讀寫 working directories 之外的路徑——即使我誤按了放行、auto mode 自動放行、或我被 repo 內的 settings 欺騙——以免敏感檔案（`~/.ssh`、`~/.aws`、其他專案）被模型讀取或 `~/.bashrc` 之類被寫入。且我希望 repo 可以自行加開此封鎖（fail-safe 方向），但無法關閉我已開啟的封鎖。

# 功能需求 (FR)

- FR-172-01：settings 新增兩個 Boolean 鍵 `permissions.blockReadsOutsideWorkingDirectories` 與 `permissions.blockWritesOutsideWorkingDirectories`，於任一 ommd settings 層（user／project／repo／local／managed）均可設定。`false` 與未設等價；`true` 生效。鍵型別錯誤（非布林）→ 該檔該鍵忽略並依既有 settings 診斷規則警告，**不得** fail-open 放行。
- FR-172-02（any-true-wins）：任一已載入 settings 檔設 `true`，該 block 即生效；任何檔案設 `false` 不得解除任何其他檔案設下的 `true`。即封鎖的啟用是單調的（越多 true 越安全），repo 可單方面開啟、任何人無法單方面關閉。
- FR-172-03（blockReads）：`blockReadsOutsideWorkingDirectories=true` 時，Read／Grep／Glob（ommd 現有檔案讀取工具集，**含 `memory.rs` 對外部路徑的讀取**；PM 2026-12-05 OQ-8 裁決）對位於 working directories 之外的路徑一律拒絕，**無視 permission mode**（manual／acceptEdits／auto／dontAsk／bypassPermissions 皆然）。拒絕須發生於 permission mode 自動放行判定之前（與 deny 同層、先於 allow）。拒絕訊息須指明是 `permissions.blockReadsOutsideWorkingDirectories` 造成，並告知可將該目錄加入 working directories 以放行。
- FR-172-04（blockWrites）：`blockWritesOutsideWorkingDirectories=true` 時，Write／Edit 對 working directories 之外的路徑一律拒絕，語意與 FR-172-03 完全對稱（涵蓋 bypassPermissions；先於 mode 放行）。ommd 無 NotebookEdit 工具，本條適用 Write／Edit；若未來加入 NotebookEdit 類工具，自動納入本條。
- FR-172-05（working directories 定義）：本 REQ 的 working directories ＝ 啟動 cwd（primary）∪ settings `additionalDirectories`（user／managed 層）∪ 啟動參數 `--add-dir`（REQ-015，落地後）∪ session 內 `/add-dir`（若實作）。repository 層（`.claude/settings.json`，及 git 未回報為 untracked 的 `.claude/settings.local.json`）的 `additionalDirectories` **不得**匯入 working directories——僅 repo 指名的目錄不得藉此打開 block。user／managed 層的 `additionalDirectories` 正常匯入。（ommd 現況尚無 `additionalDirectories` 與 `--add-dir`；本條為規格定義，REQ-015 落地時自動生效。PM 2026-12-05 OQ-2 裁決：不照抄 CC 的 git-untracked `.claude/settings.local.json` 例外——repo 層一律不開放（fail-closed）；判定路徑不得每次呼叫 git。）
- FR-172-06（settings 檔永久拒絕寫入）：blockWrites 生效時，Write／Edit 對 ommd／claude 的 settings 檔一律拒絕，**即使該檔位於 working directories 之內**：`.claude/settings.json`、`.claude/settings.local.json`、`~/.claude/settings.json`、`$OMD_SETTINGS_FILE`、`./ommd.json`、`./ommd.yaml|yml`、`./.claude/settings.yaml|yml`、managed settings 檔（`$OMD_MANAGED_SETTINGS_FILE` 或 `/etc/oh-my-moda/managed-settings.json`）。理由：settings 檔可改寫 block 本身，必須自我保護。此拒絕不受任何 settings 值（含 user／managed 層的 allow 規則）解除。
- FR-172-07（拒絕訊息）：訊息須為單行可讀文字，至少含：(a) 設定鍵名（`blockReadsOutsideWorkingDirectories` 或 `blockWritesOutsideWorkingDirectories`）；(b) 被拒路徑；(c) 解除方式（將該目錄加入 working directories；settings 檔則不可解除）。訊息以 `is_error` tool_result 形式回給模型（對齊 REQ-171 事件語彙），不得 panic、不得中斷回合、不得改變退出碼。
- FR-172-08（allow 不得穿透）：permissions allow 規則（含 `Read(//abs/path/**)` 類規則）不得放行被 block 拒絕的路徑；block 只由「把該目錄加入 working directories」解除。deny 規則與 block 同時命中時，兩者皆拒絕，訊息可任擇其一但須含鍵名（FR-172-07）。
- FR-172-09（ommd 自用檔案的讀取例外）：blockReads 生效時，ommd 自身運作必要的檔案維持可讀：`~/.claude/` 下 skills／plugins／rules／agents／commands／`CLAUDE.md`，以及 ommd 對應的使用者層自用目錄（`~/.oh-my-moda`（或 ommd 實際使用之等效路徑；**確切路徑由 Lead 派工時以實作盤點定稿**，PM 2026-12-05 OQ-4 裁決）下 skills／plugins／rules／agents／commands／CLAUDE.md 對應物，若存在）。這是讀取例外；**寫入無此例外**（FR-172-06 已涵蓋 settings；ommd 自用檔案的寫入例外 PM 2026-12-05 OQ-7 裁決：**初版不開放**，fail-closed，待實作盤點後另案評估）。**唯一例外是本會話的 scratchpad（PM 2026-12-23 OQ-9 裁決）**：兩個 block 鍵生效時，REQ-197 的 `<root>/ommd-<uid>/<slug>/<session-id>/scratchpad/` 及其子目錄仍可讀寫。條件：(a) 依 FR-172-14 解析後的實際路徑在該目錄內才豁免，含 `..`、經符號連結離開或無法解析時不豁免；(b) deny 規則仍優先；(c) 只限本會話，其他會話的 scratchpad 不豁免；(d) scratchpad 已停用（FR-197-08）時沒有豁免。
- FR-172-10（受控拒絕清單）：blockWrites 生效時，除 FR-172-06 外，下列路徑即使位於 working directories 之外也一律拒絕（與 CC 對齊）：(a) 僅由 repository settings 指名的 additionalDirectories 目錄（見 FR-172-05）；(b) subagent worktree（isolation=worktree，若 ommd 未來支援）位於 working directories 外；(c) repository 經 `autoMemoryDirectory`（若 ommd 未來支援）指定的 auto memory 目錄。FR-172-05/06 已涵蓋 (a) 與 settings 檔；(b)(c) 為未來相容條款，ommd 目前無此二功能，實作者於功能落地時啟用本條。
- FR-172-11（managed 層 fail-closed）：若 managed settings 存在但其 permissions 物件無法解析，blockReads／blockWrites 視為開啟（fail-closed）。ommd 現況：managed settings 解析失敗僅產生警告且不阻斷啟動（`permission_rules.rs` 註記）；本條要求將「managed 檔存在但 permissions 解析失敗」同時觸發兩個 block。managed 檔不存在（常態）不觸發本條。（PM 2026-12-05 OQ-1 裁決：FR-172-11 接受；此變更併入 REQ-011 既有變更流程，不另立變更單。）
- FR-172-12（EnterWorktree/ExitWorktree）：ommd 無此二工具；本條為保留條款——若未來加入，blockWrites 生效時須移除或拒絕呼叫，對齊 CC v2.1.314+ 行為。不構成本 REQ 的驗收項目。
- FR-172-13（sandbox 互動，文件性）：若 ommd 未來啟用 OS 層 sandbox（REQ-073），block 生效時 sandbox 內命令對 `/Users`、`/home`、`/root`、`/Volumes`、`/mnt`、`/media`、`/run/media`、`/srv` 拒絕讀取，並重新開放：working directories、session 建立的 worktree、session 暫存目錄、`~/.claude` 中命令需要的部分（skills／plugins）、以及 `~/.gitconfig` 與 `.gitconfig` 的 `config`／`ignore`／`attributes`（linked worktree 情境下 common `.git` 目錄可讀寫）。此時 repo settings 的 `allowRead`／`allowWrite` 不計入。`sandbox.filesystem.disabled`、`allowManagedReadPathsOnly`、或啟動 cwd 含 glob 字元（`*`、`?`、`[`）時，block 不涵蓋 sandbox 內命令。sandbox 實作屬 REQ-073 範圍，本條僅鎖定 block 與 sandbox 的互動契約；ommd 目前無 sandbox，FR-172-13 不構成本 REQ 驗收項目。
- FR-172-14（symlink 與正規化 fail-closed）：路徑判斷必須先 canonicalize（解析 `..`、`.`、symlink）再與 working directories 比對。canonicalize 失敗（例如目標不存在之 Write 目標的父鏈含無法解析元件、權限拒絕）時，fail-closed：拒絕並回報原因，不得改以 lexical 比對放行。symlink 指向 working directories 外 ⇒ 視為外部（拒絕）；反之亦然。補充（2026-12-23）：
  - (a) **懸空連結**以連結指向的實際位置判斷，不得因目標不存在而當成一般新檔。多層連結逐層解析到底；途中任何一層目錄是連結時也一樣。
  - (b) 目標確實不存在且不是連結時，解析最深的既存上層目錄，再接回其餘路徑元件。
  - (c) 連結形成迴圈，或查詢路徑時發生「不存在」以外的錯誤（例如上層目錄權限為 000）→ 一律 fail-closed 拒絕，訊息依 FR-172-07 含鍵名。
  - (d) 本條適用所有受限工具，解析規則與 D-134 共用同一個函式。
- FR-172-15（路徑正規化一致性）：working directories 本身亦須 canonicalize 後比對（對 root、`//`、尾斜線、`..` 元件穩健）。比對以路徑元件為界（`/work/proj2` 不屬於 `/work/proj`），沿用 `path_within` 的元件邊界語意。
- FR-172-16（零副作用）：block 判定為純路徑比對——零模型請求、零網路 I/O、零額外檔案寫入、零遙測；判定成本 O(路徑元件數)。
- FR-172-17（不洩漏）：拒絕訊息僅含設定鍵名、被拒路徑與解除方式；不得含憑證、環境變數值、settings 檔內容或其他檔案內容。
- FR-172-18（向後相容紅線）：未設任一 block 鍵時，ommd 行為與現行完全一致（default 路徑零差異）；`true` 的生效不改變 permission 決策管線中 deny／ask／allow 的既有相對順序，僅在「路徑位於 working directories 外」這一新條件上增加拒絕。
- FR-172-19（LSP／NotebookEdit）：ommd 無 LSP、NotebookEdit 工具，此二工具在 block 下的拒絕行為不構成本 REQ 驗收項目；若未來加入，自動納入 FR-172-03／FR-172-04 語意。
- FR-172-20（拒絕可見性）：block 拒絕須可在 session transcript 中辨識（tool_result is_error + 鍵名），以對齊 REQ-171 的結構化 denial 暴露（REQ-171 落地後，block 拒絕計入 `permission_denials`，`decision_reason` 引用 FR-172-07 訊息；decision_reason_type 屬 REQ-171 裁決範圍，本 REQ 不重複定義）。

- FR-172-22（glob 與 grep 不洩漏外部檔名）：blockReads 生效時：
  - (a) glob 樣式中第一個萬用字元之前的目錄，解析後在 working directories 外 → 拒絕，訊息含鍵名（`link/*`、`<外部>/*` 都適用）。`link/*` 在 CC 是回傳空結果；回報拒絕為 **ommd 自訂**，讓模型知道原因，外部檔名同樣不外洩。
  - (b) 其餘樣式不進入指向外部的目錄連結；每筆結果解析後在外部者略去，不得在結果或訊息中列出外部檔名。
  - (c) grep 的 `path` 解析後在外部 → 拒絕；搜尋內部目錄時，不進入也不搜尋指向外部的連結。
- FR-172-23（恢復後保留錯誤標記）：tool_result 的錯誤標記必須隨會話紀錄保存；`--resume`、`--continue` 後送給模型的歷史，該筆仍為 `is_error: true`，訊息不變，畫面仍顯示為錯誤。適用所有工具錯誤，不限 block 拒絕。舊紀錄沒有此標記時照常載入，視為未標記，不得猜測。「畫面仍顯示為錯誤」在 SA-335（恢復時重播歷史，REQ-010）完成前，只適用 `/context all`。

# 非功能需求
- NFR-172-01：零新增模型請求、零網路 I/O、零檔案寫入（FR-172-16）；可由 mock transport 請求計數驗證。
- NFR-172-02：預設零變更——未設任一鍵時，現有測試套件（`cargo test --workspace`）全數通過且行為無差異（FR-172-18）。
- NFR-172-03：拒絕為決定性（相同輸入必同結果）；不依賴 prompt 狀態、時間或隨機性。
- NFR-172-04：fail-closed：canonicalize 失敗、managed permissions 不可讀（FR-172-11）、settings 鍵型別錯誤（FR-172-01）皆走拒絕或忽略該鍵，絕不走放行。
- NFR-172-05：判定不得引入 TOCTOU 窗口內的放行：canonicalize 與工具實際開檔之間若路徑被替換，工具層仍須以既有檔案工具的實際 fd／路徑為準拒絕（實作者可選擇以 openat2 RESOLVE_NO_SYMLINKS 或等效手段；不強制特定系統呼叫）。

# 驗收條件（可測試）
- AC-172-01（reads 基本）：user settings 設 `permissions.blockReadsOutsideWorkingDirectories=true`；cwd=tmpA；對 tmpA 外檔案（如系統暫存他處檔案）呼叫 Read／Grep／Glob → 全部 `is_error`，訊息含 `blockReadsOutsideWorkingDirectories`；回合繼續、退出碼不變。
- AC-172-02（writes 基本 + bypass）：repo settings 設 `permissions.blockWritesOutsideWorkingDirectories=true`；以 `--permission-mode bypassPermissions` 啟動（與 bypassPermissions 等義）；對 cwd 外路徑呼叫 Write／Edit → 全部拒絕；訊息含 `blockWritesOutsideWorkingDirectories`；bypass 不生效。對 cwd 內路徑 Write → 正常。
- AC-172-03（any-true-wins）：user 設 `true`、project 設 `false` → block 仍生效；user 設 `false`、project 設 `true` → block 仍生效；兩層皆 `false` 或皆未設 → 行為與現行一致（無 block）。
- AC-172-04（allow 不穿透）：blockReads=true 且 permissions.allow 含 `Read(//tmp/**)` 或等價規則 → 對 `/tmp/x` 的 Read 仍被拒絕。
- AC-172-05（settings 檔寫保護）：blockWrites=true；Write 至（i）cwd 內 `.claude/settings.json`、（ii）`~/.claude/settings.json`、（iii）`$OMD_SETTINGS_FILE` 指向之檔案 → 三案皆拒絕，即使路徑在 working directories 內、即使 allow 規則放行。
- AC-172-06（repo 指名目錄不放行）：repo `.claude/settings.json` 設 `additionalDirectories: ["/opt/shared"]`、blockReads=true、cwd 不含 /opt/shared → Read `/opt/shared/f` 被拒絕；改由 user 層 `additionalDirectories` 指名（或 `--add-dir`，REQ-015 落地後）→ Read `/opt/shared/f` 放行。
- AC-172-07（symlink，既存目標）：cwd 內建立 symlink `link -> /outside/dir`，blockReads=true → Read `link/file` 拒絕；反向（working directory 外路徑以 `..` 指回內部）→ 正規化後判定正確。
- AC-172-08（canonicalize 失敗 fail-closed）：Write 至含無法解析元件的路徑（如權限 000 之目錄下）→ 拒絕而非放行；訊息指明 fail-closed 且含鍵名。目標直接位於權限 000 的目錄下（`np/x.txt`）與更深一層（`np/sub/x.txt`）結果相同；互指的連結（`l1`↔`l2`）也拒絕。
- AC-172-09（零請求）：mock transport 計數：block 生效前後，同一任務的 API 請求數一致（無新增請求）。
- AC-172-10（向後相容）：未設任一鍵時，`cargo test --workspace` 全數通過；對 cwd 外路徑的 Read／Write 行為與現行版本一致（依既有 permission 決策）。
- AC-172-11（拒絕訊息）：訊息單行、含設定鍵名與被拒路徑、不含任何憑證或 settings 檔內容（`rg -e 'sk-|api[_-]?key'` 於輸出無匹配）。
- AC-172-12（managed fail-closed）：建立非法 managed settings 檔（`$OMD_MANAGED_SETTINGS_FILE` 指向無法解析的 JSON，其中 permissions 存在但語法錯誤）→ blockReads／blockWrites 視為開啟；cwd 外 Read／Write 被拒絕。（若實作落地時 managed 層被判定 N/A，此條改為測試報告記錄 N/A 與理由，不得靜默跳過。）
- AC-172-13（transcript 可見性）：互動 session 中觸發一次 block 拒絕，`--resume` 後 transcript 中可見該 tool_result is_error 與鍵名；再送一則訊息，stub 收到的歷史中該筆為 `is_error: true`。一般工具錯誤（讀取不存在的檔案）結果相同。SA-335 完成前，「transcript 中可見」以 `/context all` 判定。
- AC-172-14（元件邊界）：cwd=`/work/proj`；`/work/proj2/secret.txt` 不得被視為 working directory 內（拒絕）。
- AC-172-15（懸空連結）：cwd 內 `dang.txt` → 尚不存在的外部檔，blockWrites=true：write、edit 都拒絕且含鍵名，外部檔未建立；兩層連結（`a`→`b`→外部）與「目錄連結＋新檔名」（`link/n.txt`）結果相同。對照：指向 cwd 內尚不存在的檔案時，不因 block 被拒。
- AC-172-17（glob、grep）：blockReads=true，`link` → 含 `g.txt` 的外部目錄：glob `link/*`、`<外部>/*`，grep `path`=`link` 都拒絕且含鍵名；glob `**/*`、`*/*` 與 grep `path`=cwd 的結果只有內部檔案。所有回傳文字都不含 `g.txt`。
- AC-172-18（local 層）：兩鍵只寫在 `.claude/settings.local.json` → 外部 read、write 都拒絕（FR-172-01 已列此層）。
- AC-172-19（scratchpad 豁免）：兩鍵皆開，manual 與 bypassPermissions 各測一次：本會話 scratchpad 內的 write、read、edit、glob、grep 都成功。以下都拒絕且含鍵名，外部檔案不變：`<scratchpad>/../../x`；scratchpad 內指向外部的連結與懸空連結；另一個會話的 scratchpad。設 deny `Write` 時，寫 scratchpad 被拒絕。

# 開放問題（2026-12-05 PM 裁決，見 handoff/SA-172-175-pm-ruling.md）
- OQ-1【已裁決】：managed permissions 解析失敗升級為 block（FR-172-11）之變更控制，**併入 REQ-011 既有變更流程**，不另立變更單。FR-172-11 接受（managed 存在但無法解析 → 兩 block 視為開啟）。
- OQ-2【已裁決】：**不照抄** CC 的 git-untracked `.claude/settings.local.json` 例外；repo 層一律不開放（fail-closed）。判定路徑不得每次呼叫 git。（FR-172-05 已落地）
- OQ-3【已裁決】：不提升 REQ-015 優先序；REQ-172 先落地（初版 working directories＝cwd＋user／managed `additionalDirectories`）；REQ-015 依原排程。
- OQ-4【已裁決】：讀取例外清單**納入 ommd 對應之使用者層自用目錄**（`~/.oh-my-moda` 或 ommd 實際使用之等效路徑，確切路徑由 Lead 於派工時以實作盤點定稿）；僅限 skills／plugins／rules／agents／commands／CLAUDE.md 對應物。（FR-172-09 已落地）
- OQ-5【已裁決】：同意——未來 EnterWorktree／subagent worktree／autoMemoryDirectory 落地時，回頭綁定 FR-172-10 驗收。
- OQ-6【已裁決】：**不**逐字對齊 CC；維持 FR-172-07（訊息含鍵名＋被拒路徑＋解除方式即可）。
- OQ-7【已裁決】：ommd 自用檔案寫入例外**初版不開放**（fail-closed）；實作盤點後另案評估。**2026-12-23 由 OQ-9 開放一項例外：本會話的 scratchpad。**（FR-172-09 已落地）
- OQ-8【已裁決】：`memory.rs` 讀取**納入** blockReads（屬檔案讀取，FR-172-03 語意涵蓋）。（FR-172-03 已落地）
- OQ-9【已裁決，PM 2026-12-23】：兩個 block 鍵都豁免**本會話** scratchpad 的讀寫，以解析後的實際路徑判斷，deny 規則優先；其他自用檔案維持 OQ-7。寫入豁免的依據是 CC 文件（scratchpad 在封鎖下仍可寫）；讀取豁免在 CC 文件沒有明寫，未證實，屬 ommd 裁決。（FR-172-09 已落地）

# 相依
- REQ-011-config-layers.md（settings 層與 managed 層；FR-172-01／FR-172-11 的載體；OQ-1 變更控制）
- REQ-153-permission-model.md（permission 決策管線；block 插入點：deny 同層、先於 allow／mode 放行）
- REQ-128-denyInsteadOfPrompting.md（deny 語意參照；block 為獨立拒絕源，不與 deny 規則互相覆蓋）
- REQ-015-add-dir.md（working directories 擴充來源；OQ-3）
- REQ-073-sandbox.md（FR-172-13 互動契約；非本 REQ 實作範圍）
- REQ-002-permission-mode.md（mode 全集合：manual／acceptEdits／auto／dontAsk／bypassPermissions）
- REQ-171-denial-surfacing.md（OQ：REQ-171 落地後 block 拒絕納入 `permission_denials`）

# 相關但不在本 REQ 範圍
- Sandbox 本身（REQ-073）：block 不限制 shell 命令、MCP 工具、hook 程式（與 CC 一致："The key doesn't limit shell commands, MCP tools, or the programs hooks run. To limit where shell commands write, turn on sandboxing."）。
- NotebookEdit／LSP 工具（ommd 無；FR-172-04／FR-172-19 僅保留條款）。
- auto mode 首次外部讀取的一次性提示（CC v2.1.257 的 auto mode prompt；ommd 無 auto mode，prompt UX 屬 REQ-153/auto mode 範疇）。
- `.claude/settings.local.json` 的 git-untracked 例外細節（OQ-2）。
- EnterWorktree／ExitWorktree 移除行為（ommd 無此工具，FR-172-12 保留條款）。
- network paths（UNC 等）作為 working directory（CC 明文不允許；ommd 亦不允許；無 REQ 需求）。
- Windows 專用行為（磁碟機代號、`/Volumes` 等）：ommd 主要平台為 Linux；沿用 CC 語意，不另立 AC。
- managed settings 層的全面 fail-closed 化（OQ-1 牽涉 REQ-011 變更控制，另案）。
- REQ-171（denial surfacing）之 `decision_reason_type` 取值：block 拒絕是否計為 `default_deny` 或新增 `working_dir_block`——屬 REQ-171 裁決範圍，不在本 REQ 重複定義。

# 建議里程碑
**M3（PM 裁決 2026-12-05）**。理由：安全硬化批次，與 REQ-128／REQ-153 同主題；依賴 REQ-011（已交付）與 REQ-015（未實作，不阻塞本 REQ 主體——working directories 初版僅 cwd + user/managed `additionalDirectories`）。不插 M2 佇列；排程時點由 Lead 決定。**裁決僅定里程碑與 OQ，不構成實作授權**；未經 Lead 排程不得派工。

# 變更紀錄
- 2026-12-05：初版（SA 巡檢新增；來源：CC settings reference（blockWrites 自 v2.1.314、blockReads 自 v2.1.257）、permissions 文件、changelog，2026-12-05 讀取；ommd 現況：無 working-directory 圍欄、無 additionalDirectories／`--add-dir`／NotebookEdit／LSP／EnterWorktree；managed settings 解析失敗僅 warning）。
- 2026-12-05：落地 PM 裁決（handoff/SA-172-175-pm-ruling.md）：OQ-1～OQ-8 全數裁決；FR-172-03（memory.rs 納入 blockReads）、FR-172-05（不仿 git-untracked 例外）、FR-172-09（~/.oh-my-moda 等效目錄納入讀取例外；寫入例外初版不開放）、FR-172-11（併入 REQ-011 變更流程）；里程碑 M3（PM 裁決，不插 M2）。
- 2026-12-23：依 PM 派工（/home/ubuntu/Workspace/oh-my-moda/handoff/V080-spec-clarify-sa.md 第 1 項）與 docs/acceptance/SA-172.md 實測補條文：新增 FR-172-21（`fs`）、FR-172-22（glob、grep）、FR-172-23（恢復後保留錯誤標記）、AC-172-15～18；FR-172-14 補懸空連結、迴圈與查詢失敗；AC-172-07、08、13 補充；新增來源六（CC 2.1.356 實測）與 OQ-9。
- 2026-12-23：PM 採用（dfb400f51），OQ-9 裁決為豁免本會話 scratchpad 的讀寫；同步 FR-172-09、OQ-7，新增 AC-172-19。
- 2026-12-23：依 PM 派工，FR-172-23、AC-172-13 註明畫面部分在 SA-335 完成前只適用 `/context all`。
- 2026-12-26：依 PM 裁決（D-182，PR #690，a3c578ff8）移除 `fs` 工具條文：刪除 FR-172-21、AC-172-16，FR-172-03／04 與 AC-172-15／19 的 fs 子句，背景段改為已移除；AC-172-02 啟動旗標改為 `--permission-mode bypassPermissions`（等義；`--dangerously-skip-permissions` 屬 SA-019）。

## `bypassPermissions` 下的讀檔命令（sa 2027-01-01，CC 2.1.358 實測；SA-019 design.md G7）

**PM 裁決（2027-01-01）：照 CC，採下列「建議」為規格（SA-437）。** `deny` 仍優先。AC-437-01：bypass＋`blockReads`，`cat <外部檔>`（含 allow `Bash(cat:*)`）→ 互動詢問、`-p` 拒絕且內容不出現在請求；`(cat in.txt)` 同樣處理。對照：只關 `blockReads` → 執行不詢問；`cat <工作目錄內檔>` → 執行。**PM 2027-01-01 重裁（依 12d0aa19d 實測，取代「直譯器一律不分析放行」）：** 照 CC，以下節「其他命令與寫法」表為規格：只有腳本檔內容不分析（使用說明寫明此限制）；行內程式（`-c`）、命令列上寫出的外部路徑、無法檢查的寫法（群組、引號內命令替換、變數、`source`）一律詢問，`-p` 拒絕。不認得的程式本身照常放行，但命令列上寫出外部路徑仍詢問（後半句依表推定，未逐一實測）。另`PermissionRequest` hook 與 `--permission-prompt-tool` 可以核准。

`--permission-mode bypassPermissions`，只差表中一個條件。腳本與輸出在 repo `docs/architecture/SA-437/`（`probe*.py`、`out/`）；本表輸出 `out/cc-2.1.358.txt`。

| `Bash` 命令 | `blockReads` | `-p` | 互動 |
|---|---|---|---|
| `cat <外部檔>` | 開 | 拒絕：`Reads outside the working directories are blocked (permissions.blockReadsOutsideWorkingDirectories). Add the directory with /add-dir, …` | **詢問**（`Do you want to proceed?`，框內同一段文字） |
| `cat <外部檔>` | 關 | 執行 | 執行，不詢問 |
| `cat <工作目錄內檔>` | 開 | 執行 | 執行，不詢問 |
| `cat <外部檔>`＋allow `Bash(cat:*)` | 開 | 拒絕 | 詢問 |
| `(cat in.txt)`（子 shell，檔在工作目錄內） | 開 | 拒絕：`A subshell cannot be checked against the read block; …` | 詢問 |

- 文件（permission-modes「Actions no mode auto-approves」、settings-reference）：認得的讀檔命令在 `bypassPermissions` 也詢問；shell 解析器追不到的命令（子 shell、多次 `cd`）即使只用內部路徑也詢問。
- ommd 現況：`blockReads` 只限檔案工具，bypass 的 `cat <外部檔>` 讀得到（SA-019 design.md G7）。本檔「不在本 REQ 範圍」的「block 不限制 shell」只對「檔案工具式的直接拒絕」成立，對詢問不成立。
- 建議（預設，另立任務）：`blockReads` 開啟時，認得的讀檔命令讀工作目錄外，或命令無法解析 → 任何模式（含 bypass、有 allow 規則）都詢問，`-p` 拒絕。

### 其他命令與寫法（sa 2027-01-01，CC 2.1.358；bypass＋`blockReads` 開，只差內部／外部路徑，或只差 `blockReads` 開關）

「問／拒」= 互動詢問、`-p` 拒絕；「執行」= 兩者都直接執行。輸出：`out/cmds-{p,i}.txt`、`out/compound-{p,i}.txt`、`out/hidden-{p,i}.txt`。

| 命令形式 | 讀外部檔 | 讀工作目錄內檔 |
|---|---|---|
| `head`、`tail`、`grep`、`sed -n`、`awk`、`cp`、`wc`、`diff`、`cat <`、`wc -c <` | 問／拒 | 執行 |
| `if …; then cat f; fi`、`for i in 1; do cat f; done`、`true && cat f`、`cat f \| head`、`echo a; cat f`、`x=$(cat f); echo ok` | 問／拒 | 執行 |
| `{ cat f; }` | 問／拒 | **問／拒**（`A group in braces or double parentheses … can't be checked`） |
| `echo $(cat f)` | 問／拒 | **問／拒**（`A nested command …`） |
| `echo "$(cat f)"` | 問／拒 | **問／拒**（`Quoted text …`） |
| `for f in f; do cat "$f"; done`、`read x < f; echo $x` | 問／拒 | **問／拒**（`A variable …`） |
| `source ./x.sh f` | 問／拒 | **問／拒**（`'source' can run other commands …`） |
| `bash -c "cat f"`、`python3 -c "open(f)"` | 問／拒 | **問／拒**（`bash`／`python3 runs inline code, which cannot be checked`） |
| `bash x.sh f`、`./x.sh f`、`python3 r.py f`（路徑寫在命令列） | 問／拒（`… names '<路徑>', outside the working directories`） | 執行 |
| `bash /外部/x.sh`（腳本本身在外部） | 問／拒 | — |
| `python3 ro.py`、`bash ro.sh`（路徑只寫在腳本內容裡） | **執行，讀得到外部內容** | 執行 |

- 上表加粗的工作目錄內案例，關掉 `blockReads` 後都直接執行（`for`／`brace`／`subst`／`bashc`／`source` 對照在 `compound-*.txt`；`read x <` 與 `python3 -c` 未做關閉對照）。
- **與 PM 補裁決「直譯器不分析、照常放行」的差異（回報，待 PM 確認）：** CC 只有「腳本檔內容」不分析；行內程式（`-c`）一律問／拒，命令列上寫出的外部路徑也問／拒。照 CC 應改為此行為。

### 邊界命令（sa 2027-01-01 lead 追加；bypass，只差 `blockReads` 開關；`-p` 與互動結果一致）

「問／拒」= 互動詢問、`-p` 拒絕。關掉 `blockReads` 時全部直接執行（沙盒缺 `node`、`ruby`、`mytool` 者為 exit 127，未詢問）。`probe7.py`、`out/edge-{p,i}-*.txt`。

| 命令（`E`＝工作目錄外目錄） | `blockReads` 開 |
|---|---|
| `echo /etc/passwd`、`test -f E/secret && echo yes`、`mkdir E/new` | **執行**（不讀內容；`mkdir` 在外部照建） |
| `ls E` | 問／拒 |
| `/usr/bin/git --version`、`git --version` | 執行（絕對路徑的程式本身不算讀外部） |
| `cat /dev/null`、`head -n1 /proc/self/status` | 問／拒 |
| `echo x \| cat /dev/stdin` | 問／拒 |
| `gcc -I/usr/include --version`、`gcc -IE --version`、`mytool --config=E/secret` | 問／拒（`… names '<路徑>', outside the working directories`） |
| `grep --file=E/secret in.txt` | 問／拒 |
| `node -e`、`perl -e`、`ruby -e`（缺執行檔也一樣） | 問／拒（`… runs inline code …`） |
| `eval "cat <檔>"`（內部、外部） | 問／拒（`'eval' can run other commands …`） |
| `… \| xargs cat`（內部、外部） | 問／拒 |
| `find … -exec cat {} ";"`（內部、外部） | 問／拒（`find with '-exec' can run commands …`） |

### 裝置重導向（sa 2027-01-01 lead 追加；bypass＋`blockReads` 開，只差重導向；`probe8.py`、`out/redir-{p,i}.txt`）

| 命令 | 結果（`-p` 與互動一致） |
|---|---|
| `git --version`（對照）、`… 2>/dev/null`、`… >/dev/null`、`… >/dev/null 2>&1`、`… 2>&1` | 執行 |
| `git --version </dev/null` | **問／拒**（`Reads outside the working directories are blocked …`）；關 `blockReads` → 執行 |
| `cat <內部檔>`（對照）、`cat <內部檔> 2>/dev/null` | 執行 |

規則：輸出重導向到裝置不觸發；輸入重導向 `<` 視為讀檔，目標在工作目錄外（含 `/dev/null`）即問／拒。

### `auto`／`plan` 模式與沙箱（sa 2027-01-01，CC 2.1.358；`blockReads` 開，只差模式／沙箱；`probe6.py`、`out/{auto,plan,planfull,sandbox}-{p,i}.txt`）

| 設定 | `cat <外部檔>` | `{ cat <內部檔>; }`、`python3 -c "open(外部檔)"` | `cat <內部檔>` |
|---|---|---|---|
| `auto`（分類器假端點回允許或拒絕） | 問／拒；**分類器未被呼叫** | 問／拒；分類器未被呼叫 | 執行 |
| `plan`（分類器可用、不可用各測） | 問／拒 | 問／拒 | 執行 |
| `bypassPermissions`＋`sandbox.enabled` | 問／拒 | **不問**，交沙箱執行 | 不問，交沙箱執行 |
| `default`＋`sandbox.enabled` | 問／拒 | 問／拒 | 不問，交沙箱執行 |

- 對照：`auto`、`plan`（分類器可用）關掉 `blockReads` 後，由分類器決定（允許 → 讀得到；拒絕 → `denied by the Claude Code auto mode classifier`）。
- `sandbox.enableWeakerNestedSandbox: true` 的結果相同。
- 限制 1：測試沙盒內無法再建 namespace（`bwrap: No permissions to create a new namespace`），「交沙箱執行」者只確認未先詢問；**沙箱本身是否擋住外部讀取未測**。
- 限制 2：端點是 loopback，CC 視為非直接 Anthropic API（互動 `auto` 會先顯示分類器計費提示框，按 Enter 後繼續）。settings-reference 所述「直接 Anthropic API 上，`auto`／`plan` 的分類器可代審原本要詢問的 shell 命令」**未測**。
- ommd 建議（待 PM 裁決）：`blockReads` 的詢問不交給分類器；沙箱啟用且能擋讀時，bypass 下無法解析的命令可交沙箱。
- **PM 裁決（2027-01-01）：** (1) `auto`、`plan` 下 `blockReads` 的詢問不交給分類器（照 CC）。(2) 沙箱啟用時，只有 ommd 沙箱實際擋得住工作目錄外讀取，bypass 下無法解析的命令才交沙箱；擋不住時照樣詢問、`-p` 拒絕（安全理由：CC 沙箱擋讀未測，不得以未驗證的沙箱取代詢問）。

- 未測：沙箱實際擋讀行為、直接 Anthropic API 的分類器代審。

# CC 2.1.358 實測：阻擋工作目錄外讀取時的 `PermissionRequest` hook（sa 2027-01-01，`docs/architecture/SA-172/`）

`-p`，`PermissionRequest` hook 一律回 `allow`。分別測預設、`--permission-prompts none`、`permissions.denyInsteadOfPrompting: true`，三者結果相同。

| `blockReadsOutsideWorkingDirectories` | 工具（目標在工作目錄外） | `PermissionRequest` 有無呼叫 | 結果 |
|---|---|---|---|
| `true` | Read | **沒有**（只有 `PreToolUse`） | 拒絕；hook 無法放行 |
| `true` | Write | 有 | hook 放行後寫入成功 |
| `false` | Read、Write | 有 | hook 放行後成功 |

`--permission-prompts none` 與 `denyInsteadOfPrompting` 下，hook 仍會被呼叫並可放行。未測：互動模式、`PreToolUse` 回 `allow` 能否放行被阻擋的讀取。

**PM 裁決（2027-01-01）：照 CC。** `blockReads` 擋下的目錄外檔案工具讀取不觸發 `PermissionRequest`，hook 無法放行；目錄外寫入（未開 `blockWrites`）照常觸發且可放行。AC-172-HOOK：三種設定（預設、`--permission-prompts none`、`denyInsteadOfPrompting`）下，hook 回 `allow` 時目錄外 Read 仍拒絕且 hook 未被呼叫；對照關掉 `blockReads` → hook 被呼叫且讀取成功。

