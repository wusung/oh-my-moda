# 功能說明

Claude Code 提供內建 **PowerShell 工具**，讓模型以 PowerShell 原生執行指令（Windows 上不再繞道 Git Bash；Linux/macOS/WSL 上需 opt-in 且 PowerShell 7+）。本 REQ 規格化 ommd 的對應工具（ommd 目前僅有 Bash）。

【來源: https://code.claude.com/docs/en/tools-reference（2026-12-05 讀取，PowerShell tool 節）】

CC 行為要點：

- **啟用方式**：Windows 無 Git Bash → 自動啟用；Windows 有 Git Bash → claude.ai／Console 帳號預設開啟，Bedrock／GCP Agent Platform／Microsoft Foundry 需 `CLAUDE_CODE_USE_POWERSHELL_TOOL=1`（`0` 關閉）；Linux/macOS/WSL → opt-in，需 `pwsh` ≥ 7 且在 `PATH`。
- **Windows 執行**：自動偵測 `pwsh.exe`（PS 7+），fallback `powershell.exe`（5.1）；啟用後 PowerShell 為主 shell，Git Bash 仍可用於 POSIX 腳本。以 `-ExecutionPolicy Bypass`（**僅 process scope**）啟動——不動機器政策、尊重 Group Policy `MachinePolicy`／`UserPolicy`；設 `CLAUDE_CODE_POWERSHELL_RESPECT_EXECUTION_POLICY=1` 則完全尊重機器 effective policy。
- **Bash deny 規則連帶關閉 PowerShell**：Windows + Git Bash 環境，deny `Bash`（含 `Bash(git push *)` 這類帶 specifier 規則與 `--disallowedTools`）→ 本 session 連 PowerShell 一起關閉（因 Bash 規則管不到 PowerShell）。例外：設 `CLAUDE_CODE_USE_POWERSHELL_TOOL=1`，或加 `PowerShell(...)` 規則（如 `PowerShell(git push *)`）→ PowerShell 保留。**整體移除 Bash 且無上述任一 → 該 session 無 shell 工具**。
- **shell 選擇**：`"defaultShell": "powershell"`（settings，互動 `!` 指令走 PowerShell，需工具已啟用）；hook 的 `"shell": "powershell"`（直接 spawn PowerShell，不受旗標影響）；skill frontmatter `shell: powershell`（`` !`cmd` `` 區塊走 PowerShell，需工具啟用）。
- **cwd 與變數**：前景 PowerShell 指令結束於工作目錄外時，重置回專案目錄；`CLAUDE_BASH_MAINTAIN_PROJECT_WORKING_DIR=1` 改為每條指令後均重置。`CLAUDE_ENV_FILE` 持久變數在 PowerShell 指令中可用（v2.1.296+）。
- **退出碼語義**：`grep`/`rg`/`egrep`/`fgrep`/`findstr`/`git grep`/`git diff` 退出碼 1＝無匹配／有差異，非失敗；`where.exe` 無匹配、`fc.exe`/`diff.exe` 有差異、`robocopy` 1–7 亦可能顯示 `Error: Exit code 1` 而實際未失敗。
- **Windows 編碼**：`>`／`>>` 重導向輸出 UTF-8（PS 5.1）；pipe 到原生指令 stdin 以 UTF-8 編碼；error output 去 ANSI escape；子行程等 stdin 時給 EOF 不懸掛。
- **預覽限制**：不載入 PowerShell profiles；Windows 上不支援 sandbox。
- **hooks**：PreToolUse 收到 `tool_input.command`（與 Bash 相同欄位）；hook matcher 應寫 `Bash|PowerShell`，只寫 `Bash` 會漏掉 PowerShell。

協議差異提醒：`PowerShell(...)` 為獨立的權限規則命名空間（CC permissions 文件已列），ommd 的 `permission_rules` 需能解析。

# 使用者故事

作為在 Windows 上使用 ommd 的使用者（或需要跑 PowerShell 腳本的團隊），我希望 ommd 能直接執行 PowerShell 指令並正確處理編碼／退出碼語義，而不是把所有東西塞進 Git Bash；且我的 `Bash` deny 規則不會被「換 shell 就繞過」。

# 功能需求 (FR)

- FR-194-01（工具註冊）：新增 `PowerShell` 內建工具；平台自動偵測——Windows（Git Bash 有無）依 CC 規則預設開/關；Linux/macOS/WSL opt-in（需 `pwsh` ≥ 7 on `PATH`）；`CLAUDE_CODE_USE_POWERSHELL_TOOL=1|0` 強制開/關（優先於平台預設）。
- FR-194-02（執行）：Windows 偵測 `pwsh.exe` → fallback `powershell.exe`；以 `-NoProfile -ExecutionPolicy Bypass`（process scope）啟動；`CLAUDE_CODE_POWERSHELL_RESPECT_EXECUTION_POLICY=1` 時改用 effective policy。Linux/macOS/WSL 固定 `pwsh`。
- FR-194-03（權限）：`PowerShell(<specifier>)` 規則與 Bash 同語法；bare `PowerShell` 規則；deny 優先；auto mode classifier 審查。matcher 文件化：hooks 應用 `Bash|PowerShell`。
- FR-194-04（Bash deny 連動）：Windows 且有 Git Bash 時，任何 `Bash` deny（含帶 specifier、`--disallowedTools` 來源）使 PowerShell 工具本 session 不註冊；例外：`CLAUDE_CODE_USE_POWERSHELL_TOOL=1` 或存在任一 `PowerShell(...)` 規則。例外與不靜默移除（不 warn → 至少 debug log；不得無警告消失，見 AC）。
- FR-194-05（shell 選擇）：實作 `defaultShell: "powershell"`（settings；互動 `!` 指令）、hook `"shell": "powershell"`（不受工具開關影響）、skill frontmatter `shell: powershell`（需工具啟用）。
- FR-194-06（cwd 語義）：前景指令結束於工作目錄外 → 重置回專案目錄；`CLAUDE_BASH_MAINTAIN_PROJECT_WORKING_DIR=1` → 每指令後重置。背景化（REQ-191）指令不攜帶 cwd 變更（沿用 REQ-191-FR-08）。
- FR-194-07（退出碼語義）：`grep`/`rg`/`egrep`/`fgrep`/`findstr`/`git grep`/`git diff` 退出碼 1 視為正常結果（不進錯誤路徑）；`robocopy` 1–7 視為成功（文件化）；skill `shell: powershell` 中這些指令退出碼 1 仍算失敗（對齊 CC）。
- FR-194-08（編碼）：`>`/`>>` 輸出 UTF-8（PS 5.1）；stdin pipe 以 UTF-8 編碼；error output 去 ANSI escape；子行程等 stdin → 送 EOF；互動需求測試覆蓋。
- FR-194-09（hooks）：PreToolUse/PostToolUse 的 `tool_input.command` 與 Bash 相同欄位；文件與範例明示 `Bash|PowerShell`。
- FR-194-10（限制文件化）：不載入 PowerShell profiles；Windows 不支援 sandbox（文件與 `--help` 註明）。
- FR-194-11（`CLAUDE_ENV_FILE`）：PowerShell 指令可見 `CLAUDE_ENV_FILE` 持久變數（對齊 CC v2.1.296+，ommd 無版本包袱則直接支援）。

# 非功能需求

- NFR-194-01：不引入新外部依賴（spawn pwsh 行程即可）；無 PowerShell 環境不影響 Bash 路徑。
- NFR-194-02：啟動偵測（`pwsh`/`powershell` 查找）結果快取至 process 結束；偵測失敗 → 工具不註冊＋一次性 debug log。
- NFR-194-03：Windows 上 `powershell.exe` 5.1 與 `pwsh.exe` 7 的行為差異以測試矩陣覆蓋（至少編碼與退出碼語義）。

# 非目標（本 REQ 不做）

- PowerShell 遠端（Enter-PSSession／Remoting）、DSC、模組管理。
- PowerShell 編輯器整合／ISE。
- 把 Bash 指令自動翻譯成 PowerShell（兩工具指令空間獨立）。
- Windows sandbox（CC 亦無）。

# 驗收條件（可測試）

- AC-194-01：Windows+Git Bash、無旗標 → 依帳號類型預設（模擬：預設開）；`CLAUDE_CODE_USE_POWERSHELL_TOOL=0` → 關閉；Linux 無 `pwsh` → 工具不存在；裝 `pwsh`＋設 1 → 出現。
- AC-194-02：`PowerShell(git push *)` deny＋`Bash` 無規則 → PowerShell 保留；僅 `Bash(git push *)` deny（無 PowerShell 規則、無 env）→ PowerShell 本 session 不註冊，debug log 記錄原因。
- AC-194-03：`"defaultShell": "powershell"` → `!echo hi` 走 PowerShell；hook `"shell": "powershell"` 在工具停用時仍可執行。
- AC-194-04：`rg nomatch .` → 不視為錯誤（退出碼 1 正常）；`git diff` 有差異 → 正常；`robocopy src dst` 回 1 → 不報錯（文件化驗收以 mock 輸出驗證判斷邏輯）。
- AC-194-05：`echo "中文" > f.txt`（PS 5.1）→ 檔案為 UTF-8；子行程 `cat` 讀 stdin 不懸掛（收到 EOF）。
- AC-194-06：PreToolUse hook matcher `Bash|PowerShell` 在 PowerShell 指令時觸發且 `tool_input.command` 為原始字串。
- AC-194-07：前景指令 `cd C:\temp` 結束後，下一條指令 cwd 為專案目錄；設 `CLAUDE_BASH_MAINTAIN_PROJECT_WORKING_DIR=1` 後每條指令皆重置。
- AC-194-08：skill frontmatter `shell: powershell`＋「`` !`rg foo` `` 無匹配」→ 依 skill 規則該注入失敗（退出碼 1 計失敗）。

# 開放問題

- OQ-1【PM】：ommd 的 Windows 支援目標為何（Tier 1/2/3）？是否值得 M3 納入，或標 backlog？
- OQ-2【Lead】：ommd 是否維持「Bash 為預設 shell」不變（CC Windows 亦然）——本 REQ 僅補 PowerShell 並存，不改預設。確認。
- OQ-3【Lead】：`PowerShell(...)` 規則併入既有 permission_rules 的 `TOOL_SPECIFIER` 表；與 REQ-116 一致——是否需獨立 specifier 文法（如萬用字元語義差異）？
- OQ-4【PM】：`CLAUDE_CODE_USE_POWERSHELL_TOOL` 等 env 命名沿用 `CLAUDE_` 前綴（對齊 CC）還是 ommd 化（`OMD_`）？（REQ-184 命名裁決原則：使用者可見介面 ommd 化——env 變數屬此類，建議 `OMD_USE_POWERSHELL_TOOL` 並相容 `CLAUDE_CODE_` 舊名？請 PM 裁決。）

# 相依

- REQ-001（工具框架）、REQ-116（permission 規則）、REQ-116 系、REQ-004／REQ-030（hooks）、REQ-007（skills frontmatter）、REQ-011（settings）、REQ-073（sandbox；註明不支援）、REQ-184（命名）。
- 程式碼：`crates/oh-my-moda-agent/src/tool/powershell.rs`（新）、`crates/oh-my-moda-cli`（偵測與註冊）、`crates/oh-my-moda-config`（`CLAUDE_CODE_USE_POWERSHELL_TOOL` 等 env）。

# 建議里程碑

待 PM 裁決（依 Windows 支援層級定；預設建議 backlog，不排 M3）。本 REQ 為規格，不構成實作授權；派工由 Lead 決定。

# 變更紀錄

- 2026-12-05：初版。來源：使用者指示巡檢並挑選未有 REQ 的功能區。CC 行為依 code.claude.com/docs/en/tools-reference（PowerShell tool 節：啟用矩陣（Windows 無 Git Bash 自動開／有 Git Bash 依帳號；Bedrock/GCP/Foundry 需旗標；Linux/macOS/WSL opt-in＋pwsh 7+）、`CLAUDE_CODE_USE_POWERSHELL_TOOL`、`-ExecutionPolicy Bypass`（process scope）與 `CLAUDE_CODE_POWERSHELL_RESPECT_EXECUTION_POLICY`、Bash deny 連動規則與兩種保留方式、`defaultShell`／hook `shell`／skill frontmatter 三處 shell 選擇、cwd 重置語義與 `CLAUDE_BASH_MAINTAIN_PROJECT_WORKING_DIR`、退出碼 1 語義清單（grep/rg/git diff/robocopy…）、Windows 編碼與 EOF 語義、預覽限制（無 profile、無 sandbox）、`CLAUDE_ENV_FILE`（v2.1.296+），2026-12-05 讀取）。ommd 現況：無 PowerShell 工具；僅 Bash。
