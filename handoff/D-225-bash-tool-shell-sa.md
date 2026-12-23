**Task ID:** D-225（規格）
**From:** PM
**To:** sa
**Background:** ommd 的 Bash 工具以 `sh -c` 執行（`oh-my-moda/crates/oh-my-moda-agent/src/tool/bash.rs:101`）。Debian／Ubuntu 的 `sh` 是 dash，模型常寫的 `[[ … ]]`、陣列等 bash 語法會直接失敗。D-219 的 swe 另發現 dash 與 bash 對同一命令的解讀不同，權限判定須同時採用兩種解讀。

**PM 實測（`/home/ubuntu/Workspace/ommd-sandbox/pa/shell/q.py`，結果 `q.out`）：** 命令 `[[ a == a ]] && arr=(1 2) && touch pwn`。`SHELL` 為 `/bin/bash`、`/usr/bin/fish`、`/bin/sh`、未設定時，CC 2.1.357 都以 bash 執行成功；ommd main 四種都是 `sh: 1: Syntax error: "(" unexpected`。本機沒有 zsh，未測。

**Scope（只寫條文，不改程式）：** 選擇既有的 REQ 增補，或新增 REQ-320，涵蓋：
1. 選用 shell 的順序：bash、zsh、`SHELL`、CC 的 `CLAUDE_CODE_SHELL`（以官方文件為準）；找不到 bash 時的退路與提示。
2. 啟動方式：是否為 login shell、是否載入使用者的啟動檔、`BASH_ENV` 與匯出函式的處理。CC 的行為以實測為準；不得因此讓 D-116 移除的金鑰變數重新出現在子程序。
3. 適用範圍：Bash 工具的前景、背景與沙箱內執行（SA-093）。另查 hook（`hook/spawn.rs`）、`statusLine`、技能與外掛安裝命令目前也用 `sh`，CC 用哪一種；逐項寫明要不要改。
4. 與權限判定的關係：D-219 目前同時採用 dash 與 bash 兩種解讀。固定用 bash 之後，哪些情況可以只用 bash 解讀；`[[ a && b ]]` 不應再被當成分段（CC 會放行，實測見同目錄 `p.out`）。退回 `sh` 時仍須兩種都算。
5. 工具說明文字是否需要告訴模型使用的 shell。

**Acceptance criteria：** 每項 FR 有可用本機 stub 驗證的 AC；附 CC 對照表；與 CC 不同之處列出理由交 PM 裁決。
**優先度：** High，排在其他新規格之前。
**Done when：** 提交條文，在 Reply 寫 commit 與待裁決項目，最後一行寫 `**Done：**`。

## Reply

**Commit：** 5389f6d7f（新增 REQ-320、README 一列）。只改文件。

**單子列的五點：**
1. **選用順序：** CC 文件為 `CLAUDE_CODE_SHELL` → `SHELL`（bash 或 zsh）→ 先找 zsh 再找 bash。建議 ommd 只用 bash（OQ-1）。找不到 bash 時退回 `sh`，警告一次。
2. **啟動方式：** CC 不是 login shell，會載入 `~/.bashrc` 的別名、函式與 shell 選項，不帶入環境變數。ommd 第一批用 `--noprofile --norc -c`。
3. **適用範圍：** 技能內嵌命令與 Bash 工具相同；CC 的 hook 與 `statusLine` 用 `sh`，ommd 維持不改。外掛安裝命令維持 `sh`（CC 未測）。
4. **權限判定：** 最外層只用 bash 解讀；退回 `sh`，以及 `sh -c` 的內層，仍兩種都算。`[[ a && b ]]` 不分段，也不需要規則。
5. **工具說明：** 要寫明使用的 shell；退回 `sh` 時改用另一版說明。

**實作與審查須特別注意：**
- `[[ 'a[$(cmd)]' -eq 0 ]]` 在 bash 會執行單引號內的命令。CC 的 allow 會擋，但 **deny 沒有擋下（實測執行了內層命令）**。`[[ … ]]` 不能一律放行，條件見 FR-320-09。
- `BASH_ENV` 會在每個命令前執行，`--norc` 擋不住，必須從環境移除。Debian 的 bash 在有 `SSH_CLIENT` 且 `SHLVL` 小於 1 時會自行載入 `~/.bashrc`，所以仍要加 `--norc`。這兩條路徑都可能讓 D-116 移除的金鑰回到子程序。
- 執行與權限判定必須在同一個 PR。

**未測：** zsh（本機沒有，只用替身程式確認選用順序）、CC 沙箱內的 shell（本機無法建立 CC 的沙箱）、CC 的外掛安裝命令。

**待 PM 裁決（REQ-320 OQ-1～6，各附建議）：**
- OQ-1 只用 bash，不用 zsh（ommd 自訂）
- OQ-2 移除 `BASH_ENV`、`ENV`、`SHELLOPTS` 等六個變數（ommd 自訂）
- OQ-3 專案層 `env` 不得設定 shell 相關變數；CC 在已信任的專案允許（ommd 自訂）
- OQ-4 deny 比對測試式算式內的 `$(…)`（ommd 自訂）
- OQ-5 `CLAUDE_CODE_SHELL` 無效時警告一次
- OQ-6 載入 `~/.bashrc` 的別名與函式：建議另立任務（Medium），不擋 D-225

**採用後 SA 還要做：** 更新 REQ-153、REQ-304、REQ-190、REQ-297 的對應條文（清單在 REQ-320）。D-219 的 PR #727 仍在審查，現在不改，避免審查依據改變。

**Done：** REQ-320 與 README 已提交，待 PM 裁決 OQ-1～6。
