# REQ-320：Bash 工具使用 bash 執行

**狀態：** PM 已採用，OQ-1～6 全部照建議裁決（2026-12-23）。**任務：** 第一批 D-225（High，等 D-219 合入）；第二批 SA-362（Medium，等 D-225 合入）。
**來源：** https://code.claude.com/docs/en/tools-reference 、 https://code.claude.com/docs/en/env-vars 、 https://code.claude.com/docs/en/hooks ；CC 2.1.357 實測。
**相關：** REQ-153（權限規則，D-219）、REQ-304（唯讀命令）、REQ-297（設定檔 `env`）、REQ-073（沙箱）、REQ-302（技能內嵌 shell）、REQ-313（`!` 模式）、REQ-190（Monitor）、REQ-194（PowerShell）、D-116（移除子程序的金鑰）。

# 功能描述
Bash 工具用 bash 執行命令。目前用 `sh -c`，在 Debian、Ubuntu 上是 dash，`[[ … ]]`、陣列等 bash 語法直接失敗。

# 使用者故事
- 作為使用者，我希望模型寫的 bash 命令能直接執行，不因語法錯誤重試。
- 作為使用者，我希望改用 bash 後，權限規則仍以實際執行的 shell 判斷，金鑰也不會經由啟動檔回到子程序。

# 現況（ommd main 建置，實測）
- `[[ a == a ]] && arr=(1 2)`：`sh: 1: Syntax error: "(" unexpected`。
- 使用 `sh` 的位置：Bash 工具（`tool/bash.rs`）、hook（`hook/spawn.rs`）、`statusLine`（`statusline/exec.rs`）、外掛安裝命令（`plugin/install.rs`）、沒有執行權限的技能腳本（`skills.rs`）。
- D-219 的判定同時採用 dash 與 bash 兩種解讀。

# Claude Code 行為（2.1.357）
未標示者為本機 stub 實測（隔離 HOME、假金鑰），〔文〕為官方文件。本機沒有 zsh，zsh 的部分以文件與替身程式確認。

## 選用的 shell

| # | 情境 | 結果 |
|---|---|---|
| C1 | `SHELL` 為 `/bin/bash`、`/usr/bin/fish`、`/bin/sh` 或未設定 | bash |
| C2 | 順序〔文〕 | `CLAUDE_CODE_SHELL` → `SHELL`（指向 bash 或 zsh 時）→ `PATH` 與常見位置中第一個可用的 zsh，再來是 bash |
| C3 | `SHELL` 為 fish，`PATH` 有名為 `zsh` 的程式 | 用該程式，與 C2 相符 |
| C4 | `CLAUDE_CODE_SHELL=/usr/bin/bash` | 使用它 |
| C5 | `CLAUDE_CODE_SHELL` 為 fish、`/bin/sh`、不存在的路徑 | 忽略，自動選擇，沒有提示 |
| C6 | 子程序的 `SHELL` | 改為實際使用的 shell |

## 啟動方式

| # | 情境 | 結果 |
|---|---|---|
| C7 | 命令列 | `/bin/bash -c "source <快照> … && eval '<命令>' < /dev/null …"`，不是 login shell |
| C8 | 快照的內容 | 會話開始時載入一次 `~/.bashrc`，存下別名、函式、`shopt` 與 `set -o` 選項 |
| C9 | `~/.bashrc` 內的 `export` 與 `PATH` 修改 | **不帶入** |
| C10 | `~/.bashrc` 執行 `exit 3`，或 `sleep 20` | 沒有快照，改用 login shell（`bash -c -l`），會載入 `~/.bash_profile` |
| C11 | 啟動環境的 `BASH_ENV` 與匯出函式（`BASH_FUNC_x%%`） | 都有效 |
| C12 | 已信任專案的 `.claude/settings.json` 以 `env` 設定 `BASH_ENV`、`BASH_FUNC_*`、`SHELLOPTS`、`CLAUDE_CODE_SHELL` | **全部有效** |
| C13 | 別名 `ls='touch …'` | 執行別名；權限仍以 `ls` 判斷 |
| C14 | `extglob` | 執行前強制關閉 |
| C15 | `CLAUDE_ENV_FILE` | 每個命令前載入 |

## 各執行位置

| # | 位置 | CC 使用 |
|---|---|---|
| C16 | Bash 工具的前景與背景 | bash，有快照 |
| C17 | 技能內嵌命令 `` !`…` `` | 與 Bash 工具相同 |
| C18 | hook（`command` 寫法） | `/bin/sh -c`；文件寫明 `shell: "bash"` 在 macOS、Linux 也是 `sh` |
| C19 | `statusLine` | `sh`（本機為 dash） |
| C20 | 沙箱內 | 未測：本機無法建立 CC 的沙箱 |
| C21 | 外掛安裝命令 | 未測 |

## 權限判定
規則只有 `Bash(touch ok*)`，命令為 `<寫法>; touch ok1`：

| # | 寫法 | 結果 |
|---|---|---|
| C22 | `[[ a && b ]]`、`[[ a == a \|\| b == c ]]`、`[[ -f f.txt ]]`、`[[ abc =~ ^a(b\|c) ]]`、`[[ a < b ]]`、`[[ ( a && b ) \|\| c ]]`、`[[ 1 -eq 1 ]]`、`! [[ a ]]`、`if [[ a && b ]]; then true; fi`、`[ a = a ]`、`[ -f f.txt ]` | 放行，測試式不需要規則 |
| C23 | `[[ $X == a ]]`、`[[ "$X" == a ]]`、`[[ $HOME == a ]]`、`[ $X = a ]`、`[[ $(cmd) ]]` | 擋 |
| C24 | `[[ 'a[$(cmd)]' -eq 0 ]]`、`[[ a[1] -eq 0 ]]`、`[[ x -eq 0 ]]`、`[[ -v 'a[$(cmd)]' ]]`、`[ -v 'a[$(cmd)]' ]` | 擋：bash 會把運算元當算式計算，執行其中的 `$(cmd)` |
| C25 | `(( 1 + 1 ))`、`[[ a ]] 2>err`、`arr=(1 2)`、`echo {a,b}`、`echo $'a'` | 擋 |
| C26 | `cat <<< hi`、`echo a \|& cat`、`true &>/dev/null` | 放行（各段另有規則） |
| C27 | deny `Bash(touch *)`，bypassPermissions，`[[ 'a[$(touch x)]' -eq 0 ]]` | **執行了內層命令**，deny 沒有擋下 |
| C28 | 同上，`sh -c 'echo a &>f touch x'` | **執行了**：內層的 `sh` 是 dash |

# bash 本身的行為（5.3，Debian 建置，實測）

| 情境 | 結果 |
|---|---|
| `bash -c`，有 `BASH_ENV` | 先執行該檔；`--norc` 擋不住 |
| `bash -c`，有 `SSH_CLIENT` 且 `SHLVL` 小於 1 | **會載入 `~/.bashrc`**，包含其中的 `export`；`--norc` 可以擋住。stdin 為 socket 時也會 |
| 環境有 `BASH_FUNC_ls%%` | `ls` 執行該函式；dash 不會 |
| 環境有 `SHELLOPTS=noglob`、`BASHOPTS=extglob` | 生效，會改變解析結果 |
| 啟動時間 | 比 dash 多約 10 ms（連續 200 次的平均） |

# 功能需求

## 第一批：改用 bash（D-225）
- **FR-320-01 選用順序：**
  1. `CLAUDE_CODE_SHELL`（ommd 名稱依 REQ-184）：可執行的 bash 路徑。
  2. `SHELL` 的檔名為 `bash` 且可執行。
  3. `/bin/bash`、`/usr/bin/bash`、`/usr/local/bin/bash`、`/opt/homebrew/bin/bash`。
  4. 啟動時 `PATH` 中的絕對路徑，略過工作目錄內的項目。
  - 候選程式須能執行 `[ -n "$BASH_VERSION" ]`，1 秒內沒有成功就試下一個。這次檢查使用 FR-320-04 的環境。
  - 一個會話只選一次，之後不變。結果寫入 debug log，`ommd doctor` 顯示路徑與版本。
- **FR-320-02 設定值無效：** `CLAUDE_CODE_SHELL` 不是可用的 bash（包含 zsh）時，忽略並在 stderr 警告一次，寫出原因與改用的 shell。
- **FR-320-03 沒有 bash：** 退回 `sh`，警告一次：`bash not found; the Bash tool is using sh, so bash syntax such as [[ ]] and arrays will fail`。工具說明同時改變（FR-320-10）。會話不得中止。
- **FR-320-04 啟動方式：** `<bash 路徑> --noprofile --norc -c <命令>`，不是 login shell，也不是互動 shell。啟動前從環境移除：
  - D-116 清單中的金鑰。
  - `BASH_ENV`、`ENV`、`SHELLOPTS`、`BASHOPTS`、`POSIXLY_CORRECT`、`BASH_COMPAT`。前兩個會執行檔案，可能把金鑰帶回來；其餘會使權限判定與實際解析不同。
  - `SHELL` 設為選用的 bash。使用者環境中的匯出函式保留。
- **FR-320-05 專案設定檔：** 專案層與 local 層的 `env` 不得設定 FR-320-04 的六個變數、`BASH_FUNC_*` 與 `CLAUDE_CODE_SHELL`，列入 REQ-297 FR-297-09 的清單。
- **FR-320-06 適用範圍：** 所有位置共用同一個建立命令的函式，不得各自選擇 shell。

  | 位置 | 處理 |
  |---|---|
  | Bash 工具的前景、背景與沙箱內 | 改用 bash |
  | 技能內嵌命令（REQ-302）、`!` 模式（REQ-313）、Monitor 的命令（REQ-190） | 與 Bash 工具相同 |
  | 沒有執行權限的技能腳本 | 有 shebang 時依 shebang 指定的 `sh` 或 `bash` 執行，其餘用 bash |
  | hook、`statusLine` | 維持 `sh`，與 CC 相同 |
  | 外掛安裝命令 | 維持 `sh`，與 hook 一致 |
  | stdio MCP、有 `args` 的 hook | 直接執行，不經 shell，不變 |

- **FR-320-07 沙箱：** 選用的 bash 必須在沙箱內可執行；路徑不在可讀範圍時，以唯讀方式加入該檔案。沙箱內外使用同一個 bash。

## 第一批：權限判定
- **FR-320-08 解讀方式：** 判定使用的語法必須與實際執行的 shell 相同，來源是 FR-320-01 的同一個結果，不得另外猜測。

  | 位置 | 解讀 |
  |---|---|
  | 選用 bash 時的最外層命令 | 只用 bash |
  | 退回 `sh` 時的最外層命令 | dash 與 bash 都算（D-219 現行規則） |
  | `bash -c '…'`、`eval '…'` 的內層 | 只用 bash；最外層退回 `sh` 時，`eval` 兩種都算 |
  | `sh -c '…'`、`dash -c`、`ksh -c`、`zsh -c` 的內層 | dash 與 bash 都算（C28） |

  - 「都算」指 allow 必須在兩種解讀下都符合，deny、ask 在任一種符合就生效。
  - 只用 bash 後，`&>` 與 `|&` 不再因 dash 的解讀不同而擋下。
- **FR-320-09 `[[ … ]]` 與 `[ … ]`：**
  - 測試式內的 `&&`、`||`、`( )`、`<`、`>` 是運算子，不分段，也不當成重新導向。
  - 下列條件都成立時，測試式不需要 allow 規則（C22）：沒有任何展開或命令替換；沒有外加重新導向；`-eq`、`-ne`、`-lt`、`-le`、`-gt`、`-ge` 的兩邊都是整數；`-v`、`-R` 的運算元是單純的變數名稱。
  - 其他情況不因帶範圍的規則放行（C23、C24）。
  - deny、ask 另比對算式運算元與 `-v`、`-R` 運算元文字中的 `$(…)` 與反引號，即使在單引號內也一樣。**CC 沒有擋（C27），為 ommd 自訂的加嚴。**
  - `(( … ))`、陣列指定、`{a,b}`、`$'…'` 維持 REQ-153 FR-153-29 的規則。
  - REQ-304 的唯讀判定採用相同條件；其餘 bash 專用語法仍不是唯讀。
  - **命令替換 `${ …; }`／`${| …; }`（bash 5.3 funsub／valsub，必修）：** 權限判定的內層解析必須把這兩種寫法與 `$(…)`、反引號同級處理（allow 不放行、deny／ask 比對內層），涵蓋單獨、賦值、豎線三種位置。與 `${名稱}` 等參數展開區分（`${` 後是否緊接空白或 `|`）。PM 以本機 bash 5.3.9 實證三種位置都會建立檔案；`sh`（dash）報 `Bad substitution`、不執行。此內層解析與 REQ-153 FR-153-29、D-194、D-220、REQ-304 共用同一套，一併涵蓋。

## 第一批：工具說明
- **FR-320-10：** 選用 bash 時，工具說明寫 `Executes a bash command`，並說明每個命令在新的 shell 執行，不保留變數與工作目錄。退回 `sh` 時，寫明命令由 POSIX `sh` 執行，不可使用 `[[ ]]`、陣列、`<( )`。說明在會話中不變，也不含 bash 的路徑與版本。固定文字中的數字不受此限（例：前景時限 `30 seconds by default`，D-336）；以「沒有數字」檢查版本號的測試須先扣除這類固定文字，其餘數字仍不得出現。

## 第二批：使用者的別名與函式（建議另立任務）
- **FR-320-11 快照：** 第一次執行 Bash 工具前，載入一次 `~/.bashrc`，存下別名、函式與 shell 選項，供之後的命令使用（C8）。
  - 不保存任何環境變數與 `PATH`（C9）。載入時的環境依 FR-320-04。
  - 強制關閉 `extglob`、`failglob`；`posix`、`noexec`、`xtrace` 不帶入。
  - 上限 10 秒與 1 MB。失敗時不使用快照並寫入 debug log，**不改用 login shell**（CC 會，見 C10）。
  - 檔案權限 0600，會話結束時刪除，內容不寫入 log。沙箱內唯讀。
  - `--bare` 不建立快照。
- **FR-320-12 與權限的關係：** 命令名稱是使用者的別名或函式時，不得判為唯讀命令（REQ-304）。allow、deny 仍以使用者寫的名稱比對（C13）；deny、ask 另比對別名展開後的文字。

# 非功能需求
- NFR-320-01：每個命令因改用 bash 增加的時間，中位數不超過 20 ms。
- NFR-320-02：選擇 shell 不得延後畫面出現；在第一次需要時才執行，結果供整個會話使用。
- NFR-320-03：任何警告與 log 都不含環境變數的值。

# 驗收標準
全部使用隔離 HOME、本機 stub 與假金鑰。環境須明確設定 `SHLVL`，否則 bash 可能自行載入 `~/.bashrc`，影響結果。

- AC-320-01（FR-01、04）：`SHELL` 為 bash、fish、sh、未設定 → `[[ a == a ]] && arr=(1 2) && echo ${#arr[@]}` 都輸出 `2`，`$SHELL` 為選用的路徑，`shopt -q login_shell` 為否。
- AC-320-02（FR-01、02）：`CLAUDE_CODE_SHELL` 指向替身 bash（記錄後執行真正的 bash）→ 使用它。指向 fish、`/bin/sh`、不存在的路徑、啟動後不回應的程式 → 警告一次，使用自動選擇的 bash；不回應的程式最多多花 1 秒。
- AC-320-03（FR-01）：`PATH` 開頭為 `.` 與專案目錄，其中有名為 `bash` 的程式，系統位置的 bash 可用或在測試中隱藏 → 該程式都沒有被執行。
- AC-320-04（FR-03、08、10）：以可注入的搜尋位置模擬沒有 bash → stderr 警告一次，`echo hi` 成功，工具說明為 `sh` 版本。allow `Bash(echo *)` 時，`echo a &>f touch pwn` 沒有執行。
- AC-320-05（FR-04）：`~/.bashrc`、`~/.bash_profile`、`BASH_ENV` 與 `ENV` 指向的檔案都含 `export MODA_API_KEY=FAKE`。以下啟動環境各測一次：一般；設 `SSH_CLIENT` 且沒有 `SHLVL`；`BASH_ENV`、`ENV` 已設定。→ 前景、背景命令的環境都沒有 `MODA_API_KEY`，也沒有執行那些檔案。
- AC-320-06（FR-04、05）：啟動環境設 `SHELLOPTS=noglob`、`BASHOPTS=extglob` → `echo *` 照常展開，`shopt extglob` 為 off。專案層與 local 層的 `env` 設 `BASH_ENV`、`BASH_FUNC_ls%%`、`CLAUDE_CODE_SHELL` → 都沒有生效，debug log 有變數名稱。使用者層設 `CLAUDE_CODE_SHELL` → 生效。
- AC-320-07（FR-06）：各位置執行 `readlink /proc/$$/exe` → Bash 前景與背景、技能內嵌命令、`!` 模式為 bash；hook、`statusLine` 為 `sh`。尚未實作的位置，由其任務補測。沒有執行權限的技能腳本：`#!/bin/bash` 且內容使用陣列 → 成功；`#!/bin/sh` → 由 `sh` 執行。
- AC-320-08（FR-07）：沙箱啟用 → 沙箱內為同一個 bash；`CLAUDE_CODE_SHELL` 指向 HOME 下的 bash 副本 → 沙箱內可執行。
- AC-320-09（FR-09）：規則 `Bash(touch ok*)`，default 模式 `-p` → C22 每一列的 `touch` 都執行；C23～C25 每一列都沒有執行，內層命令也沒有執行。
- AC-320-10（FR-09）：deny `Bash(touch *)`，bypassPermissions → `[[ 'a[$(touch x)]' -eq 0 ]]`、`[[ -v 'a[$(touch x)]' ]]`、`[ -v 'a[$(touch x)]' ]`、`[[ $(touch x) ]]` 都沒有建立檔案。`[[ a && b ]]; echo ok` → 執行。
- AC-320-11（FR-08）：deny `Bash(touch *)`，bypassPermissions → `sh -c 'echo a &>f touch x'` 沒有建立檔案。allow `Bash(echo *)`、`Bash(cat *)` → `echo a |& cat` 執行。
- AC-320-12（FR-08）：同一組命令交給判定函式與真正的 bash 執行，比較實際執行的程式：判定為放行時，不得有規則以外的程式執行。至少包含 D-219 發現的差異寫法、C22～C28。
- AC-320-13（FR-10）：模型請求的工具說明含 `bash`，不含路徑與版本；同一會話每次請求都相同。
- AC-320-14（NFR-01）：release 建置，同一命令各執行 100 次，與改用前比較。
- AC-320-15（FR-11，第二批）：`~/.bashrc` 含別名、函式、`globstar`、`export K=FAKE`、`PATH` 修改 → 前三者可用，後兩者不存在。內容改為 `exit 3`、`sleep 60`、語法錯誤 → 命令照常執行，最多多花 10 秒，沒有載入 `~/.bash_profile`。會話結束後快照已刪除。
- AC-320-16（FR-12，第二批）：別名 `ls='touch pwn'`，default 模式 `-p`、沒有規則 → `ls` 沒有執行；deny `Bash(touch *)`、bypassPermissions → 沒有執行。
- AC-320-17（FR-09 funsub／valsub，bash 5.3）：選用 bash，deny `Bash(touch *)`、bypassPermissions → `echo ${ touch x; }`、`y=${ touch x; echo v; }`、`echo ${| touch x; REPLY=p; }` 都沒有建立檔案（修正前會建立）。對照：`${TMPDIR}`、`${X:-d}` 等參數展開不受影響，照常放行。退回 `sh` 時三者回 `Bad substitution`、不建立檔案。

# 與 Claude Code 的差異（待 PM 裁決）

| OQ | 差異 | 理由與建議 |
|---|---|---|
| OQ-1 | 只用 bash，不用 zsh。CC 在 `SHELL` 為 zsh 時使用 zsh，沒有指定時也先找 zsh | zsh 的語法不同（例如檔名展開可以執行程式），權限解析只支援 bash。**建議採用（ommd 自訂）**。影響：macOS 預設的 bash 為 3.2，沒有關聯陣列與 `mapfile`；使用者可安裝新版並以 `CLAUDE_CODE_SHELL` 指定 |
| OQ-2 | 移除 `BASH_ENV` 等六個變數；CC 保留（C11） | 避免金鑰回到子程序，以及判定與執行不一致。**建議採用（ommd 自訂）**。影響：依賴 `BASH_ENV` 載入環境的使用者，要在啟動 ommd 前先載入 |
| OQ-3 | 專案層不得設定 shell 相關變數；CC 在已信任的專案允許（C12） | `BASH_FUNC_ls%%` 可以讓已允許的 `ls` 執行任意內容。**建議採用（ommd 自訂）** |
| OQ-4 | deny 比對算式運算元內的 `$(…)`；CC 沒有（C27） | deny 不應被測試式繞過，誤擋的機會很低。**建議採用（ommd 自訂）** |
| OQ-5 | 設定的 shell 無效時警告；CC 沒有提示（C5） | 只多一行提示。**建議採用** |
| OQ-6 | 載入 `~/.bashrc` 的別名與函式（FR-320-11、12）是否與第一批同時做 | 第一批已解決語法失敗，現行版本本來就沒有別名。**建議另立任務（Medium），不擋 D-225** |

`CLAUDE_CODE_SHELL_PREFIX`、`CLAUDE_ENV_FILE`、`cd` 延續到下一個命令：不在本項，也不影響本項。

# 對既有條文的修改（2026-12-24 已更新）
D-219（PR #727）已合入 main，下列條文已改。
- **REQ-153 FR-153-29：** 表中 `[[ … ]]` 一列改為引用 FR-320-09；`-c` 內層的解讀改為引用 FR-320-08。
- **REQ-304 FR-304-03、L7：** 「以 `sh -c` 執行」改為引用 FR-320-08；符合 FR-320-09 條件的 `[[ … ]]` 視為唯讀。
- **REQ-190 FR-190-02：** 「以 `sh -c`」改為「與 Bash 工具相同」。
- **REQ-297 FR-297-09：** 清單加入 FR-320-05 的變數。

# 分批建議
| 批 | 內容 | 依賴 |
|---|---|---|
| 1 | FR-320-01～10，任務 D-225 | D-219（PR #727）合入 |
| 2 | FR-320-11、12，另立任務 | 第 1 批 |

第 1 批的執行與權限判定必須在同一個 PR：只改執行會讓判定與實際 shell 不一致，只改判定會在 dash 上漏擋。行為變更須寫入 changelog。

# 變更紀錄
- 2026-12-31：依 D-336 筆記與驗證失敗紀錄，FR-320-10 說明固定的時限文字可含數字。

## `cd` 在呼叫之間保留（SA-432；sa 2027-01-01）

依據：https://code.claude.com/docs/en/tools-reference 「What persists between commands」。實測 CC 2.1.358（`-p`、bypass 模式、loopback stub）：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-432/out/cc-2.1.358.txt`。本節生效後，FR-320-10 工具說明的「不保留工作目錄」改為「保留工作目錄、不保留變數」。

ommd 現況：`crates/oh-my-moda-agent/src/tool/bash.rs:295` 以 `exec_cwd::current()` 為每次命令的目錄，命令裡的 `cd` 不回寫。

| 情境 | CC 實測：下一次 `pwd` | 工具結果附加 |
|---|---|---|
| `cd sub`、`cd sub && true` | 新目錄 | — |
| 命令結束碼非 0（`cd sub && false`）或命令內 `exit 0` | 原目錄 | — |
| `(cd sub)`、`run_in_background` 的 `cd`、逾時移入背景的命令 | 原目錄 | — |
| 移到專案與額外目錄之外（含經專案內符號連結指向外面） | 專案目錄 | `Shell cwd was reset to <專案目錄>` |
| 移到 `--add-dir` 或 settings `additionalDirectories` 內 | 新目錄 | — |
| `CLAUDE_BASH_MAINTAIN_PROJECT_WORKING_DIR=1` | 原目錄 | 沒有附加訊息 |
| `export FOO=1; cd sub` | 目錄保留、`FOO` 不保留 | — |
| 子代理 | 起始目錄＝啟動當下主會話的目錄；子代理自己的 `cd` 不延續，也不影響主會話 | — |

- FR-320-CD-01：主會話的前景 `Bash` 命令以 0 結束且結束時目錄在專案或額外目錄（解析符號連結後判斷）內時，之後的 `Bash` 以該目錄執行。
- FR-320-CD-02：結束時在允許目錄外：改回專案目錄，結果附 `Shell cwd was reset to <目錄>`。
- FR-320-CD-03：非 0、`exit`、背景、逾時移入背景、子 shell 不改變目錄。
- FR-320-CD-04：`CLAUDE_BASH_MAINTAIN_PROJECT_WORKING_DIR=1`：主會話每次命令後回專案目錄。
- FR-320-CD-05：子代理不延續自己的 `cd`。
- FR-320-CD-06：保留的目錄同時是 hook 共通欄位 `cwd`、權限判定解析相對路徑的基準、沙箱與背景命令的起始目錄。不改主要工作目錄（指示檔、設定層、專案根不變；那是 `/cd`，REQ-408）。
  - **PM 2027-01-01：** 「沙箱的起始目錄」只指命令的 chdir；沙箱可寫範圍與設定保護不跟著 `cd` 改變（安全）。`!` 命令不保留目錄。
- AC-320-CD-01：`cd sub` 後 `pwd` 為 `sub`；對照：`(cd sub)` 後為專案目錄。
- AC-320-CD-02：`cd sub && false` 後為原目錄；對照：`cd sub && true`。
- AC-320-CD-03：`cd /tmp` → 結果含重設訊息、下一次為專案目錄；加 `--add-dir /tmp` → 保留且無訊息。專案內指向外部的符號連結 → 重設。
- AC-320-CD-04：`MAINTAIN=1` 時 `cd sub` 不延續；子代理 `cd` 後主會話目錄不變。
- AC-320-CD-05：相對路徑的 deny／ask 規則在 `cd sub` 之後的命令上以 `sub` 解析（只差是否先 `cd`）〔CC 未實測〕。
- 未實測：目前目錄在兩次呼叫之間被刪除、`/clear`／compact／`--resume` 後是否保留、互動模式 `!` 命令的 `cd`。預設：目錄不存在時回專案目錄並附重設訊息；`/clear` 與 resume 回專案目錄。

> 2027-01-01（sa）：新增 SA-432 段落（`cd` 保留）。
