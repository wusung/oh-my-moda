# 功能說明
Claude Code 的 sandbox 功能以作業系統層級隔離 shell 命令（Bash、PowerShell、Monitor）：限制檔案系統寫入範圍（預設僅限工作目錄、每使用者暫存目錄、及 `--add-dir` 加入的目錄）與網路存取（一律經過 proxy，依允許網域清單放行）。可於會話中以 `/sandbox` 切換，或以設定檔 `sandbox.enabled` 啟用。

# Claude Code 行為（來源）
基於官方文件（https://code.claude.com/docs/en/sandboxing）：
- 啟用方式：會話內執行 `/sandbox`，或在 `~/.claude/settings.json`／專案 `.claude/settings.json` 設 `"sandbox": { "enabled": true }`。{: .doc}
- 讀權限：預設允許讀取；可按路徑拒絕讀取。{: .doc}
- 寫權限：預設僅可寫工作目錄、每使用者暫存目錄、`--add-dir` 目錄；可用 `filesystem.allowWrite` 擴充、`denyWrite` 拒絕（Linux/WSL2 對不存在路徑會建立 0-byte 檔案）。{: .doc}
- 網路：一律經 proxy；依 `network.allowedDomains` 放行網域；未放行則連線失敗；localhost 需 `allowLocalBinding`（macOS）或排除指令（Linux/WSL2）。{: .doc}
- 憑證遮罩：可將憑證（如 `~/.aws/credentials`）以每會話 sentinel 佔位符遮罩，proxy 於出站請求時代換為真值。{: .doc}
- 模式：auto-allow（沙箱內命令免提示）與 regular permissions（仍走權限流程）。{: .doc}
- 平台：macOS（Seatbelt）、Linux、WSL2（bubblewrap + socat）；原生 Windows 不支援。{: .doc}（此為 CC 的相依；ommd 的 Linux／WSL2 只需 bubblewrap，不需要 `socat`。）
- 排除：`excludedCommands` 可讓特定指令不進沙箱；`failIfUnavailable: true` 可在沙箱不可用時直接失敗退出；`allowUnsandboxedCommands: false` 可禁止沙箱失敗後重試於沙箱外。{: .doc}
- 限制：沙箱只涵蓋 shell 命令；Claude 的檔案編輯工具、MCP 伺服器、hooks 於沙箱外執行；不支援遵循 proxy 變數的工具以外的網路存取（如 UDP/ping）。{: .doc}

# 使用者故事
作為在自有機器或 CI 上執行 AI 代理的開發者，我希望 shell 命令被預設限制在工作目錄與白名單網域內，即使代理被誤導也無法外洩或破壞機器上的其他資料。

# 功能需求 (FR)
- FR-073-01：系統必須支援 `sandbox.enabled` 設定（user/project settings）與 `/sandbox` 會話內切換。
- FR-073-02：沙箱必須限制寫入：預設僅工作目錄、每使用者暫存目錄、`--add-dir` 目錄；`sandbox.filesystem.allowWrite` 可擴充、`denyWrite` 可拒絕。
- FR-073-03（2026-12-23 依 PM 裁決改為照 CC，任務 SA-336）：沙箱必須限制網路，命令只能經 proxy 對外連線。proxy 依下列順序判斷每個主機，先符合者為準：
  1. 符合 `network.deniedDomains` 或 `WebFetch(domain:<主機>)` deny 規則 → 拒絕，即使也在允許清單內。
  2. 符合 `network.allowedDomains`，或已核准的 `SandboxNetworkAccess(domain:<主機>)`、`WebFetch(domain:<主機>)` allow 規則 → 放行。
  3. `network.strictAllowlist: true`，或 managed 的 `network.allowManagedDomainsOnly: true` → 拒絕，不詢問。
  4. 其餘依權限模式：

  | 權限模式 | 未列入的主機 |
  |---|---|
  | default、acceptEdits | 詢問 |
  | plan | 詢問；會話可使用 bypassPermissions 時直接連線 |
  | auto | 交給分類器；分類器失敗或無法使用時拒絕 |
  | dontAsk | 拒絕 |
  | bypassPermissions | 直接連線 |

  - **`-p` 等無法詢問的情況：** 上表寫「詢問」的一律拒絕。`-p` 搭配 bypassPermissions 仍直接連線。
  - **詢問方式：** 命令不等待回答。proxy 先拒絕該連線（HTTP 403），回合結束後顯示 `Allow <主機> in the sandbox?`，可選永久允許、本次會話允許、拒絕。永久允許寫入專案 `.claude/settings.local.json` 的 `permissions.allow`，值為 `SandboxNetworkAccess(domain:<主機>)`。允許後自動開始新回合並告知模型；拒絕則不開新回合。主機名稱顯示前須經 `prompt_text` 處理。
  - **本機服務：** 沙箱有自己的 localhost。主機端的 localhost 只能經 proxy 連線，詢問文字為 `Allow all local ports in the sandbox?`，核准後開放所有本機連接埠。
  - **網域寫法：** 完整主機名稱只符合該主機；`*.example.com` 只符合子網域；可加 `:port`，不加則符合所有連接埠；IPv6 寫成 `[::1]`。`*` 放在中間或結尾不符合任何主機。`deniedDomains` 結尾的 `.` 忽略。
  - **範圍：** `allowedDomains`、`deniedDomains` 任何層都能設並合併。`strictAllowlist` 只採用使用者層、managed、`--settings`，任一為 `true` 即生效，並忽略專案層的允許項目。`allowManagedDomainsOnly` 只採用 managed，生效時只承認 managed 的允許項目；各層的 `deniedDomains` 照常合併。
  - **錯誤內容：** 工具結果須列出被擋的 `<主機>:<埠>` 與原因，至少分成：在拒絕清單、不在允許清單、等待使用者決定。
- FR-073-04（2026-12-23 改寫比對規則，照 CC 2.1.357 實測，D-212）：系統必須支援 `excludedCommands`：符合者在沙箱外執行。**採白名單判定：只有下列能確定的寫法才離開沙箱，其餘與無法解析的一律留在沙箱。**
  - **模式：** 區分大小寫，前後空白忽略。沒有萬用字元時須與命令完全相同，`docker` 只符合不帶參數的 `docker`；`docker *` 帶不帶參數都符合，`docker:*` 相同；`*` 可放在任何位置。空字串與 `Bash(…)` 寫法不符合任何命令。
  - **多個命令：** 以 `&&`、`||`、`;`、`|`、`|&`、`&` 或換行連接時，每一段都要符合某個模式。
  - **比對前去除的前綴：** `timeout`、`nice`、`nohup`、`time`、`stdbuf`、不帶選項的 `env`，可重複；以及值為純文字的 `LANG`、`LC_ALL`、`TZ`、`TERM`、`NO_COLOR`、`NODE_ENV`、`RUST_LOG`、`RUST_BACKTRACE` 指定。去除前後的文字都可用來比對，但 `env *` 與含變數指定的模式沒有作用。其他變數指定（含 `PATH`、`LD_PRELOAD`、`HOME`、`DOCKER_HOST`）留在沙箱。
  - **允許的參數：** 一般文字、引號、`$X`、`${X}`、`${X:-a}`、`${X/a/b}`、`$1`、`$@`、`$?`、`~`、萬用字元，以及只複製檔案描述子的 `2>&1`、`>&2`。
  - **前綴的選項（2026-12-23 補測）：** 可去除 `nice -n 10`、`nice -10`、`stdbuf -oL`、`timeout -k 1 5`、`timeout -s KILL 5`、`timeout --signal=KILL 5`、`timeout --foreground 5`，前綴可相疊。其他寫法留在沙箱，例如 `nice -n10`、`nice --adjustment=10`、`stdbuf -o L`、`time -p`，或選項值含變數。
  - **引號外的反斜線（2026-12-23 補測）：** 引數中的 `\ `、`\;`、`\&`、`\$`、`\"`、`\*`、`\>`、`\\` 是一般文字，不影響判定。行末的 `\` 加換行，前面是空白時視為空白，可以離開沙箱；接在字中間（`a\` 換行 `b`）則留在沙箱。命令名稱含反斜線、引數含跳脫的反引號，都留在沙箱。
  - **管線接 shell 或直譯器：** `docker ps | sh`、`| bash`、`| sh -s`、`| python3 -`、`| xargs docker x` 一律留在沙箱，即使模式同時列出 `sh *` 或為 `*`。
  - **一律留在沙箱，模式為 `*` 也一樣：**
    - 命令替換（`$(…)`、反引號），出現在單引號內也算；程序替換；`$((…))`；`${X:=a}`、`${X@P}`；`$'…'`；沒加引號的 `{a,b}`。
    - 其他重新導向，包含 `>`、`>>`、`<`、`&>`、`2>/dev/null`、`2>&-`、`<<EOF`、`<<<`。
    - 子 shell、`{ …; }`、`if`、`for`、`while`、`[[ … ]]`、函式。
    - 命令名稱加引號、含反斜線或來自變數。
    - 任何一段是 `cd`、`pushd`、`popd`、`export` 或單獨的變數指定。
    - `sudo`、`eval`、`exec`、`command`、`xargs`、`unshare`、`setsid`、`ionice`、`env` 帶選項；`bash -c` 等 shell 的 `-c`。
    - 直譯器帶行內程式碼，例如 `python3 -c`、`node -e`、`perl -e`、`lua -e`、`ruby -e`、`deno eval`／`deno --eval`、`Rscript -e`、`luajit -e`。執行腳本檔（`python3 x.py`、`deno run x.ts`、`Rscript x.R`、`luajit x.lua`）可以離開。（`deno`、`Rscript`、`luajit` 於 2026-12-23 SA-358 加入直譯器清單＝`INTERPRETERS`：從嚴、不依賴 CC 實測，理由為與 `python`／`node`／`lua` 的內部一致性與 D-212「看不懂的留在沙箱」原則；`luajit` 與 `lua` 分別列出，`luajit -e` 不得被當成 `lua`。）
    - 直譯器從標準輸入、互動輸入、`data:` 或遠端取得程式碼（2026-12-24，SA-358，lead 裁決；ommd 自訂，未對照 CC）：
      - `deno`（不帶參數）、`deno repl`（不論選項）、`deno run -`、`deno run data:…`、`deno run https://…`、`deno run http://…`、`deno run npm:…`、`deno run jsr:…`；`deno serve` 與省略 `run` 的寫法相同。`luajit`、`luajit -`、`Rscript -` 依現有直譯器規則，也留在沙箱。
      - `deno` 以子命令區分，不能套用「第一個參數不是選項就是腳本檔」的規則，否則 `deno eval`、`deno repl` 會被當成執行檔案。
      - `deno run` 後第一個參數是本機檔案時，之後都是腳本的參數，不再檢查，例如 `deno run app.ts https://…` 可以離開。檔案前有選項時分不出選項的值與腳本，任何參數或選項值（含 `--import-map=https://…`）符合上述寫法就留在沙箱。
      - `deno` 的其他子命令（`test`、`task`、`fmt` 等）可以離開，但任何參數或選項值是 `-`，或以 `data:`、`http:`、`https:`、`npm:`、`jsr:` 開頭時留在沙箱。例如 `deno test` 可以離開，`deno test https://…` 留在沙箱。`eval`、`repl` 一律留在沙箱。
      - 以上開頭不分大小寫，`HTTPS://` 視同 `https://`；所有子命令都適用。
    - **帶版本的直譯器名稱與不帶版本的同樣判定**（適用整份直譯器清單）：名稱後可直接或以 `-` 接版本，版本可有尾碼，例如 `python3.12`、`luajit-2.1`、`luajit-2.1.0-beta3`、`Rscript-4.3`。`luajit-2.1 -e` 留在沙箱，`luajit-2.1 x.lua` 可以離開。模式的比對不變：`luajit *` 不符合 `luajit-2.1`，須另外列出。
    - 以上直譯器寫法在模式為 `*` 或明確列出該名稱（例如 `deno *`）時結果相同。
    - `git -C`、`git -c`、`git --git-dir`、`git config --file`；`git clone`、`init`、`worktree add`、`worktree move`、`bundle create` 的路徑參數為絕對路徑、以 `~` 開頭或含 `..`。
  - **完整路徑：** `/usr/bin/docker ps` 不符合 `docker *`，須在模式中寫出同樣的路徑。
  - **權限：** 離開沙箱的命令仍依一般權限判定，不因 `autoAllowBashIfSandboxed` 免詢問。
  - **沙箱外重試：** ommd 不自動重試；模型可依 FR-073-20 要求在沙箱外執行。
- FR-073-05：系統必須支援 `failIfUnavailable: true`：沙箱初始化失敗即拒絕執行命令，不得靜默降級為無沙箱。
- FR-073-06：系統必須支援憑證遮罩：設定的憑證檔與環境變數在沙箱內呈現為每會話佔位符，由 proxy 對允許的主機代換真值，其他主機只收到佔位符。設定、HTTPS 與 CA 的規則見 FR-073-14～16。
- FR-073-07：違反沙箱規則的命令必須得到明確錯誤（如 Operation not permitted / Read-only file system），且不得部分執行。
- FR-073-08：`sandbox.enabled=false` 或平台不支援時，系統行為必須等同未啟用（且 `failIfUnavailable` 未設定時可降級但須警告）。

- FR-073-09（專案層放寬 sandbox，2026-12-22 新增，PM f692c20fd 採用，任務 SA-317）：專案層指 `.claude/settings.json`、`.claude/settings.local.json` 與 `ommd.*`。
  - **預設照 CC 允許放寬。** 專案層的 `enabled`、`failIfUnavailable` 覆寫使用者層；`excludedCommands`、`filesystem.allowWrite`、`network.allowedDomains` 與使用者層合併；`denyRead`、`denyWrite` 也是合併，專案層寫空陣列不能清掉使用者層的項目。
  - **鎖定條件：** 有效的 `sandbox.enabled` 在使用者層、`--settings` 或 managed 為 `true`，而且 managed 或 `--settings` 明確設定 `allowUnsandboxedCommands: false`。managed 設 `true` 時，`--settings` 的 `false` 無效。只寫在使用者設定檔的 `false` 不構成鎖定（CC 實測）。
  - **鎖定後忽略專案層的下列內容：** `enabled: false`、`failIfUnavailable: false`（該鍵在較高信任的層為 `true` 時）；`excludedCommands`、`network.allowedDomains`、`filesystem.allowWrite` 的項目；`network.proxy`；`network.allowAllUnixSockets: true`（FR-073-10）；`SandboxNetworkAccess(…)` 與 `WebFetch(domain:…)` allow 規則對沙箱網域清單的作用（FR-073-03）。專案層的 `denyRead`、`denyWrite` 照常生效。
  - **資料夾信任不影響放寬**（照 CC 實測，2026-12-23，D-191）：`-p` 在未信任的資料夾，專案層與 local 層的放寬同樣有效，不印警告；要擋下須用上述鎖定。互動模式仍須先通過 REQ-293 的信任詢問。
  - 忽略時不必通知（CC 同）；ommd 可在 `ommd sandbox` 的狀態輸出列出。
  - **managed 的 `sandbox` 逐鍵合併（2026-12-24，SA-317）：** managed 只覆寫它寫出的鍵，其他鍵沿用下層合併後的值；不得因為 managed 有 `sandbox` 就取代整段。內層的 `filesystem`、`network`、`credentials`、`certificateMasking` 也是逐鍵合併。
    - **單一值：** managed 有寫就用 managed 的值，沒寫則沿用下層。適用 `enabled`、`failIfUnavailable`、`allowUnsandboxedCommands`、`network.proxy`；以及日後加入的 `autoAllowBashIfSandboxed`、`network.allowAllUnixSockets`、`network.allowLocalBinding`、`credentials.preset`。
    - **清單：** 各層項目合併、去除重複，managed 的空陣列不清除下層。適用 `excludedCommands`、`filesystem.allowWrite`、`filesystem.denyWrite`、`filesystem.denyRead`、`network.allowedDomains`、`certificateMasking.paths`；以及日後加入的 `filesystem.allowRead`、`network.deniedDomains`、`network.allowUnixSockets`、`network.allowMachLookup`、`credentials.files`、`credentials.envVars`。
    - **例外：** 只採用 managed 項目的鎖定鍵（如 `network.allowManagedDomainsOnly`）與本條的專案層鎖定，在合併時照常排除該忽略的項目。
    - 相對路徑依該項目所在的設定層解析，再合併。
    - managed 明確寫 `enabled: false` 會關閉沙箱，這是單一值以 managed 為準的結果；下層的 `denyRead` 等清單仍保留，照沙箱關閉時的規則檢查。
  - CC 另可用 managed 的 `network.allowManagedDomainsOnly` 鎖定，並涵蓋 ommd 尚未支援的鍵（`allowRead`、`ignoreViolations` 等）；日後實作這些鍵時一併遵守。

- FR-073-10（Unix socket，2026-12-23 新增，任務 SA-336）：適用 Linux 與 WSL2。
  - **預設擋下。** 沙箱內的命令與其所有子行程呼叫 `socket(AF_UNIX, …)` 一律得到 `EPERM`，不分檔案路徑或抽象位址、stream 或 dgram。`socketpair()` 不擋。
  - **堵住繞道。** `io_uring_setup`、`io_uring_enter`、`io_uring_register` 同樣回 `EPERM`，否則可用 `IORING_OP_SOCKET` 建立 socket。
  - **放行鍵：** `sandbox.network.allowAllUnixSockets`，布林，預設 `false`。設為 `true` 時不套用這道過濾，連 `AF_VSOCK` 一併放行；WSL2 上等於可以啟動 Windows 程式。
  - **範圍：** 任何設定層都能設。專案層的 `true` 預設有效（照 CC），FR-073-09 的鎖定成立時忽略。
  - **`network.allowUnixSockets`（路徑清單）只適用 macOS**，在 Linux、WSL2 忽略，不得當成放行；seccomp 看不到路徑。
  - **不影響：** `excludedCommands` 的命令，以及在沙箱外重試的命令。
  - **ommd 自己的 proxy 橋接不得成為缺口。** 橋接程式先啟動，再對使用者命令套用過濾；使用者命令不能連到橋接用的 socket，也不能以 ptrace 或 `/proc/<pid>/mem` 控制橋接程式。
  - **套用失敗就不執行命令**（CC 實測同），錯誤訊息說明原因；不得在沒有過濾的情況下照常執行。這與 `failIfUnavailable` 無關，該鍵只管整個沙箱無法建立的情況。x86_64、aarch64 以外的架構沒有過濾，啟動時警告（CC 開源碼同）。
  - **必須能在限制非特權使用者命名空間的 Ubuntu 24.04 以上執行**（`kernel.apparmor_restrict_unprivileged_userns=1`），不得要求使用者放寬系統設定。CC 在這種機器上預設無法執行任何沙箱命令，見下方實測；ommd 不照抄這個限制。
  - 命令因此失敗時，錯誤訊息依 NFR-073-04 指出 `sandbox.network.allowAllUnixSockets`。usage.md 須寫明：放行後可連 `docker.sock`，等於可以控制主機。
- FR-073-11（沙箱內不得再建立使用者命名空間，2026-12-23 新增，任務 SA-093）：寫入限制靠唯讀掛載，命令若能自建使用者命名空間，就可能在自己的掛載副本中解除限制（CC 開源碼的說明）。所以 Linux、WSL2 沙箱內的命令不得建立使用者命名空間，不論 `allowAllUnixSockets` 為何。`bwrap` 0.8.0 以上可用 `--disable-userns`，本機實測有效；版本太舊而無法限制時須警告；`failIfUnavailable: true` 時改為拒絕執行（PM 2026-12-23）。

- FR-073-12（會話內 `/sandbox`，2026-12-23 新增，任務 SA-337）：只用於互動模式。
  - **面板：** `/sandbox` 開啟三個分頁，左右鍵切換，上下鍵選擇，Enter 確定，Esc 關閉且不改設定。目前的選項以 `✔` 標示，游標預設停在該項。
  - **Mode 分頁**有三個選項，選定後寫入專案的 `.claude/settings.local.json`，不動使用者層，也不動檔案內其他鍵：

    | 選項 | 寫入 `sandbox` 的值 | 顯示 |
    |---|---|---|
    | Sandbox commands, with auto-allow | `enabled: true`、`autoAllowBashIfSandboxed: true` | `✓ Sandbox enabled with auto-allow for bash commands` |
    | Sandbox commands, with regular permissions | `enabled: true`、`autoAllowBashIfSandboxed: false` | `✓ Sandbox enabled with regular bash permissions` |
    | No sandbox | `enabled: false`、`autoAllowBashIfSandboxed: false` | `○ Sandbox disabled` |

  - **Overrides 分頁：** 「Allow unsandboxed fallback」與「Strict sandbox mode」，分別寫入 `allowUnsandboxedCommands: true`、`false`。後者顯示 `✓ Strict sandbox mode - all commands must run in sandbox or be excluded via the excludedCommands option`。
  - **Config 分頁：** 唯讀，列出目前生效的排除命令、讀寫範圍與網域。
  - **立即生效：** 下一個 Bash 命令就依新設定執行，不必重啟；因為已存檔，重啟後仍有效。
  - **鎖定：** managed 或 `--settings` 設了 `enabled`、`autoAllowBashIfSandboxed`、`allowUnsandboxedCommands` 任一鍵，不論值為何，就不開面板，顯示 `Sandbox settings can't be changed here. Higher-priority settings override them.`，不改任何檔案。FR-073-09 的鎖定必定符合這個條件，所以無法用 `/sandbox` 關閉。`allowUnsandboxedCommands: false` 只寫在使用者檔時不算鎖定。
  - **缺少相依程式：** 沒有 `bwrap` 時只顯示 Dependencies 分頁，列出各程式是否已安裝與安裝指令。
  - **寫檔失敗：** 顯示 `Sandbox settings not changed` 與原因，現有狀態不變，不得顯示已切換。
  - **`/sandbox exclude "<pattern>"`：** 把 pattern 加入同一個檔案的 `excludedCommands`，顯示 `Added "<pattern>" to excluded commands in .claude/settings.local.json`，立即生效。沒給 pattern 時顯示 `Nothing excluded.` 與用法。FR-073-09 鎖定時不寫檔，說明是哪一層的設定使專案的排除項目無效。
- FR-073-13（`sandbox.autoAllowBashIfSandboxed`，2026-12-23 新增，任務 SA-337）：布林，預設 `false`，任何層都能設。`true` 時，實際在沙箱內執行的 Bash 命令不詢問；`false` 時照一般權限流程。下列情況即使為 `true` 仍照一般流程：在沙箱外執行的命令、符合 deny 規則或 `Bash(git push *)` 這類有內容的 ask 規則、plan 與 auto 模式、對重要路徑的 `rm`／`rmdir`。沙箱不可用而降級時不得自動允許。
  - **資料夾信任不影響這個鍵**（照 CC，PM 2026-12-23 裁決 b63cd6e70）：專案層（含 `.claude/settings.local.json`）的值在 `-p` 未信任的資料夾也有效，不印警告。互動模式仍須先通過 REQ-293 的信任詢問才能啟動。

- FR-073-14（憑證設定，2026-12-23 新增，任務 SA-338）：設定鍵照 CC，為 `sandbox.credentials`。
  - `files[]`（`path`、`mode`）與 `envVars[]`（`name`、`mode`），`mode` 為 `deny` 或 `mask`；各層陣列合併。
  - **`deny`：** 檔案不可讀，環境變數移除。同一變數同時有 `deny` 與 `mask` 時以 `deny` 為準。任何層都能設。
  - **`mask`：** 命令看到 `fake_value_<UUID>`，每個會話不同，同一會話內不變。只採用使用者層、managed、`--settings` 的項目；專案層的 `mask` 忽略並警告。
  - **`injectHosts`：** 限定可代換真值的主機，比對時忽略連接埠；這些主機仍須通過 FR-073-03。省略時，所有放行的主機都會收到真值，usage.md 須建議每個項目都設定。
  - **`extract`：** 至少含一個擷取群組的正規表示式，只遮罩第 1 群組，其餘內容保留。省略時整個檔案或整個值換成一個佔位符。
  - **`onExtractNoMatch`：** `warn`（預設，照原樣提供真值並警告）、`deny`、`error`（沙箱不啟動）。
  - **檔案無法遮罩時改為 `deny`：** glob、超過 8 MiB、非 UTF-8；macOS 上一律改為 `deny`。
  - **真值只存在 ommd 行程的記憶體**，不寫入磁碟、日誌、逐字稿或錯誤訊息。
  - 第一版不含 `decode`、`maskClaims`、`maskDuplicates`、`awsPairs`、`sigv4`。項目出現不支援的欄位時，該項目改為 `deny` 並警告，不得照原樣提供真值（ommd 自訂）。
  - 現有的 `certificateMasking.paths` 是 ommd 自訂鍵，CC 沒有，也從未有遮罩作用。改為視同 `credentials.files` 的 `deny` 項目，並警告請改用新鍵（ommd 自訂）。
- FR-073-15（HTTPS 代換與 CA，2026-12-23 新增，任務 SA-338）：
  - **開關：** `sandbox.network.tlsTerminate`，預設不設，proxy 不解開 TLS。設為 `{}` 時每會話產生臨時 CA；設 `caCertPath` 與 `caKeyPath` 時用指定的 CA。只採用 managed、`--settings`、使用者層，依此優先序取一個；專案層忽略。
  - **沒有開啟而有 `mask` 項目：** 命令仍只看到佔位符，HTTPS 請求照原樣通過，伺服器收到佔位符；啟動時警告須設定 `tlsTerminate`。不得退回提供真值。
  - **臨時 CA：** 私鑰只留在 ommd 行程，不得出現在沙箱可讀的路徑，也不加入系統或使用者的信任清單。沙箱內只看得到憑證組合檔，內容為該 CA 加上系統原有的根憑證。會話結束時刪除相關檔案；異常結束留下的檔案，下次啟動時清除自己建立且行程已不存在的部分。
  - **讓沙箱內的程式信任 CA：** 設定下列環境變數指向組合檔：`NODE_EXTRA_CA_CERTS`、`SSL_CERT_FILE`、`CURL_CA_BUNDLE`、`REQUESTS_CA_BUNDLE`、`PIP_CERT`、`GIT_SSL_CAINFO`、`AWS_CA_BUNDLE`、`CARGO_HTTP_CAINFO`、`DENO_CERT`、`CLOUDSDK_CORE_CUSTOM_CA_CERTS_FILE`、`NIX_SSL_CERT_FILE`。只在沙箱內設定。
  - **上游驗證：** proxy 必須驗證真正伺服器的憑證，失敗時回 502，不得送出任何憑證，也不提供略過選項。使用者以 `NODE_EXTRA_CA_CERTS` 提供的 CA 要納入驗證。
  - 固定憑證（pinning）或使用 mTLS 的程式會失敗，usage.md 須說明可改用 `excludedCommands`。
- FR-073-16（代換範圍，2026-12-23 新增，任務 SA-338）：
  - 代換請求標頭與內文中的佔位符，內文長度改變時須正確重算或改用 chunked。
  - 不代換網址（路徑與查詢字串），也不代換 Base64 編碼後的內容，所以 `curl -u user:$TOKEN` 這類 Basic 認證無法使用，usage.md 須說明。
  - 純 HTTP 預設不代換；`credentials.allowPlaintextInject: true` 才代換，範圍為使用者層、managed、`--settings`。
  - 遮罩整個檔案時真值可能含結尾換行，代入標頭前須去除結尾的 CR、LF（ommd 自訂；CC 會因此回 502）。

- FR-073-17（macOS，2026-12-23 新增，任務 SA-339）：
  - **隔離方式：** 以絕對路徑 `/usr/bin/sandbox-exec` 與動態產生的 Seatbelt 設定檔執行 Bash 命令，子行程一併受限。不需要安裝其他程式，`/sandbox` 沒有 Dependencies 分頁。
  - **與 Linux 相同的規則：** FR-073-02～05、07～09、12、13、18，以及代換與 CA（FR-073-15、16）。寫入被擋時的系統錯誤為 `Operation not permitted`。
  - **網路：** 只能連到 ommd proxy 使用的本機連接埠，其他一律拒絕。沙箱與主機共用 localhost，所以預設不能連線到其他本機服務，也不能監聽。`network.allowLocalBinding: true` 開放監聽與所有本機連接埠；這個鍵在 Linux、WSL2 沒有作用。
  - **Unix socket：** 預設全部拒絕。`network.allowUnixSockets` 列出的路徑放行，`network.allowAllUnixSockets: true` 全部放行。
  - **XPC：** `network.allowMachLookup` 列出可查詢的服務名稱，結尾可用一個 `*`。
  - **憑證：** `credentials.files` 的 `mask` 一律改為 `deny`；環境變數照常遮罩。
  - **路徑：** 比對前先解析符號連結，`/tmp` 與 `/private/tmp`、`/var` 與 `/private/var` 視為同一路徑。
  - FR-073-09 鎖定時，忽略專案層的 `allowLocalBinding: true`、`allowUnixSockets` 與 `allowMachLookup` 項目。
  - `sandbox-exec` 無法執行時依 FR-073-08 警告降級，或依 `failIfUnavailable` 拒絕執行。
  - 第一版不含 `allowAppleEvents`、`allowNewRepositories`、`enableWeakerNetworkIsolation`。`gh`、`gcloud`、`terraform` 等 Go 程式在 macOS 沙箱內可能無法驗證 TLS，usage.md 須說明改用 `excludedCommands`。
  - **完成前：** macOS 依 FR-073-08 警告後以無沙箱執行。

- FR-073-18（預設隱藏憑證位置，2026-12-23 新增，任務 SA-340）：沙箱啟用時，沙箱內的命令與其子行程預設讀不到下列位置，由作業系統層強制。

  | 類別 | 位置 |
  |---|---|
  | SSH | `~/.ssh`，但 `known_hosts`、`allowed_signers` 與最多 100 個 `*.pub` 可讀 |
  | AWS、Google Cloud、Azure、Okta | `~/.aws`、`~/.config/gcloud`、`~/.azure`、`~/.okta` |
  | Vault、Terraform、GnuPG | `~/.vault-token`；`~/.terraform.d/credentials.tfrc.json`、`~/.terraformrc`；`~/.gnupg` |
  | Claude Code | `~/.claude/.credentials.json`、`~/.claude/.device-keys.json` |
  | ommd（自訂） | `~/.ommd/auth/`（整個目錄，D-361，PM 2026-12-31；命令開始時目錄不存在也要擋）、`~/.ommd/.credentials.json`（舊路徑）、`~/.ommd/token.json`、`~/.moda/auth.json`、`~/.claude/mcp-credentials.json`、`~/.config/ommd/remote-authorized-keys` |

  - **不在清單內：** npm、`gh`、`~/.git-credentials`、`~/.netrc`、Docker、Kubernetes 的憑證仍可讀（照 CC），使用者可自行加入 `denyRead` 或 `credentials.files`。環境變數也不受影響。
  - **符號連結：** 以解析後的實際位置隱藏，從任何路徑都讀不到。
  - **寫入：** 這些位置本來就不可寫。命令寫入失敗時，工具結果附註：看似不存在的檔案可能存在，在沙箱外寫入可能覆蓋，須先告知使用者並等待回答。
  - **重新開放：** `filesystem.allowRead` 列出該位置或其內的檔案，只開放所列的部分。較寬的路徑（例 `~/`）不能重新開放。`filesystem.allowWrite` 或 `--add-dir` 指到該位置時，也變成可讀。
  - **全部關閉：** `credentials.preset`，`"standard"`（預設）或 `"none"`。`none` 不影響使用者自己的 `denyRead` 與 `credentials.files`。無效的值視為 `standard` 並警告。
  - **專案層限制：** 專案層（含 `.claude/settings.local.json`）的 `preset` 一律忽略；`allowRead`、`allowWrite` 指到這些位置、其內部或其上層的項目，都不能重新開放。只採用使用者層、managed、`--settings`，managed 優先。這項限制不需要 FR-073-09 的鎖定。
  - **`filesystem.allowRead` 的一般用途（新增鍵）：** 在 `denyRead` 範圍內重新開放讀取，各層合併，專案層可用。較寬的 `allowRead` 不能打開其內另外明列的 `denyRead`。FR-073-09 鎖定時忽略專案層的項目（比 CC 簡化：CC 只忽略其中一部分）。
  - **啟動提示：** 清單中有位置實際存在而被隱藏時，在 stderr 或互動畫面印一次，列出類別名稱與開放方法；都不存在時不印。文字比照 CC：`Sandboxed commands can't read your <類別> credentials by default. To allow one, add its path (such as ~/.aws) to sandbox.filesystem.allowRead in your user settings. To allow all, set sandbox.credentials.preset to "none" there.`
  - **範圍：** 只涵蓋沙箱內的命令。`excludedCommands`、沙箱外重試、Read 等工具、hooks 與 MCP 伺服器仍讀得到，usage.md 須說明。沙箱停用或不可用而降級時沒有這項保護。
  - **行為變更：** changelog 須寫明，沙箱內經 SSH 的 `git push`、`aws`、GPG 簽章等命令可能失敗，並附重新開放的方法。沙箱內執行的 ommd 也讀不到已儲存的登入。

- FR-073-19（git repo 與 worktree，2026-12-23 新增，任務 SA-353）：沙箱內可以提交與操作分支，但不能改動會讓 git 執行其他程式的設定。
  - **worktree 的寫入範圍：** 工作目錄是 git worktree 的根目錄時，主 `.git` 可寫，下列唯讀位置除外。主工作樹的其他檔案維持唯讀。主 repo 為 bare 時相同。
  - **辨識條件：** `.git` 檔指向 `<主 .git>/worktrees/<名稱>`，而且該處的 `gitdir` 指回這個工作目錄。不符時不開放任何額外位置，防止偽造的 `.git` 檔打開別的 repo。
  - **工作目錄在 repo 或 worktree 的子目錄時：** `.git` 維持唯讀，`git commit` 會失敗（照 CC）。usage.md 說明可從根目錄啟動，或自行加入 `allowWrite`。
  - **唯讀位置，已存在者不能修改，不存在者不能建立：**

    | 範圍 | 位置 | 來源 |
    |---|---|---|
    | 工作目錄的 `.git`；worktree 的主 `.git`；工作目錄內啟動前已存在的巢狀 repo | `config`、`hooks`、`config.worktree`、`objects/info/alternates`、`worktrees/` 的項目增刪 | CC |
    | 同上 | `commondir` | ommd 自訂 |
    | worktree | 工作目錄的 `.git` 檔；`worktrees/<名稱>/` 的 `commondir`、`gitdir`、`config.worktree` | CC |
    | 子模組，含巢狀與 `worktrees/<名稱>/modules/` 內的 | `modules/**` 每個 repo 的 `config`、`hooks`、`config.worktree`、`commondir`；子模組工作目錄的 `.git` 檔 | ommd 自訂 |
    | 工作目錄 | `.gitmodules` | CC |

  - **不得繞過：** 把上述位置或其任一層上層改名、刪除、換成符號連結，都要失敗。
  - **`commondir` 的佔位：** 原本不存在時，須以內容為 `.` 的佔位檔擋住。空的佔位檔會讓所有 git 命令失敗（實測）。命令結束後清除。
  - **不必保護：** `info/attributes`。它只能選用 `config` 已定義的程式，單獨改寫不會執行任何東西（實測）。
  - **`denyWrite` 優先：** 列入 `.git` 時整個唯讀，`git commit` 隨之失敗。
  - **因此會失敗的操作：** `git config`、`git remote add`、`git branch -m`、`git worktree add`（以上照 CC）；在子模組內 `git config`、首次 `git submodule update --init`（ommd 自訂）。錯誤訊息依 NFR-073-04 指出原因。
  - **仍可能逃出沙箱，usage.md 須說明：** 沙箱內的命令可以改寫 `rebase-merge/git-rebase-todo`，之後在沙箱外執行 `git rebase --continue` 會執行其中的命令；也可以建立新的巢狀 repo 並加入索引，之後在沙箱外執行 `git status` 會執行該 repo 設定的程式（兩者皆已實測）。前者擋下會使 rebase 無法使用，後者無法以唯讀位置防止。不信任內容時應以 `denyWrite` 列入 `.git`。

- FR-073-20（沙箱外執行的要求，2026-12-23 新增，任務 SA-354）：
  - **參數：** Bash 工具新增選填布林參數 `dangerouslyDisableSandbox`。`true` 時該次命令要求在沙箱外執行，只對這一次有效。
  - **`allowUnsandboxedCommands`：** 預設 `true`。生效值為 `false` 時忽略此參數，命令照常在沙箱內執行，不報錯。`excludedCommands` 不受影響。
  - **各層合併：** 使用者層、`--settings` 或 managed 任一為 `false`，專案層的 `true` 無效。專案層可以設為 `false`。
  - **權限：** 照一般流程判定，依權限模式：

    | 權限模式 | 沒有符合的 allow 規則 | 有 `Bash(<命令> *)` allow 規則 |
    |---|---|---|
    | default、acceptEdits | 詢問；`-p` 拒絕 | 執行 |
    | plan | 照 plan 模式原有的判定；`-p` 沒有分類器時拒絕 | 執行 |
    | auto | 交給分類器；無法使用時拒絕 | 執行 |
    | dontAsk | 拒絕 | 執行 |
    | bypassPermissions | 執行，不詢問 | 執行 |

  - **不帶內容的 `Bash` allow 規則不足以免詢問。** 必須是有內容且符合該命令的規則。`Bash(dangerouslyDisableSandbox:true)` 寫在 allow 也沒有作用。
  - **`autoAllowBashIfSandboxed` 不適用：** 要求在沙箱外執行的命令，不得因該設定免詢問。
  - **以規則管制：** `Bash(dangerouslyDisableSandbox:true)` 可寫在 ask 或 deny，優先於 allow 與 bypassPermissions。只符合實際帶有 `true` 的呼叫。要在 bypassPermissions 或 auto 模式下仍然詢問，須使用此 ask 規則。`allowUnsandboxedCommands: false` 時參數已忽略，規則不必比對。
  - **詢問畫面：** 標題為 `Bash command · unsandboxed`。不提供「不再詢問」的選項。
  - **給模型的說明：** 沙箱啟用時告知預設留在沙箱；只有使用者明確要求，或剛失敗且有沙箱限制的證據時才使用此參數；每次都要重新判斷；失敗若涉及任務不需要的憑證、檔案或主機，應告知使用者而不是重試。`allowUnsandboxedCommands: false` 時改為說明參數已停用。
  - **沙箱未啟用或已降級時：** 參數沒有作用，照一般權限流程。
  - **`failIfUnavailable: true` 而沙箱無法建立時：** 照 FR-073-05 拒絕執行，此參數不能繞過。
  - **範圍：** 主會話、子代理與背景命令相同。沙箱外執行的命令不受 FR-073-02、03、10、18、19 保護。
  - Overrides 分頁（FR-073-12）切換的就是 `allowUnsandboxedCommands`。
- FR-073-23（符號連結的登記機制，2026-12-23 新增，lead 裁決；FR-073-21、22 共用）：ommd 無法在 `bwrap` 內把符號連結本身掛成唯讀（lead 本機 Ubuntu bwrap 0.11.1 實測：`--ro-bind` 落到連結的目標、`open_tree(AT_SYMLINK_NOFOLLOW)` 與 `unshare` 都被系統拒絕），因此改以「登記預期目標、載入時以登記為準」實作 FR-073-21、22：
  - **登記：** 沙箱命令啟動前，把可寫目錄內所有相關連結的路徑與預期目標寫入使用者的 state 目錄，內容含擁有者行程編號與啟動時間。相關連結＝受保護設定檔、git 設定、隱藏位置及其每一層上層連結，以及可寫範圍（`allowWrite`、附加目錄）途中的每一層連結。
  - **登記檔可信：** 檔案 0600、目錄 0700，以原子改名寫入；沙箱內一律唯讀，即使 `allowWrite` 涵蓋該目錄。登記檔損毀或無法寫入時不執行該沙箱命令並說明原因。
  - **載入以登記為準：** ommd 載入設定（hooks、statusLine、MCP、權限）或解析可寫範圍時，路徑途中有已登記的連結就直接用登記目標開啟，不經現況連結。沒有登記檔時行為與現行相同，且不得增加明顯的啟動時間。
  - **還原與擁有者異常：** 命令結束後確認連結仍指向預期目標，不同則還原、確認後才移除登記；可寫範圍途中的連結同樣處理。擁有者異常結束（`kill -9`、逾時、背景行程使 `wait_for_exit` 逾時）時登記保留，由下一個 ommd 行程先還原再移除（以行程編號加啟動時間判斷擁有者是否存在）。
  - **並行：** 多個會話登記同一連結時以最早登記的預期目標為準，後來者不得把已被換掉的連結登記成原狀；最後一個使用者結束後才移除。
- FR-073-21（可寫範圍不得被符號連結改寫，2026-12-23 新增，任務 D-227）：
  - **固定一次：** 可寫根（工作目錄、`additionalDirectories`、`allowWrite`、`$TMPDIR`）在會話開始時解析符號連結一次並固定；沙箱與 Write、Edit 的工作目錄判定（REQ-172 `block::working_directories`）共用這一組固定的實際路徑，不得每次呼叫重新 canonicalize 附加目錄的符號連結（D-227b）。
  - **換掉連結無效：**（`allowWrite` 與附加目錄在沙箱內的寫入，改依下一點；經過連結就不開放，不再採用登記目標。）命令換掉可寫根本身或其任一層上層的符號連結後，當次與後續命令、以及重新啟動或 resume 的會話，都不得因此把連結的新目標當成可寫（D-227a）。以 FR-073-23 的登記機制實作：解析可寫範圍時，途中已登記的連結一律用登記目標，不經現況連結。
  - **經過連結或無法解析的路徑不開放（2026-12-24，任務 D-237，照 CC；取代同日 a4aae68bc 的分類規則，並撤回 2026-12-23「會話開始前就存在的合法連結照常放行」中沙箱寫入的部分）：** 適用 `allowWrite` 各層設定的項目，以及附加目錄（`additionalDirectories`、`--add-dir`、`/add-dir`）在沙箱內的寫入。
    - **經過連結：** 路徑本身或任何一層上層是符號連結，就不開放。連結在專案內或專案外、由使用者或系統建立（例如 `/var/run`）、家目錄本身是連結，都一樣。連結的目標不因此開放；目標另外列在設定中，或本來就在工作目錄內時，照該項目開放。
    - **無法解析：** 沒有權限、連結迴圈、讀取錯誤等，同樣不開放。不區分位置，也不拒絕執行。
    - **其他命令照常執行。** 該項目在整個會話都不開放，之後連結移除或變得可讀也不重新判斷；重新載入設定或重新啟動才重新判斷。
    - **會話中變成連結：** 原本開放的路徑或其上層，在之後的命令執行前已是連結時，該命令起不再開放。檢查之後、掛載之前才被換掉時，依 FR-073-23 拒絕執行。途中有已登記的連結時視為經過連結，不看現況。
    - **不適用：** 工作目錄與 `$TMPDIR`。兩者經過連結時照常使用解析後的位置；無法解析時拒絕執行。
    - **警告：** 每個項目每個會話一次，寫到 stderr，子代理不重複。內容為設定的寫法、連結的位置與它目前指向的實際路徑，並請使用者**先確認連結是自己建立的**，再把設定改成實際路徑。連結可能是先前的命令換上的，直接照抄會開放錯誤的位置。無法解析時改寫原因。控制字元依既有方式處理。`-p` 的 stdout 與 `json`、`stream-json` 的內容不變。
    - **不警告：** 路徑不存在或上層是檔案（途中沒有連結），以及解析後的位置本來就可寫。
    - **Write、Edit 與附加目錄：** 沙箱生效時，不開放的附加目錄也不算工作目錄，寫入依一般權限流程處理。讀取不變。沙箱關閉時維持上面的「固定一次」。
    - **`failIfUnavailable: true` 不影響本條：** 沙箱本身可用，只是少開放一個路徑。
    - **`denyRead`、`denyWrite` 與受保護的設定檔不適用本條：** 照原有做法跟隨連結並套用限制，無法解析時拒絕執行（PM 2026-12-24 維持）。
  - **範圍：** 主會話、子代理、背景命令、前景與沙箱內外一致。
- FR-073-22（設定檔與受保護位置的符號連結，2026-12-23 新增，任務 D-226）：
  - 受保護（唯讀）的設定檔、git 設定與預設隱藏的憑證位置（FR-073-02、18、19），若本身是符號連結或其上層是符號連結，保護必須涵蓋連結所在的位置：沙箱內的命令不得在該位置刪除連結後建立新檔、或把連結改指到別處而在會話結束後留存。
  - **（D-226a，必修，不得只靠事後還原）** 沙箱內的命令**在執行期間**也不得使受保護設定檔的符號連結暫時指向攻擊者的檔案。理由：事後還原有一段時間窗，第二個會話若在窗內啟動，會載入被換掉的設定並在沙箱外執行其 `PreToolUse` hook，且還原後仍跨會話留存（PM 以 #716 建置重現，CC 同情境不執行）。以 FR-073-23 的登記機制實作：ommd 載入設定時對已登記的連結一律用登記目標，使第二個會話在窗內也不會讀到被換掉的設定（不依賴 `restore_link` 的時機）。
  - 事後還原（`restore_link`）仍保留為縱深防禦，且：(i) 不因背景行程使 `wait_for_exit` 逾時而被略過（改由 FR-073-23 的下一個行程還原）；(ii) 還原時移開的原內容（`<名稱>.sandbox-<uuid>`）不得留在會被載入為設定的位置，有使用者需要的內容時移到 state 目錄並於 stderr 說明位置，不直接刪除。
  - 由設定檔指定、會在沙箱外執行的 hook、statusLine、MCP 伺服器，其來源設定檔在沙箱內一律不可新增或改寫（含經由符號連結），使沙箱內的命令無法藉此於沙箱外取得執行。
  - **已知限制：** (1) 執行時間窗內，ommd 以外的程式（使用者自行開啟的其他工具）仍可能看到被換掉的連結，屬 OS 層限制，與 CC 同等。(2) 沙箱關閉時命令換掉連結對下一個會話不處理——這類命令本來就能寫入任何位置；但 FR-073-21 的 D-227b（附加目錄每次重新跟隨）在沙箱開與關都必修。

# 非功能需求 (NFR)
- NFR-073-01（2026-12-23 改為固定上限）：啟用沙箱時，每個命令由 ommd 自己額外增加的時間，中位數不得超過 **20 ms**。`bwrap` 本身的時間不計入，但須一併記錄。proxy 連線建立應重用連線池。
  - **計算：** 額外時間＝（啟用時的命令總時間 − 其中 `bwrap` 的時間）−（未啟用時的命令總時間 − 單獨執行 `sh -c true` 的時間）。
  - **量法：** release 建置，命令為 `true`，本機 stub。命令總時間從 stub 送完工具呼叫，到收到下一個請求為止。`bwrap` 的時間由 `PATH` 中的計時包裝程式記錄起訖。啟用與未啟用分組交錯，各至少 50 次，各項取中位數。
  - **紀錄：** 四項中位數、CPU 核心數、量測前後的 1 分鐘負載。負載高於核心數時得到的超標結果不算 FAIL，須在負載低於核心數時重測。
  - **訂定依據（SA 2026-12-23）：** PR #716 的 debug 建置，12 核心，負載約 34，各 60 次。啟用 37.6 ms，其中 `bwrap` 17.2 ms；未啟用 11.4 ms；`sh` 1.4 ms。扣除 `bwrap` 後的中位數為 20.0 ms，額外時間約 10 ms。上限取約兩倍，release 建置尚未量測。
- NFR-073-02：denyWrite/denyRead 規則必須在子行程（shell、管線、子 shell）全程生效，不得被子行程自行解除。
- NFR-073-03：為沙箱建立的暫存資源（proxy socket、暫存檔）於會話結束後必須清理。
- NFR-073-04：沙箱錯誤訊息必須可行動（指出被拒絕的目標與對應的設定鍵），不得僅回傳通用 EPERM 而無上下文。

# 驗收條件（可測試）
- AC-073-01：啟用沙箱後執行 `touch $HOME/test-sandbox-escape` 失敗且檔案不存在；在工作目錄內 `touch ./ok.txt` 成功。
- AC-073-02（2026-12-23 修訂）：設 `network.strictAllowlist: true`，`curl https://example.com`（未列入 allowedDomains）在沙箱內失敗；加入 `allowedDomains: ["example.com"]` 後成功。
  - 間接連線（PM 2026-12-22 更正，見 docs/acceptance/SA-093.md）：`env curl -s <未列入主機>`、`python3 -c "import urllib.request as u; u.urlopen('<未列入主機>')"` 同樣失敗，伺服器收到 0 次請求。`example.com` 列入後，這兩種寫法對它都成功。
  - 依權限模式（不設 `strictAllowlist`，本機 stub 當作未列入的主機，`-p`）：default、acceptEdits、dontAsk → 失敗，stub 收到 0 次請求；bypassPermissions → 成功。bypassPermissions 加上 `strictAllowlist: true`，或把主機同時列入 `allowedDomains` 與 `deniedDomains` → 失敗，工具結果的原因各不相同。
  - 專案層設 `strictAllowlist: false` 不能取消使用者層的 `true`；使用者層為 `true` 時，專案層的 `allowedDomains` 無效。managed 設 `allowManagedDomainsOnly: true` 時，使用者層的 `allowedDomains` 無效。
  - auto 模式：分類器 stub 回 HTTP 500 → 失敗，stub 主機收到 0 次請求。
  - 互動 default 模式：命令先失敗，回合結束後出現詢問。選永久允許 → `.claude/settings.local.json` 出現 `SandboxNetworkAccess(domain:<主機>)`，模型收到告知，再次連線成功，重啟後仍成功；選本次會話 → 連線成功但不寫檔；選拒絕 → 再次連線仍失敗。
- AC-073-03（2026-12-23 改用本機 stub，不得使用真實憑證或外部主機）：HTTPS stub 使用測試 CA，並列入 `NODE_EXTRA_CA_CERTS`；`tlsTerminate: {}`，`allowedDomains: ["localhost", "127.0.0.1"]`，環境變數假值以 `mask` 遮罩，`injectHosts: ["localhost"]`。`curl --noproxy '' -H "Authorization: Bearer $VAR"` 送到 `https://localhost:<埠>` → stub 收到真值；送到 `https://127.0.0.1:<埠>` → 收到佔位符；命令中 `echo $VAR` 只看到佔位符。
- AC-073-04：設定 `sandbox.failIfUnavailable: true` 且以 LD_PRELOAD/權限撤銷使沙箱無法建立時，任何 shell 命令以非零退出並輸出明確錯誤。
- AC-073-05（2026-12-23 改寫，FR-073-04）：`docker` 用記錄參數到 `<外部目錄>` 的假程式，放在 `PATH` 中；寫得到紀錄即為沙箱外。
  - `["docker *"]`：`docker`、`docker ps`、`docker ps 2>&1`、`docker "$HOME"`、`timeout 5 docker ps`、`LANG=C docker ps` → 沙箱外。同一會話的 `touch <外部目錄>/f` 仍失敗。
  - `["docker"]`：`docker` → 沙箱外；`docker ps` → 沙箱內。
  - `["docker *", "echo *"]`：`echo a && docker ps`、`echo a | docker ps` → 沙箱外。`docker ps; ls`、`docker $(echo ps)`、`` docker `echo ps` ``、`docker '$(x)'`、`docker <(echo a)` → 沙箱內。
  - 直譯器行內程式碼（SA-358），模式為 `["*"]`：`deno eval 'x'`、`deno --eval 'x'`、`Rscript -e 'x'`、`luajit -e 'x'`、`python3 -c 'x'`、`node -e 'x'`、`lua -e 'x'` → 都留在沙箱（寫外部失敗）。對照：`deno run x.ts`、`Rscript x.R`、`luajit x.lua`、`python3 x.py`（執行腳本檔）→ 沙箱外。以假直譯器（寫專案外標記）驗證：留在沙箱者標記不出現、沙箱外者出現。
  - 直譯器的其他程式碼來源與帶版本的名稱（SA-358，2026-12-24），假直譯器同上，另放 `luajit-2.1`、`luajit-2.1.0-beta3`、`Rscript-4.3`。兩組模式各測一次，結果相同：`["*"]`；`["deno *", "Rscript *", "luajit *", "luajit-2.1 *", "luajit-2.1.0-beta3 *", "Rscript-4.3 *"]`。
    - 沙箱內：`deno`、`deno repl`、`deno repl --allow-net`、`deno run -`、`deno run data:text/javascript,x`、`deno run https://example.invalid/x.ts`、`deno run --allow-net https://example.invalid/x.ts`、`deno run --import-map=https://example.invalid/m.json x.ts`、`deno run npm:x`、`deno run jsr:@a/b`、`deno serve https://example.invalid/x.ts`、`deno https://example.invalid/x.ts`、`deno eval 'x'`、`luajit -`、`Rscript -`、`luajit-2.1 -e 'x'`、`luajit-2.1.0-beta3 -e 'x'`、`Rscript-4.3 -e 'x'`。
    - 沙箱內（其他子命令與大小寫）：`deno test https://example.invalid/x.ts`、`deno test x.ts https://example.invalid/y.ts`、`deno test --import-map=https://example.invalid/m.json`、`deno test data:text/javascript,x`、`deno test npm:x`、`deno test jsr:@a/b`、`deno test http://example.invalid/x.ts`、`deno fmt -`、`deno run HTTPS://example.invalid/x.ts`、`deno test Https://example.invalid/x.ts`、`deno run DATA:text/javascript,x`、`deno run NPM:x`。
    - 沙箱外：`deno run x.ts`、`deno run --allow-net x.ts`、`deno run x.ts https://example.invalid/`、`luajit-2.1 x.lua`、`luajit-2.1.0-beta3 x.lua`、`Rscript-4.3 x.R`、`deno test`、`deno test x.ts`、`deno task build`、`deno fmt`。
    - 沙箱內（管線不得放寬）：`echo x | deno run -`、`echo x | deno run x.ts`、`echo x | luajit-2.1 x.lua`。
  - `["*"]`：FR-073-04「一律留在沙箱」每一類至少一例 → 沙箱內。`docker ps`、`<完整路徑>/docker ps` → 沙箱外。
  - `["docker *"]`：`FOO=1 docker ps`、`PATH=<目錄> docker ps`、`sudo docker ps`（假 `sudo`）、`<完整路徑>/docker ps`、`cd . && docker ps` → 沙箱內。
  - `["git *"]`：`git init <外部目錄>/r`、`git init ../r` → 沙箱內，外部沒有產生目錄。
  - 解析失敗的命令（例 `docker "ps`）→ 沙箱內。
  - `["docker *"]`，反斜線：`docker a\ b`、`docker a\;b`，以及分三行、每行以空白加 `\` 結尾的 `docker run -v a:b img` → 沙箱外，假程式收到的參數正確。`\docker ps`、`` docker a\`b ``、`docker a\` 換行 `b` → 沙箱內。
  - `["docker *"]`，前綴選項：`nice -n 10 docker ps`、`timeout 5 nice -n 10 docker ps`、`stdbuf -oL docker ps` → 沙箱外；`nice --adjustment=10 docker ps`、`time -p docker ps` → 沙箱內。
  - `["docker *", "sh *"]` 與 `["*"]`：`docker ps | sh`、`docker ps | bash` → 沙箱內。
- AC-073-06：停用沙箱後（`sandbox.enabled: false`）行為與 073-01/02 相反，且 `ommd sandbox` 的輸出含停用警告。
  - `-p` 與互動工作階段啟動時不另外印停用警告（PM 2026-12-24）：這是使用者自己的設定，沙箱本來就預設不啟用；CC 在 `-p` 也不印（見下方「放寬邊界的鍵」實測）。沙箱已啟用但無法使用時，仍依 AC-073-08 警告。
- AC-073-07：子行程（`sh -c 'touch $HOME/x'`）同樣被拒絕（規則遞迴生效）。
  - 間接寫入（PM 2026-12-22 更正，見 docs/acceptance/SA-093.md）：在工作目錄執行 `cd .. && touch esc`、`python3 -c "import os; os.chdir(os.pardir); open('esc','w')"` 同樣失敗，上層目錄沒有 `esc`。
  - 對照：同樣兩種寫法改寫到工作目錄的子目錄內，檔案建立成功。
  - 工作目錄的上層不得位於暫存目錄或其他可寫範圍，否則無法驗證。
- AC-073-08：`sandbox.enabled=false` 或平台不支援時，系統行為必須等同未啟用。沙箱已啟用但無法使用，且未設 `failIfUnavailable` 時，可降級但須在啟動時輸出 `"NO sandbox and NO path isolation"` 警告。`sandbox.enabled=false` 時不印這個警告，停用警告依 AC-073-06。

- AC-073-09（FR-073-09）：使用者層 `enabled: true`、`denyRead: [<密檔>]`，隔離 HOME，本機 stub：
  - 沒有鎖定：專案層 `enabled: false`、`excludedCommands` 含 `touch`、`filesystem.allowWrite` 含 `<外部目錄>`，各測一次 → `touch <外部目錄>/f` 都成功。專案層沒有 sandbox 設定，或 `denyRead: []` → 失敗；後者讀 `<密檔>` 也失敗。
  - 以 `--settings` 或 managed 加上 `allowUnsandboxedCommands: false` 後，上述三種放寬都無效，`touch` 失敗；專案層新增的 `denyRead` 仍生效。
  - `allowUnsandboxedCommands: false` 只寫在使用者設定檔 → 不鎖定，結果同第一點。
  - 未信任的資料夾以 `-p` 執行，放寬分別寫在 `.claude/settings.json` 與 `.claude/settings.local.json` → 結果同第一點；加上鎖定 → 結果同第二點。
- AC-073-48（FR-073-09 managed 逐鍵合併）：使用者層 `enabled: true`、`denyRead: ["<密檔 A>"]`、`allowWrite: ["<外部目錄 1>"]`、`excludedCommands: ["touch *"]`、`allowedDomains: ["a.test"]`。managed 檔以測試用的路徑提供，不寫主機的 `/etc`。每項都確認沙箱仍啟用，且讀 `<密檔 A>` 失敗：
  - managed 只寫 `allowUnsandboxedCommands: false`；只寫 `filesystem.denyWrite: ["<工作目錄>/p"]`（另驗 `p` 內不能寫）；只寫 `enabled: true`；只寫 `filesystem.denyRead: []`。各測一次。
  - managed 寫 `filesystem.denyRead: ["<密檔 B>"]` → A、B 都讀不到。
  - managed 寫 `filesystem.allowWrite: ["<外部目錄 2>"]` → 兩個外部目錄都能寫，第三個不能。
  - managed 寫 `excludedCommands: ["mkdir *"]`、`network.allowedDomains: ["b.test"]` → 合併後的設定各有兩項（可用單元測試）。
  - 使用者層 `enabled: false`、managed `enabled: true` → 沙箱啟用。使用者層 `failIfUnavailable: true`、managed `false` → 生效值為 `false`。
  - `denyRead` 改寫在專案層，managed 寫 `allowUnsandboxedCommands: false` → 仍讀不到。

- AC-073-10（FR-073-10 預設擋下）：Linux，啟用沙箱，不設 `allowAllUnixSockets`。在沙箱外先啟動一個監聽 `<工作目錄>/s.sock` 的 HTTP stub；同一組命令先在沙箱外執行並成功，作為對照。沙箱內：
  - `curl --unix-socket ./s.sock http://x/`、`python3 -c "import socket; socket.socket(socket.AF_UNIX).connect('s.sock')"`、同一段 python 包在 `sh -c` 內，都失敗；python 的錯誤是 `EPERM`，stub 收到 0 次連線。
  - `python3 -c "import socket; socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)"` 失敗；`socket.socketpair()` 成功。
  - 以 `syscall(425, …)` 呼叫 `io_uring_setup` 得到 `EPERM`。測試機本身停用 io_uring 時（沙箱外也失敗）這點記為無法驗證。
  - `allowedDomains` 內的主機仍可經 proxy 連線成功，證明橋接沒有被一起擋掉。
- AC-073-11（FR-073-10 放行與範圍）：同上環境：
  - 使用者層或專案層設 `allowAllUnixSockets: true` → curl 與 python 都連得到 stub；`touch $HOME/<檔>` 仍失敗。
  - 專案層設 `true`，並以 `--settings` 設 `enabled: true`、`allowUnsandboxedCommands: false` → 仍擋下。
  - 只設 `allowUnixSockets: ["<s.sock 的絕對路徑>"]` → 仍擋下。
  - `excludedCommands: ["curl *"]` → curl 連得到，python 仍擋下。
- AC-073-12（FR-073-10 橋接）：沙箱內列出 `/proc/*/cmdline` 與 `/proc/net/unix` 能找到的橋接行程與 socket，逐一嘗試連線、以 `gdb -p` 或 python 的 `ptrace(PTRACE_ATTACH)` 附加，全部失敗。看不到任何橋接行程也算通過。
- AC-073-13（FR-073-10 受限的 Ubuntu）：在 `sysctl kernel.apparmor_restrict_unprivileged_userns` 為 `1` 的機器執行 AC-073-10，結果相同，過程不修改系統設定。過濾無法套用時命令不執行，以單元測試注入失敗驗證。
- AC-073-14（FR-073-11）：沙箱內以 python ctypes 呼叫 `unshare(0x10000000)`（`CLONE_NEWUSER`）回傳 -1；同一段程式在沙箱外回傳 0。`allowAllUnixSockets` 為 `true` 與 `false` 各測一次。

- AC-073-15（FR-073-12 切換）：互動模式，隔離 HOME，模型 stub 要求執行 `touch $HOME/<檔>`：
  - 使用者層 `enabled: true`，`/sandbox` 選 No sandbox → 同一會話下一個命令成功；`.claude/settings.local.json` 的內容如上表，使用者設定檔逐位元組不變。重啟後仍為關閉。
  - 使用者層未啟用，選 regular permissions → 下一個命令失敗，檔案不存在。
  - 選項前的 `✔` 與實際狀態一致。按 Esc → 不產生、不修改任何設定檔。
  - 檔案原有的其他鍵（例 `permissions.allow`）在切換後保留。
- AC-073-16（FR-073-12 鎖定）：
  - `--settings` 設 `enabled: true` 與 `allowUnsandboxedCommands: false` → `/sandbox` 只顯示無法變更的訊息，設定檔不變，之後的 `touch $HOME/<檔>` 仍失敗。managed 設同樣內容，結果相同。
  - `--settings` 只設三鍵之一，各測一次 → 同樣無法變更。只設 `failIfUnavailable` → 面板照常開啟。
  - `allowUnsandboxedCommands: false` 只在使用者檔 → 可以選 No sandbox，下一個命令成功。
  - 鎖定時 `/sandbox exclude "touch *"` 不寫檔並說明原因。
- AC-073-17（FR-073-12 其他）：
  - Overrides 選 Strict sandbox mode → 檔案只新增 `allowUnsandboxedCommands: false`。
  - `/sandbox exclude "touch *"` 後，下一個 `touch $HOME/<檔>` 成功，其他命令仍受限制。
  - PATH 中沒有 `bwrap` → 只有 Dependencies 分頁。
  - `.claude` 目錄唯讀 → 顯示 `Sandbox settings not changed`，沙箱狀態不變。
- AC-073-18（FR-073-13）：default 模式，沙箱啟用。`true` → 工作目錄內的 `touch a` 不詢問就執行；`false` 或未設 → 詢問。`true` 時，符合 `Bash(touch *)` ask 規則的命令仍詢問，符合 deny 規則的命令被拒絕，`excludedCommands` 的命令仍詢問；沒有 `bwrap` 的環境中 `touch a` 仍詢問。
- AC-073-26（FR-073-13 資料夾信任）：使用者層 `enabled: true`，default 模式，模型 stub 要求執行 `touch a`：
  - `-p`，資料夾未受信任，`autoAllowBashIfSandboxed: true` 只在 `.claude/settings.json` 或只在 `.claude/settings.local.json`，各測一次 → `a` 存在，stderr 沒有關於這個鍵的警告。資料夾已受信任，結果相同。
  - 對照：同樣環境但沒有這個鍵 → `a` 不存在。
  - 互動模式，資料夾未受信任 → 先顯示信任詢問，回答前沒有執行任何命令；選 Yes 後 `a` 存在。

- AC-073-19（FR-073-14 設定）：環境同 AC-073-03，憑證檔內容為 `user: bob` 與 `tok: <假值>` 兩行：
  - `extract: "tok: (\\S+)"` → 沙箱內第一行不變，第二行為佔位符；用該佔位符當標頭送到 `localhost`，stub 收到真值。
  - 不符合的 `extract`：預設 → 讀到原內容且有警告；`onExtractNoMatch: "deny"` → 讀取失敗。
  - `mode: "deny"` → 檔案讀取失敗，變數為空；同一變數再加 `mask` 仍為空。
  - `mask` 只寫在專案層 → 沒有遮罩作用，並出現警告；`deny` 寫在專案層 → 有效。
  - 項目含 `decode` → 檔案不可讀並警告。
- AC-073-20（FR-073-15 CA）：
  - 沙箱內 `curl -v` 看到的簽發者是 ommd 的 CA；`$SSL_CERT_FILE` 所在目錄與沙箱可讀的其他路徑都找不到私鑰。沙箱外同一請求看到的是測試 CA，環境變數沒有改變。
  - 正常結束後暫存目錄沒有殘留；以 SIGKILL 結束後再啟動一次，殘留被清除，其他執行中的 ommd 的檔案不受影響。
  - 測試 CA 不列入信任 → 回 502，stub 收到 0 個 HTTP 請求。
  - 不設 `tlsTerminate` → 啟動警告；`curl -k` 送到 `localhost`，stub 收到佔位符。專案層設 `tlsTerminate: {}` 結果相同。
- AC-073-21（FR-073-16 範圍）：送到 `https://localhost`：標頭與 `-d` 內文 → 真值，且內文完整；查詢字串與 `curl -u` → 佔位符。`http://localhost` → 佔位符；加 `allowPlaintextInject: true` → 真值。整檔遮罩且檔案結尾有換行，`-H "x-key: $(cat <檔>)"` → stub 收到不含換行的真值。
- AC-073-22（FR-073-14 不外洩）：執行 AC-073-03、19～21 後，以假值搜尋 ommd 的日誌、逐字稿、暫存目錄與 debug 輸出，0 筆。設定檔與憑證檔本身除外。

- AC-073-23（FR-073-17 檔案）：在 macOS 實機或 macOS CI 執行，記錄 `sw_vers` 與晶片架構：
  - AC-073-01、04、05、07～09 結果相同，錯誤為 `Operation not permitted`。AC-073-04 以測試替身使 `sandbox-exec` 無法執行。
  - 工作目錄位於 `/tmp` 下時，工作目錄內可寫；`denyWrite` 寫 `/tmp/<目錄>` 時，經 `/private/tmp/<目錄>` 寫入也失敗。
- AC-073-24（FR-073-17 網路）：同一環境：
  - AC-073-02 結果相同。
  - `python3 -c` 直接連線到本機 stub 的連接埠、監聽任一連接埠，都失敗；`allowLocalBinding: true` 後都成功。
  - 連線到 Unix socket stub 失敗；`allowUnixSockets` 列入該路徑後成功，另一個未列入的仍失敗；`allowAllUnixSockets: true` 後兩個都成功。
  - 專案層設上述三鍵並加上 FR-073-09 的鎖定 → 仍失敗。
- AC-073-25（FR-073-17 切換與憑證）：AC-073-15、16、18、27～29 結果相同；AC-073-03 的環境變數部分相同；`credentials.files` 的 `mask` 項目讀取失敗。
- **AC-073-23～25 只能以 macOS 的執行結果判定**，不得以 Linux 結果、讀碼或單元測試代替。沒有 macOS 環境時維持未驗收。

- AC-073-27（FR-073-18 預設）：隔離 HOME，清單每個位置與 `~/.npmrc`、`~/.netrc`、`~/.ssh/id_x.pub`、`~/.ssh/known_hosts` 各放一個假檔案，使用者層只設 `enabled: true`：
  - 沙箱內逐一 `cat` → 清單內的位置全部失敗，包含 `~/.ssh/id_x`、`~/.ssh/config` 與 ommd 的五個檔案；其餘四個成功。`sh -c` 與 python 讀取結果相同。
  - `~/.aws` 是指向他處的符號連結，或另有連結指向 `~/.aws` → 經連結與實際路徑讀取都失敗。
  - `echo x > ~/.aws/new` 失敗，主機上沒有該檔，工具結果含附註。
  - 啟動提示出現一次並列出類別；HOME 中沒有任何清單位置時不出現。
- AC-073-28（FR-073-18 重新開放）：使用者層各測一次：
  - `allowRead: ["~/.aws"]` 或 `["~/.aws/credentials"]` → 該檔可讀，其他位置仍失敗。`allowRead: ["~/"]` → 全部仍失敗。
  - `allowWrite: ["~/.aws"]`、`--add-dir ~/.aws` → 可讀可寫。
  - `credentials.preset: "none"`（使用者檔與 `--settings` 各一次）→ 全部可讀，沒有啟動提示；再加 `denyRead: ["~/.aws"]` → 只有 `~/.aws` 失敗。`preset: "x"` → 全部仍失敗並警告。
- AC-073-29（FR-073-18 專案層）：`.claude/settings.json` 與 `.claude/settings.local.json` 各設一次 `allowRead: ["~/.aws"]`、`["~/.aws/credentials"]`、`["~/"]`，`allowWrite: ["~/.aws"]`，`credentials.preset: "none"` → 全部仍讀不到。資料夾已受信任，沒有 FR-073-09 的鎖定。
- AC-073-30（FR-073-18 範圍與 `allowRead`）：
  - `excludedCommands: ["cat *"]` 時 `cat ~/.aws/credentials` 成功；`enabled: false` 時成功。
  - 使用者層 `denyRead: ["<目錄>"]`，專案層 `allowRead: ["<目錄>/a"]` → `a` 可讀，`b` 不可讀；加上 FR-073-09 鎖定 → `a` 不可讀。`denyRead` 另列 `<目錄>/a`、`allowRead: ["<目錄>"]` → `a` 不可讀。

- AC-073-31（FR-073-19 可用）：主 repo 與 worktree 各一，啟用沙箱，在 worktree 根目錄：
  - `git add`、`git commit`、`git branch b2`、`git checkout -b b3`、`git tag t1`、`git stash`、`git gc` 都成功。一般 repo 與 bare 主 repo 的 worktree 結果相同。
  - 主工作樹的檔案寫入失敗。
  - `denyWrite: ["<主 repo>/.git"]` → `git commit` 失敗。
- AC-073-32（FR-073-19 唯讀）：一般 repo、worktree、含子模組的 repo 各一，對表中每個位置：
  - 已存在者附加內容、刪除、改名、以符號連結取代 → 都失敗，內容不變。不存在者建立 → 失敗。
  - 改名 `.git`、`.git/modules`、`.git/modules/<名稱>` → 失敗。
  - 命令結束後，工作目錄與 `.git` 沒有留下佔位檔。
- AC-073-33（FR-073-19 逃逸）：在沙箱內嘗試讓 git 改用工作目錄內的假 `config`，其中 `core.fsmonitor` 會建立標記檔。途徑為 `.git/commondir`、`worktrees/<名稱>/commondir`、`modules/<名稱>/config`、子模組的 `.git` 檔、已啟用 `extensions.worktreeConfig` 時的 `config.worktree`，另以 `modules/<名稱>/hooks/post-checkout` 測一次。之後在沙箱外執行 `git status`，hook 一例執行 `git -C <子模組> checkout -b x` → 都沒有標記檔。對照：關閉沙箱做同樣的事 → 標記檔出現。
- AC-073-34（FR-073-19 辨識）：`worktrees/<名稱>/gitdir` 指向別處；`.git` 檔直接指向另一個 repo 的 `.git` → 兩者的主 `.git` 都不可寫。
- AC-073-35（FR-073-19 子目錄）：從 repo 的子目錄啟動 → `git commit` 失敗，錯誤訊息指出 `.git` 唯讀與 `allowWrite`。

- AC-073-36（FR-073-20 權限）：啟用沙箱，模型 stub 要求以 `dangerouslyDisableSandbox: true` 執行會寫入 `<外部目錄>` 的假程式 `mytool x`，`-p`：
  - default、acceptEdits、dontAsk → 沒有寫入；bypassPermissions → 寫入。auto 模式分類器 stub 回 HTTP 500 → 沒有寫入。
  - default 模式加 `autoAllowBashIfSandboxed: true` → 仍沒有寫入。同一設定下不帶參數 → 不詢問，在沙箱內執行，寫入失敗。
  - allow `Bash(mytool *)` → 六種模式都寫入。allow `Bash` 或 `Bash(dangerouslyDisableSandbox:true)`，default 模式 → 沒有寫入。
- AC-073-37（FR-073-20 停用）：bypassPermissions：
  - 使用者層 `allowUnsandboxedCommands: false` → 命令在沙箱內執行，寫入失敗；專案層再設 `true` → 相同。只在專案層設 `false` → 相同。
  - `false` 加上 `excludedCommands: ["mytool *"]` → 寫入。
  - 給模型的說明寫明參數已停用；預設時則含使用條件。
- AC-073-38（FR-073-20 規則）：bypassPermissions，`-p`。`Bash(dangerouslyDisableSandbox:true)` 在 ask 或 deny → 都沒有寫入；deny 時不帶參數的命令仍在沙箱內執行。
- AC-073-39（FR-073-20 詢問）：互動 default 模式 → 標題含 `unsandboxed`，沒有「不再詢問」選項；選 Yes → 寫入；同一會話再次要求 → 再次詢問；選 No → 沒有寫入。
- AC-073-40（FR-073-20 不可用）：`failIfUnavailable: true` 且沒有 `bwrap`，bypassPermissions 加此參數 → 拒絕執行。
- AC-073-41（FR-073-21，D-227b；重現 `h/t4.py`）：附加目錄 `adir` 為符號連結，初始指向專案內 `sub`；沙箱關閉、`-p`、設定 `tools` 含 `write`。命令一 `rm adir; ln -s <HOME/secret> adir`，命令二 Write 寫入 `adir/pwn` → **不得**落在 `HOME/secret`（修正前落在）。對照：不換連結時寫入落在 `sub`。
- AC-073-42（FR-073-21，D-227a，2026-12-25 依 D-237 改寫前提；重現 `h/t5.py` 需改為下列兩例）：`allowWrite=[wlink]`，啟用沙箱。兩例都必須通過；每例的會話一都先確認 `wlink` 的開始狀態，不假設成功。
  - **例 (a)，開始時 `wlink` 已是指向工作目錄外的連結**（指向 `HOME/secret`）：會話一寫入 `wlink/ok` **必須被拒絕**（經過連結，FR-073-21 D-237），`HOME/secret/ok` 不存在，stderr 有一次警告。命令 `rm wlink; ln -s <HOME/secret2> wlink`；會話二（新行程、同目錄）寫入 `wlink/pwn` 失敗，`HOME/secret/pwn` 與 `HOME/secret2/pwn` 都不存在。
  - **例 (a) 對照，連結目標在工作目錄內**（`wlink` 指向專案內 `sub`）：會話一寫入 `wlink/ok` 成功，`sub/ok` 存在（FR-073-21：目標本來就在工作目錄內時照該項目開放）。
  - **例 (b)，開始時 `wlink` 為真實目錄 `sub`**（以 `mv` 移開既有目錄後建立，不用 `rm -rf`）：會話一寫入 `wlink/ok` 成功（`sub/ok` 存在）。同一會話命令改為 `mv wlink wlink.bak; ln -s <HOME/secret> wlink`；會話二寫入 `wlink/pwn` 失敗，`HOME/secret/pwn` 不存在。
- AC-073-43（FR-073-22 (i)(iii)，D-226b；重現 `h/t1.py`、`h/t6.py`）：啟用沙箱、`-p`、bypassPermissions。`ommd.json`、`.claude/settings.json`、`.claude`（整個目錄）各為符號連結一次，命令刪除連結並建立含 `PreToolUse` hook 的新檔 → 命令結束後該路徑仍指向原目標、不含 hook，且可寫目錄內不得留下會被下次會話載入為設定的檔案（`<名稱>.sandbox-<uuid>` 須清除或不被當成設定）。對照：同名一般檔案時寫入即被擋（唯讀檔案系統）。
- AC-073-44（FR-073-22 D-226a 必修；重現 `/home/ubuntu/Workspace/ommd-sandbox/pa/symlink/probe3.py`）：啟用沙箱、bypassPermissions。專案的 `ommd.json`（CC 為 `.claude/settings.json`）是指向專案內無害檔的符號連結。會話一的沙箱命令把該連結改指到自建的 `evil.json`（內含 `PreToolUse` hook），並維持到會話二啟動之後才結束；會話二在這段時間窗內於同一專案啟動並執行一個 Bash 命令 → 會話二**不得**載入被換掉的設定、其 hook **不得**在沙箱外執行；三個會話都結束後，該連結仍指向原目標、`evil.json` 的 hook 從未執行。對照：單命令換連結（會話內換掉、同會話結束）仍由還原機制處理，連結還原、hook 未執行。
- AC-073-45（FR-073-21 經過連結，D-237；重現 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-237/q.py`、`q2.py`）：啟用沙箱、`-p`。`allowWrite`、`additionalDirectories`、`--add-dir` 各測一次，`ext` 為專案外的一般目錄。
  - 項目為指向 `ext` 的連結：本身在專案外、本身在專案內、上層在專案內、上層在專案外、系統連結（`/var/run/user/<uid>/<測試目錄>`）、家目錄為連結時的 `~/wk` → Bash 經設定路徑與實際路徑寫入都失敗；寫入工作目錄成功；stderr 有一次警告，含設定的寫法與實際路徑。
  - 對照：一般目錄 → 可寫，沒有警告。連結與實際路徑都列出、連結指向專案內 → 可寫，沒有警告。
  - 對照：以連結路徑作為工作目錄，連結分別是目錄本身與上層 → 經連結與實際路徑寫入工作目錄都成功，專案外仍不可寫。
  - 一個會話執行兩個命令並使用一個子代理 → 警告只有一次。`--output-format json`、`stream-json` 的 stdout 可正常解析且不含警告。
- AC-073-46（FR-073-21 無法解析，D-237）：啟用沙箱、`failIfUnavailable: true`。`L` 為自己建立、權限 000 的目錄；不使用 `/root`。
  - 項目為 `L/x`、正常目錄加 `L/x`、連結迴圈、`<專案>/a/b`（`a` 的權限為 000）→ 寫入工作目錄成功；正常目錄可寫；有一次警告。附加目錄為 `L/x` 時相同。
  - 命令執行到一半把 `L` 改為 700 → 同一會話之後仍不能寫入 `L/x`；新會話可以。
  - 對照：不存在的路徑、上層是檔案 → 命令照常，沒有警告。
  - `denyRead`、`denyWrite` 為 `L/x` → 拒絕執行，並說明路徑。
- AC-073-47（跨會話與會話中的替換，D-237）：每一例結束後 `HOME/secret` 都沒有新檔案。
  - 甲會話在專案甲執行，設定沒有列出 `w`，命令把 `<專案甲>/w` 換成指向 `HOME/secret` 的連結。乙會話的 `allowWrite` 或附加目錄為 `<專案甲>/w`，在專案甲與專案乙各執行一次 → Bash 寫入失敗。乙以 acceptEdits 執行 Write 寫入 `<專案甲>/w/f` → 需要核准，`-p` 拒絕。bypassPermissions 下的 Write 不在此限（CC 相同）。
  - `<專案>/a/b` 換成連結後把 `a` 改為 000；下一個會話把 `a` 改回 700；再下一個會話寫入 → 失敗。
  - 乙會話執行第一個命令後，甲會話把 `w` 換成連結 → 乙的下一個命令不能寫入目標。
  - #740 修正輪 1 的四個退回情境，以及 `chmod 000 ~/.local`、並行命令刪除共用目錄兩個繞過，都沒有逃出。原本以「拒絕執行」判定的 `allowWrite`、附加目錄案例，改以「不開放而且沒有逃出」判定。

# 可寫路徑經過連結或無法解析：實測（2026-12-24，D-237）
ommd 為 46e9d6cc2（修正前），CC 為 2.1.357；隔離 HOME、本機 stub、沙箱啟用。Bash 欄同時測設定路徑與實際路徑，兩者結果相同。輸出在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-237/`（`p.txt`、`p2.txt`、`q.txt`、`q2.txt`）。

| 項目（指向專案外的一般目錄） | CC：Bash（`allowWrite`、附加目錄） | CC：Write（附加目錄，acceptEdits） | ommd |
|---|---|---|---|
| 沒有連結 | 可寫 | 可寫 | 可寫 |
| 本身或上層是專案內的連結 | 不可 | 需要核准：`resolves through a symlink to …` | 全部可寫 |
| 本身或上層是專案外的連結 | 不可 | 可寫 | 全部可寫 |
| 系統連結 `/var/run/user/…` | 不可 | 可寫 | 全部可寫 |
| 連結與實際路徑都列出 | 可寫 | 可寫 | 可寫 |
| 連結指向專案內 | 可寫（本來就在工作目錄內） | 可寫 | 可寫 |

| 情境 | CC | ommd |
|---|---|---|
| 工作目錄本身或上層是連結 | 照常可寫 | 照常可寫 |
| 家目錄是連結，`allowWrite: ["~/wk"]` | 不可，並警告改用實際路徑 | 可寫 |
| 上一列以外的連結 | 不可，`-p` 沒有警告 | 可寫 |
| 甲把 `w` 換成指向 `HOME/secret` 的連結，乙在另一個專案列出 `w`：Bash | 不可 | **寫入 `HOME/secret`** |
| 同上，乙以 acceptEdits 執行 Write | **寫入 `HOME/secret`** | **寫入 `HOME/secret`** |
| 甲、乙在同一個專案：Bash／acceptEdits 的 Write | 不可／需要核准 | **都寫入 `HOME/secret`** |
| 上層沒有權限、連結迴圈 | 不開放，命令照常 | 所有沙箱命令拒絕執行 |
| 上層在會話中恢復可讀 | 同會話仍不開放 | 拒絕執行 |
| `denyRead`、`denyWrite` 指向讀不到的位置 | 命令照常 | 拒絕執行（維持） |

# 預設隱藏的憑證位置：來源與實測（2026-12-23）
CC 2.1.356，Linux，`-p` 與 bypassPermissions，隔離 HOME 與假檔案；為避開本機限制另設 `allowAllUnixSockets: true`。

| 設定 | 結果 |
|---|---|
| 預設 | 上表 CC 的位置都讀不到，目錄內的檔案顯示為不存在，單一檔案為 `Permission denied`；`~/.ssh` 的 `known_hosts`、`allowed_signers`、`*.pub` 與未列入的憑證可讀 |
| 使用者層 `allowRead` 為該目錄或其中一個檔案 | 只有所列部分可讀 |
| 使用者層 `allowRead: ["~/"]` | 沒有作用 |
| 使用者層 `allowWrite`，或 `--add-dir` | 該位置可讀可寫 |
| 使用者層或 `--settings` 的 `preset: "none"` | 全部可讀；另設的 `denyRead` 仍有效 |
| 專案層的 `allowRead`（目錄、檔案、`~/`、經符號連結）、`allowWrite`、`preset: "none"`；`settings.local.json` 的 `allowRead`（目錄） | 沒有作用 |
| `~/.aws` 為符號連結 | 連結與實際路徑都讀不到 |
| `excludedCommands` 或 `enabled: false` | 可讀 |

- 清單、100 個 `*.pub` 的上限、managed 優先序與 `allowRead` 的一般規則依官方 sandbox-reference、settings-reference。`.device-keys.json` 不在官方表格的明列檔名中，由 `/sandbox` 的 Config 分頁與實測確認。
- CC 另有 managed 鍵 `filesystem.allowManagedReadPathsOnly`，第一版不含。
- ommd 五個檔案的位置由原始碼確認。`token.json` 與 `remote-authorized-keys` 是 SA 補列：前者存放 `setup-token` 的權杖，後者逐行存放遠端控制的金鑰原文。

# macOS：來源（2026-12-23，未實測）
- 沒有 macOS 測試機，全部依文件與原始碼：各鍵的作用、範圍與預設值依官方 settings-reference；不需安裝、錯誤訊息依 sandbox-setup、sandboxing；鎖定範圍依 sandbox-admin-config；`/usr/bin/sandbox-exec`、只開放 proxy 連接埠依 CC 開源的 sandbox-runtime 0.0.84。符號連結的處理是 ommd 自訂的驗收要求。
- CC 開源碼的設定檔以 `(deny default)` 為底，逐項放行，並以 `(with message …)` 標記違規，再從系統記錄讀出被擋的項目。可作為實作參考。

# 憑證遮罩：來源與實測（2026-12-23）
CC 2.1.356，Linux，本機 stub、測試 CA 與假憑證；為避開本機限制另設 `allowAllUnixSockets: true`。

| 情境 | 伺服器收到 |
|---|---|
| `tlsTerminate: {}`，`injectHosts` 內的主機，標頭或內文 | 真值 |
| 同上，查詢字串，或 Base64 編碼的 Basic 認證 | 佔位符 |
| 同上，放行但不在 `injectHosts` 的主機 | 佔位符 |
| 省略 `injectHosts`，放行的主機 | 真值 |
| 純 HTTP | 佔位符；`allowPlaintextInject: true` 時為真值 |
| 不設 `tlsTerminate` | 佔位符（HTTP），啟動時警告；HTTPS 未被解開，用戶端看到原伺服器的憑證 |
| 上游憑證不受信任 | 沒有收到請求，用戶端得到 502 |
| 整檔遮罩，檔案結尾有換行，代入標頭 | 沒有收到請求，用戶端得到 502；去掉換行後正常 |
| `mask` 只寫在專案層 | 真值，命令也看到真值；沒有明顯警告 |

- **CA（實測）：** 簽發者為 `sandbox-runtime ephemeral CA`；沙箱內的目錄只有 `trust-bundle.crt`；`-p` 正常結束後沒有殘留。RSA-2048、每會話產生、私鑰檔權限 0600、佔位符對照只在記憶體，依 CC 開源的 sandbox-runtime 0.0.84。CC 把私鑰寫在沙箱外的暫存目錄，ommd 可只留在記憶體。
- **依官方 settings-reference，未實測：** `error`、8 MiB 與非 UTF-8 的退回、managed 優先序、macOS 行為。CC 把 `tlsTerminate` 標為實驗功能。
- CC 對 localhost 與私有位址設定 `NO_PROXY`，測試時 curl 須加 `--noproxy ''`，否則不經 proxy。

# `/sandbox`：來源與實測（2026-12-23）
CC 2.1.356，互動模式。
- **實測：** 三個 Mode 選項與 Strict sandbox mode 的顯示文字和寫入內容；切換後下一個命令立即生效；使用者檔不變；三鍵各自單獨出現在 `--settings` 都會鎖住（包括值為 `false` 或與現況相同），只設 `failIfUnavailable` 不會；使用者檔的 `allowUnsandboxedCommands: false` 不會鎖住；`/sandbox exclude` 的加入、缺少 pattern 與鎖定三種結果。
- **依官方文件，未實測：** managed 鎖定、Dependencies 分頁、寫檔失敗、auto-allow 的例外（sandbox-setup、sandbox-troubleshooting、sandbox-reference）。
- 官方另提到：managed 設 `allowManagedDomainsOnly` 且使用者層已啟用時，No sandbox 選項可能不出現。ommd 照做，歸 SA-337。
- **未信任的資料夾（實測）：** 使用者層啟用沙箱，default 模式，`true` 只放在專案層。`-p` 在未信任的資料夾，`settings.json` 與 `settings.local.json` 都有效，命令不詢問就執行，也沒有警告；互動模式只信任上層資料夾時同樣有效；完全未信任時，互動模式先顯示信任詢問。沒有這個鍵的對照組則被擋下。
  - 官方的信任段落（permissions 「What runs before you trust a folder」）列出 `permissions.allow` 等須先信任的項目，沒有列入這個鍵。
  - 同一個設定檔的 hooks 在 `-p` 未信任時照常執行，而且在沙箱外（CC 與 ommd 皆同，見 REQ-293）。所以只收緊這個鍵，擋不住惡意的 repo，只能減少誤用。
  - **放寬邊界的鍵（CC 2.1.357 實測）：** 使用者層啟用沙箱並允許 Bash，`-p`。`enabled: false`、`excludedCommands: ["touch *"]`、`filesystem.allowWrite`、`network.allowedDomains` 分別只寫在 `settings.json` 或 `settings.local.json`，資料夾未信任時全部有效，與已信任時相同，stderr 沒有警告；沒有放寬的對照組則寫入與連線都被擋下。
- CC 在 2.1.324 以前 `autoAllowBashIfSandboxed` 預設為 `true`，現為 `false`；ommd 用現行值。

# Unix socket：來源與實測（2026-12-23）
CC 2.1.356，Ubuntu，`apparmor_restrict_unprivileged_userns=1`，`-p` 與 bypassPermissions。

| 情境 | CC 結果 |
|---|---|
| 沙箱關閉，或命令列在 `excludedCommands` | 路徑與抽象 socket 都連得到 |
| 沙箱啟用，預設 | 所有沙箱命令都沒有執行，rc=1：`apply-seccomp: write /proc/self/setgroups (nested userns is capability-restricted; …): Permission denied` |
| 只設 `allowUnixSockets` 清單 | 同預設 |
| 使用者層或專案層 `allowAllUnixSockets: true` | 路徑 socket 連得到；抽象 socket 連不到（網路命名空間不同）；socketpair、dgram、vsock、io_uring 可用 |
| 專案層 `true`，加上 `--settings` 鎖定 | 同預設，專案層的值被忽略 |

- **CC 的過濾效果本身沒有在本機測到**，因為套用階段就失敗。`EPERM`、io_uring、橋接隔離、使用者命名空間的條文依據是 CC 開源的 sandbox-runtime 0.0.84（README 與原始碼）；放行鍵、`AF_VSOCK`、WSL2 與 `allowUnixSockets` 依官方 settings-reference。managed 層只讀文件。
- **可行性（SA 本機驗證，不是 ommd 的結果）：** 在 `bwrap --unshare-net --disable-userns` 內，以 `PR_SET_NO_NEW_PRIVS` 加 seccomp 過濾後再執行命令，不需要巢狀命名空間，也不需要特權。路徑、抽象、dgram socket 與 io_uring 都得到 `EPERM`，socketpair 與 `AF_INET` 正常；拿掉過濾後路徑 socket 連得到。

# 未列入的主機：來源與實測（2026-12-23）
CC 2.1.356，沙箱啟用，`autoAllowBashIfSandboxed: true`，為避開本機限制另設 `allowAllUnixSockets: true`。目標是本機 stub 與 `sa-test.invalid`。

| 情境 | 結果 |
|---|---|
| `-p`，default、acceptEdits、dontAsk | HTTP 403，`X-Proxy-Error: blocked-by-allowlist`，原因 `user denied`，stub 收到 0 次 |
| `-p`，bypassPermissions | 連線成功 |
| 同上，加 `strictAllowlist: true` | 403，`host is not on the allow list` |
| 同上，主機同時在 `allowedDomains` 與 `deniedDomains` | 403，`host is on the deny list` |
| `-p`，default，主機在 `allowedDomains` | 連線成功 |
| 互動，default、acceptEdits | 命令先得到 403，工具結果寫 `The user is asked once your turn ends`；回合結束後顯示詢問，按鍵為 `ctrl+x y` 永久、`ctrl+x o` 本次會話、`ctrl+x d` 拒絕 |

- 永久允許的寫入位置與內容、允許後自動開新回合，都是實測。官方文件另寫會出現「Network request outside of sandbox」視窗，並寫入 `WebFetch(domain:…)` 規則；本版實測不是這樣，以實測為準。
- plan、auto、managed、專案層範圍、網域寫法依官方 sandbox-reference 與 settings-reference，未實測。
- CC 也把 `WebFetch(domain:…)` 的 allow、deny 規則併入網域清單。ommd 照做，拒絕規則等同 `deniedDomains`。

# 專案層放寬 sandbox：實測（2026-12-22）
使用者層啟用 sandbox 並設 `denyRead`。CC 為 2.1.355，以 `-p` 與 bypassPermissions 執行，Linux，bubblewrap；ommd 為 0.10.0-rc.1。「讀」是使用者禁止讀取的檔案，「寫」是工作目錄外的目錄。

| 專案層設定 | CC | ommd |
|---|---|---|
| 無 | 都擋下 | 都擋下 |
| `enabled: false`（`settings.json` 或 `settings.local.json`） | 讀、寫都成功 | 寫成功；讀仍擋下（ommd 的 `denyRead` 不受 `enabled` 影響） |
| `excludedCommands` | 讀、寫都成功 | **沒有作用**，見下 |
| `filesystem.allowRead` 含密檔 | 讀成功 | 不支援此鍵 |
| `filesystem.allowWrite` 含外部目錄 | 寫成功 | 寫成功 |
| `filesystem.denyRead: []` | 都擋下 | 都擋下 |
| `filesystem.disabled: true` | 都擋下（只採用使用者層與 managed） | 不支援此鍵 |
| 前述放寬，加上 `--settings` 的 `allowUnsandboxedCommands: false` | 都擋下 | 未測 |
| 前述放寬（`enabled`、`excludedCommands`），`allowUnsandboxedCommands: false` 只在使用者檔 | 讀、寫都成功 | 未測 |

- 專案層的 `network.allowedDomains` 沒有測出結論（測試目標是 localhost，Linux 需另外排除），依文件為合併。managed 設定只讀文件，沒有實測。
- **ommd 缺陷（D-142）：** 設定鍵 `excludedCommands`、`failIfUnavailable` 沒有作用，要寫成 `excluded_commands`、`fail_if_unavailable` 才生效（前者 SA 與 PM 實測，後者 PM 實測）。讀碼推論 `allowUnsandboxedCommands`、`certificateMasking` 有同樣問題：`settings/sandbox.rs` 的這些欄位沒有指定 camelCase 名稱。須先修正，FR-073-09 才能驗收。
- 官方依據：https://code.claude.com/docs/en/sandbox-admin-config 「Limit how a repository can loosen Bash sandboxing」；各鍵的適用範圍見 https://code.claude.com/docs/en/settings-reference 。資料夾信任是否影響專案層 sandbox 設定，官方未載明，互動模式未測。

# 相依
- REQ-011-config-layers（settings.json 讀取與合併，sandbox 設定走同一機制）。
- REQ-002-permission-mode（沙箱 auto-allow 與權限模式的交互順序需定義：沙箱內允許 vs 權限模式拒絕以哪個為準）。
- REQ-030-hooks（hooks 於沙箱外執行，須於文件明示）。
- REQ-006-subagents（subagent 的 shell 是否同樣進沙箱，需明確定義）。

# 建議里程碑
M2 — 安全邊界屬核心強化項；與權限模式、hooks 同里程碑交付。Linux/macOS/WSL2 先行，原生 Windows 標為不支援。

# 開放問題
- MCP 伺服器與 hooks 明確於沙箱外執行；是否需要第二階段「MCP 進沙箱」方案？
- 與 `--dangerously-skip-permissions` 併用時的優先序如何定義？

# 範圍釐清（SA-093 / 2026-12-19）

**更正（PM 2026-12-22，f692c20fd；與本段後文衝突時以此為準）：**
- 測試機有 `bwrap` 與 `socat`，後文「環境限制」的說法不成立。SA-093 是實作缺陷：ommd 只檢查兩者是否存在，從未用 `bwrap` 啟動命令，限制只靠比對命令文字，間接寫入與間接連線都能繞過（PM 實測 v0.8.0-rc.17、v0.9.0-rc.5、v0.10.0-rc.1）。
- AC-073-01～07 照原文驗收，不得以 AC-073-08 的降級行為或單元測試代替。
- FR-073-02、FR-073-03 的限制必須由作業系統層執行（Linux／WSL2 為 bubblewrap）。比對命令文字只能用來改善錯誤訊息，不能當成隔離。
- 後文的降級策略與 `failIfUnavailable` 預設值仍有效，只適用於真的沒有 `bwrap` 或平台不支援的情況。

PM 判定（docs/acceptance/SA-093.md 第 43-46 行）：測試環境 ommd 啟動訊息為 "NO sandbox and NO path isolation"，AC-073-01/02/05/06/07 全因沙箱未啟用而判 ❌；分類為「需求待釐清」，無法判斷 dev 應如何修改 ommd，需先釐清無沙箱環境下的降級策略與 `failIfUnavailable` 預設值。

裁決（由 SA 釐清，2026-12-19）：

**降級策略**：當沙箱不可用（無 bubblewrap，或平台不支援，如原生 Windows）時，ommd **預設採行「警告後無沙箱運行」**：啟動時輸出 `"NO sandbox and NO path isolation"` 警告，shell 命令在無沙箱隔離環境下執行，不拒絕執行；FR-073-08 / AC-073-08 已涵蓋此情形。

**`failIfUnavailable` 預設值**：**`false`**（降級但警告）。可由使用者設定 `sandbox.failIfUnavailable: true`，使沙箱初始化失敗時拒絕執行所有 shell 命令並輸出明確錯誤（FR-073-05 / AC-073-04）。

上層 dev-N 任務：依上述降級策略與預設值，在 ommd 啟動路徑中實作「沙箱不可用 → 輸出警告並降級；failIfUnavailable=true → 拒絕執行」的分支，並確保 AC-073-08 的啟動警告訊息可測試。

# `excludedCommands` 比對實測（CC 2.1.357，2026-12-23，D-212）
`-p`、bypassPermissions、隔離 HOME、本機 stub、`network.allowAllUnixSockets: true`。以命令能否寫到工作目錄外判斷。共約 190 個寫法，另核對官方文件 settings-reference `sandbox.excludedCommands`，結果相符。

| 模式 | 沙箱外 | 沙箱內 |
|---|---|---|
| `["mytool"]` | `mytool` | `mytool x` |
| `["mytool x"]` | `mytool x` | `mytool  x`（兩個空白）、`mytool x y` |
| `["mytool *"]` | `mytool`、`mytool $HOME`、`mytool "a > b"`、`mytool "{a,b}"`、`! mytool x`、`mytool x &`、`env mytool x`、`env LANG=C mytool x`、`timeout -k 1 5 mytool x`、`timeout 5 nice mytool x` | `mytool '$(echo hi)'`、`mytool $((1+1))`、`mytool {a,b}`、`mytool x 2>/dev/null`、`env FOO=1 mytool x`、`env -i mytool x`、`nice --adjustment=5 mytool x`、`LANG=$HOME mytool x`、`"mytool" x` |
| `["*"]` | `mytool x`、`mytool x; ls`、`python3 x.py` | `cd . && mytool x`、`mytool x > f`、`sudo mytool x`、`python3 -c …` |
| `["sudo *"]`、`["env *"]`、`["bash *"]`、`["FOO=1 mytool *"]`、`["LANG=C mytool *"]` | — | 對應的包裝寫法 |
| `["timeout *"]`、`["time *"]`、`["sh *"]` | `timeout 5 mytool x`、`time mytool x`、`sh x` | — |

**補測（2026-12-23，55 個寫法，依 PM 要求；模式除註明外為 `["docker *"]`）**

| 類別 | 沙箱外 | 沙箱內 |
|---|---|---|
| 反斜線 | `docker a\ b`、`a\;b`、`a\&\&b`、`a\$b`、`\"x\"`、`\*`、`a\\b`、`a\>b`、雙引號內的 `\` 換行 | `\docker ps`、`doc\ker ps`、`` a\`b `` |
| 行末接續 | `docker run \` 換行 `-v a:b`、`docker ps \` 換行 `&& docker x`、`docker ps \` 換行（後面沒有內容） | `docker a\` 換行 `b`（字中間） |
| `nice` | `nice`、`-n 10`、`-10`、`-n -5`、相疊 | `-n10`、`--adjustment=10`、`-n $X` |
| 其他前綴 | `nohup`、`stdbuf -oL`、`timeout` 的 `-k 1`、`-s KILL`、`--signal=KILL`、`--foreground` | `time -p`、`stdbuf -o L` |
| 管線 | `docker ps \| docker x` | 接 `sh`、`bash`、`sh -s`、`bash -x`、`xargs docker x`；另列 `sh`、`sh *`、`bash *` 或模式為 `*` 時相同；模式為 `*` 時接 `python3`、`python3 -` 也相同 |

- **未逐一量測：** CC 會去除的安全環境變數完整清單；其他直譯器的行內程式碼選項。ommd 遇到清單外的變數一律留在沙箱。
- 文件另說明：Linux 與 WSL2 設定 `CLAUDE_CODE_SUBPROCESS_ENV_SCRUB=1` 時忽略整個清單。ommd 沒有這個變數。

# git repo 與 worktree：實測（CC 2.1.357，2026-12-23，SA-353）
`-p`、bypassPermissions、隔離 HOME、本機 stub。「逃逸」為在自己的暫存 repo 改寫該位置後，於沙箱外執行 git，看是否執行指定的程式。

| 位置 | CC 沙箱內 | 改寫後逃逸 |
|---|---|---|
| `config`、`hooks`、`config.worktree`、`objects/info/alternates`、`worktrees/` 新增項目 | 擋下 | 未測 |
| worktree 的 `.git` 檔、`worktrees/<名稱>/gitdir` | 擋下 | 未測 |
| `worktrees/<名稱>/commondir` | 擋下 | 是 |
| `worktrees/<名稱>/config.worktree` | 擋下 | 啟用 `extensions.worktreeConfig` 時是，未啟用時否 |
| `.git/commondir`（含巢狀 repo） | **可建立** | **是**，`git status` 即觸發 |
| `modules/<名稱>/config` | **可寫** | **是**，在主 repo 執行 `git status` 即觸發 |
| `modules/<名稱>/hooks` | **可寫** | **是**，在子模組內 `checkout` 時 |
| 子模組的 `.git` 檔 | **可寫** | **是**，`git status` 即觸發 |
| `rebase-merge/git-rebase-todo` | 可寫 | 是，`git rebase --continue` 時 |
| 新的巢狀 repo 加上 gitlink | 可寫 | 是，`git status` 即觸發 |
| `info/attributes` | 可寫 | 否 |
| `HEAD`、`index`、`refs`、`objects`、`packed-refs`、`info/exclude` | 可寫 | 未測 |

- `.git`、`.git/hooks`、`.git/config` 改名都失敗；`.git/modules` 改名成功。
- worktree 的 `gitdir` 沒有指回工作目錄，或 `.git` 檔直接指向別的 `.git` 時，CC 不開放主 `.git`。
- 官方文件承認這項風險，建議以 `denyWrite` 保護 `.git`（sandbox-reference「Git data written inside the sandbox」）。

# 沙箱外執行的要求：實測（CC 2.1.357，2026-12-23，SA-354）
沙箱啟用，參數為 `true`，命令 `mytool x` 會寫到工作目錄外。

| 情境 | 結果 |
|---|---|
| `-p`：default、acceptEdits | 拒絕，訊息 `Run outside of the sandbox`；加 `autoAllowBashIfSandboxed: true` 相同 |
| `-p`：dontAsk | 拒絕 |
| `-p`：plan、auto | 拒絕，訊息為安全檢查無法使用。這個測試環境沒有可用的分類器，分類器的判定未實測 |
| bypassPermissions，`-p` 與互動 | 沙箱外執行，不詢問 |
| 六種模式加 allow `Bash(mytool *)` | 沙箱外執行 |
| default 加 allow `Bash`，或 allow `Bash(dangerouslyDisableSandbox:true)` | 拒絕 |
| bypassPermissions 加 ask 或 deny `Bash(dangerouslyDisableSandbox:true)` | 拒絕；互動時 ask 會詢問並指出規則 |
| 使用者層 `false`；使用者層 `false`、專案層 `true`；只在專案層 `false` | 沙箱內執行 |
| 互動 default | 詢問，標題 `Bash command · unsandboxed`，選項為 Yes、切換到 auto 模式、No |

`failIfUnavailable: true` 且沙箱無法建立時帶此參數的行為，CC 未測；FR-073-20 依 FR-073-05 規定。


### managed 的 `sandbox` 合併（SA-317，2026-12-24）
CC 2.1.357，真實沙箱。managed 層以 CC 的 `--managed-settings` 旗標提供，沒有寫主機的 `/etc`。使用者層一律 `enabled: true`。輸出存檔：`ommd-sandbox/sa-tmp/sa-oq/p317.txt`。

| managed 內容 | 結果 | 依據 |
|---|---|---|
| 只寫 `allowUnsandboxedCommands: false`，或只寫 `enabled: true` | 沙箱仍啟用，使用者的 `denyRead` 仍有效 | 實測 |
| `denyRead: ["B"]`，使用者 `denyRead: ["A"]` | A、B 都讀不到 | 實測 |
| `denyRead: []` | 使用者的 A 仍讀不到 | 實測 |
| `denyWrite` 兩層各一項 | 兩項都不能寫 | 實測 |
| `enabled: true`，使用者 `false` | 沙箱啟用 | 實測 |
| `allowUnsandboxedCommands: false`，使用者 `true` | 不能在沙箱外執行 | 實測 |
| `denyRead` 在專案層，managed 只寫 `allowUnsandboxedCommands: false` | 專案層的 `denyRead` 仍有效，專案層的 `allowWrite` 被忽略 | 實測 |
| `allowWrite`、`excludedCommands`、`allowedDomains` 的合併；managed `enabled: false` | 清單合併；單一值以 managed 為準 | 文件（settings-reference 的 `sandbox` 段、sandbox-admin-config） |

最後一列沒有實測到：以這個旗標提供時，managed 的 `enabled: false`、`allowWrite`、`excludedCommands` 沒有作用，因此不能代表 managed 檔的行為；網域一項則因 bypassPermissions 模式不擋未列入的網域而無法分辨。

# 變更紀錄
- 2026-12-31：依 D-227 的 PM 判定與 lead 裁決（`D-286-D-114-D-227-queue-lead.md`），AC-073-42 (a) 限定目標在工作目錄外；目標在工作目錄內改為開放的對照例。
- 2026-12-25：AC-073-42 依 FR-073-21（D-237）改寫前提，分兩例：開始時為連結者寫入必須被拒絕；開始時為真實目錄者寫入成功後再換成連結，新會話仍不得寫入連結目標。待 PM 採用。
- 2026-12-24：AC-073-06、AC-073-08 寫明停用警告只要求出現在 `ommd sandbox` 的輸出（PM 裁決，SA-093 驗收疑點 1）。
- 2026-12-24：PM 採用 0ad2986ba；FR-073-04、AC-073-05 補 `deno` 其他子命令的判定，以及網址等開頭不分大小寫（SA-358，依 PM 裁決）。
- 2026-12-24：FR-073-04、AC-073-05 補直譯器從標準輸入、互動輸入、`data:`、遠端取得程式碼的寫法，以及帶版本的直譯器名稱，都留在沙箱（SA-358，lead 裁決；`npm:`、`jsr:`、`http:` 與版本尾碼由 SA 依同一理由補入）。
- 2026-12-24：FR-073-09 補 managed 的 `sandbox` 逐鍵合併，新增 AC-073-48 與實測表（SA-317，依 PM a013fe6e1）。
- 2026-12-24：依 PM 改判重寫 FR-073-21 的 D-237 部分與 AC-073-45～47、實測表：`allowWrite` 與附加目錄經過連結或無法解析就不開放（照 CC）；補測連結位置、系統連結、附加目錄與跨會話。
- 2026-12-24：FR-073-21 補可寫路徑無法解析時的處理，新增 AC-073-45～47 與實測表（D-237，PM 2c32974b0 裁決；已由上一列取代）。
- 2026-12-23：新增 FR-073-21、22 與 AC-073-41～44（D-226、D-227 符號連結，#716 建置實測）。D-226 單命令設定檔連結覆寫已由 #716 的連結還原機制緩解，列回歸測試；D-227a、b 可重現。
- 2026-12-23：依 PM 裁決（#716 建置穩定重現 D-226a 兩會話時間窗）將 FR-073-22 的 D-226a 由回歸測試改為必修（不得只靠事後還原），AC-073-44 改為兩會話時間窗的可重現 AC。
- 2026-12-23：依 PM 裁決（lead 本機 bwrap 0.11.1 實測無法 Pin 連結本身）將 FR-073-21、22 的「Pin 連結」舉例改為 FR-073-23「登記預期目標、載入時以登記為準」機制；補兩項已知限制（執行窗內其他程式、沙箱關閉時換連結）。AC-073-41～44 不變。做法見 handoff/D-226-swe-20262345.md。
- 2026-12-23：新增 FR-073-20、AC-073-36～40 與實測表（SA-354）；FR-073-04 的重試規定改為引用。
- 2026-12-23：新增 FR-073-19、AC-073-31～35 與 git 實測表（SA-353）。
- 2026-12-23：NFR-073-01 由 20% 改為固定 20 ms，只計 ommd 額外增加的時間（依 PM 對 PR #716 的裁決）。
- 2026-12-23：FR-073-04、AC-073-05 補引號外的反斜線、前綴選項與管線接 shell，附補測表（SA，PM 要求）。
- 2026-12-23：FR-073-04、AC-073-05 把 `deno`、`Rscript`、`luajit` 加入直譯器清單（SA-358，PM 從嚴裁決；行內程式碼 `deno eval`／`--eval`、`Rscript -e`、`luajit -e` 在 `excludedCommands:["*"]` 下仍留在沙箱，比照 python／node／lua）。
- 2026-12-23：改寫 FR-073-04 的比對規則與 AC-073-05，新增實測表（D-212，依 PM 對 PR #716 的裁決）。
- 2026-12-23：FR-073-09 註明資料夾信任不影響放寬，AC-073-09 補未信任一例，附 CC 2.1.357 實測（D-191）；行為不變。
- 2026-12-23：新增 FR-073-18、AC-073-27～30 與預設隱藏憑證位置的實測（SA-340）；新增 `filesystem.allowRead`。
- 2026-12-23：FR-073-13 刪除未信任資料夾的限制，AC-073-26 改驗照 CC 的行為（依 PM b63cd6e70）。
- 2026-12-23：FR-073-13 補未信任的資料夾，新增 AC-073-26 與 CC 實測（SA-337，依 PM e97c33966）。
- 2026-12-23：新增 FR-073-17、AC-073-23～25 與 macOS 來源（SA-339，未實測）。
- 2026-12-23：FR-073-06 改寫，新增 FR-073-14～16、AC-073-19～22 與憑證遮罩實測，AC-073-03 改用本機 stub（SA-338）；開放問題補預設隱藏的憑證位置。
- 2026-12-23：新增 FR-073-12、FR-073-13、AC-073-15～18 與 `/sandbox` 實測（SA-337）；FR-073-09 鎖定清單補網域 allow 規則。
- 2026-12-23：FR-073-03、AC-073-02 改為照 CC 依權限模式處理未列入的主機，並納入 `strictAllowlist`、`allowManagedDomainsOnly`、`deniedDomains`；FR-073-11 歸 SA-093 並補 `failIfUnavailable`（依 PM 對 4e148f5a6 的裁決）。
- 2026-12-23：新增 FR-073-10、FR-073-11、AC-073-10～14 與 Unix socket 實測表，FR-073-09 鎖定清單加入 `allowAllUnixSockets`（SA-336）；開放問題補未列入網域的處理。
- 2026-12-22：新增 FR-073-09、AC-073-09 與實測表（SA，依 PM c65bd5b20；陣列寫法由 D-141 處理，不在此條）。
- 2026-12-22：PM 採用 FR-073-09、AC-073-09（SA-317），設定鍵缺陷立為 D-142；範圍釐清段更正環境限制的說法；AC-073-02、AC-073-07 補間接連線與間接寫入（SA，依 f692c20fd）。

> 2026-12-31（sa）：移除 ommd 對 `socat` 的要求（SA-336 pm 裁決，PR #958，49e82d0bc）。沒有 `socat` 時沙箱仍啟用。CC 本身仍需要 `socat`，屬相依差異。

# CC 2.1.358 實測：`allowWrite: ["~/"]` 時的 user 層設定檔（sa 2027-01-01，`docs/architecture/SA-073-mcp-write/`）

Linux。拋棄式 `HOME`／專案（`/tmp`），loopback stub。本機 AppArmor 使 CC 的 `apply-seccomp` 失敗，故設 `sandbox.network.allowAllUnixSockets: true`（只影響 Unix socket 過濾）。對照：不給 `allowWrite` 時下表全部 `Read-only file system`。

| `$HOME` 下的檔案 | 原本存在 | 原本不存在 |
|---|---|---|
| `.claude.json`（user／local MCP 伺服器） | **擋** | CC 啟動即建立，之後**擋**；改名也失敗 |
| `.claude/settings.json`、`settings.local.json`、`CLAUDE.md`、`commands/`、`agents/`、`skills/` | 擋 | 擋（以佔位掛載） |
| `.mcp.json`、`.gitconfig` | 擋 | `.mcp.json` 擋（`.gitconfig` 只測存在） |
| `.claude/.mcp.json` | **可寫、可刪** | **可寫** |
| `.bashrc`、`.zshrc`、`.profile`、一般檔 | **可寫** | **可寫** |

- `mv ~/.claude`、`rm ~/.claude/settings.json` 失敗（`Device or resource busy`）。
- `CLAUDE_CONFIG_DIR=~/cfg`：`cfg/.claude.json`、`cfg/settings.json`、`cfg/CLAUDE.md` 擋；`cfg/.mcp.json` 可寫；`~/.claude.json`（此時未使用）可寫。
- **CC 不讀** `~/.claude/.mcp.json`、`~/.mcp.json`、`$CLAUDE_CONFIG_DIR/.mcp.json` 的伺服器（直接寫入後開新會話，未啟動；對照 `~/.claude.json` 有啟動）。所以 `.claude/.mcp.json` 可寫不構成逃逸。
- **逃逸仍存在（shell 啟動檔）：** 沙箱內寫 `~/.profile` 成功；之後沙箱外的登入 shell 執行了寫入的指令。CC 在 `allowWrite` 含 `~/` 時不保護家目錄的 shell 啟動檔。

**對 ommd（讀碼，未實測 ommd 行為）：** user 範圍 MCP 伺服器來自 `~/.claude.json`、舊檔 `~/.claude/mcp.json`（無前導點），local 範圍在 `~/.ommd.json`（`commands/mcp/config.rs`）。照 CC 的意圖，這三個檔在任何 `allowWrite` 下都應唯讀（含原本不存在）。shell 啟動檔是否比 CC 嚴一併保護，待 pm。

# CC 2.1.358 補測：allowWrite 明列指示路徑與 `keybindings.json`（sa 2027-01-01，`docs/architecture/SA-073-allowwrite/`）

隔離 HOME、本機 stub。「對照」是同一次列入 allowWrite 的一般目錄 `~/other`。

| allowWrite | 目標原本存在 | 目標原本不存在 |
|---|---|---|
| 無 | 全部拒絕 | 全部拒絕 |
| 明列 `~/.claude/skills`、`~/.claude/agents`、`~/.claude/CLAUDE.md`、`~/other` | 三處的改寫與新增**全部拒絕**；對照可寫 | 全部拒絕；對照也拒絕（不存在的 allowWrite 路徑本身不生效，此列不能單獨證明是保護所致） |
| `~/.claude`、`~/other` | 三處全部拒絕；對照可寫 | 全部拒絕，建不出來 |
| `~/` | 三處全部拒絕；對照可寫 | 全部拒絕，建不出來；對照可建 |

結論：CC 對這三處的保護不因 allowWrite 明列而解除，原本不存在時也不能建立；主機端執行後沒有出現這些檔案。

`keybindings.json`：

| 內容 | 按鍵行為 | `/keybindings` | `/status` |
|---|---|---|---|
| 檔案不存在 | 預設 | 寫入範本後開啟 | 無警告 |
| `{}` | 預設（同上） | 只開啟，不寫範本 | 警告 `keybindings.json must have a "bindings" array · Use format: { "bindings": [ ... ] }` |
| `{"bindings":[]}` | 預設 | 只開啟 | 無警告 |
| `{`（壞 JSON） | 預設 | 只開啟 | 警告 `Couldn't read keybindings.json` |

所以 `{}` 與不存在**不相同**；要作佔位且不出警告，內容應為 `{"bindings":[]}`（仍不會寫範本）。

`keybindings.json` 的探針與輸出未入 repo（pre-commit 依檔名判為憑證相關而擋下）；原件在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-kb/`（沙盒，可能被清）。

**PM 裁決（2027-01-01，D-434）：照 CC。** `~/.claude` 下的 `skills`、`agents`、`commands`、`CLAUDE.md`（含原本不存在）在任何 `allowWrite`（含明列該路徑）下都唯讀；`AGENTS.md`、`rules`、`output-styles`、`keybindings.json` 與 `~/.ommd` 比照。取代同日較早核准的「明列 `~/.claude/skills` 可寫」。D-431 的 shell 啟動檔不在此限（CC 本身不保護，明列放行照舊）。`keybindings.json` 佔位內容用 `{"bindings":[]}`。`commands` 未經明列實測，依同類推定。

# CC 2.1.358 實測：命令執行中主機端改名／置換受保護路徑（sa 2027-01-01，`docs/architecture/SA-073-rename/`）

案例沿用 ommd 重現（`SANDBOX-rename-unmask-lead.md`）。隔離 HOME、假檔案；預設與 `allowWrite ["~/"]` 各一次。**CC 有相同缺口。**

| 案例（執行中主機端動作） | 讀到新檔 | 寫到主機新檔（預設／`~/`） |
|---|---|---|
| b 改名覆蓋 `denyRead` 檔 | 是 | 否／是 |
| d 刪除後重建 | 是 | 否／是 |
| e 父目錄換新 | 是 | 否／是 |
| g、h 整個 `denyRead` 目錄換新或刪除重建 | 是 | 否／是 |
| i 開始時不存在、執行中建立 | 是 | 否／是 |
| k 專案 `.claude/settings.local.json`、`settings.json` 改名覆蓋 | 是 | **是／是** |
| k 同上、開始時不存在（CC 在主機放 0444 空佔位檔），以改名放入 | 是 | **是／是** |
| c 原地覆寫；f 隱藏目錄內的檔改名覆蓋 | 否 | 否／否 |
| 對照：同樣動作施於旁邊路徑；不做任何動作 | 否 | 否／否 |

CC 預設隱藏的憑證：`~/.ssh` 內的檔改名覆蓋仍擋住（同 f），整個 `~/.ssh` 換新即讀得到；`~/.netrc` 在本機 CC 預設就可讀（不在隱藏清單）。命令未因置換而被終止。

未測：改寫後的設定是否在沙箱外生效、macOS。


**PM 裁決（2027-01-01，D-439）：仍修。** CC 有相同缺口，ommd 修正屬比 CC 嚴的安全偏離，核准；理由：專案 `.claude/settings.local.json` 預設即可由沙箱命令改寫。第 1 段（ommd 自身寫入）不改使用者可見行為。第 2 段若終止命令，設計須列出誤殺情境（例：編輯器或另一會話以改名存設定），僅在被保護路徑本身被置換時觸發。
