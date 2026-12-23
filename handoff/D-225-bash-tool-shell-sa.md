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
