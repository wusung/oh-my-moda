**Task ID:** SA-362
**PR:** #1232 https://github.com/wusung/oh-my-moda/pull/1232
**分支：** SA-362-swe-20263039
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-362-swe-20263039
**Head：** 376b3011193476b8b1859c669fd1446442a84aa5
**標題：** 修正 Bash 工具載入 ~/.bashrc 別名與函式快照的五項審查缺失
**開立：** task_pr.py 2027-01-02 10:05:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-362
分支: SA-362-swe-20263039
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-362-swe-20263039
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-362-swe-20263049.md

## git log --oneline main..HEAD
376b301119 SA-362: Bash 無適用規則時改為詢問而非 Unmatched
43edb17ea0 SA-362: 修復 function_name 對 declare -f 輸出格式的解析
c5a7deba14 SA-362: Bash judge 對別名/函式首詞改為詢問而非 Unmatched
fd7a73068e SA-362: 添加 sa362 測試 panic 診斷（匹配 KEEP_RE）
dc27ec6f1a SA-362: 添加 sa362 測試失敗診斷訊息
fed025820b SA-362: 添加 sa362 測試 panic 診斷
d925f6dc78 SA-362: 新增 sa362 測試除錯輸出
fa101a7076 SA-362: 修正 sa362 測試中 env 被移動後借用錯誤
66c65f4123 SA-362: 修正 sa362 測試中 env 借用錯誤
88912ef745 SA-362: 隔離 accepted-programs 對 sa362 測試的干擾
d95b1cc772 SA-362: 修正測試中 denyInsteadOfPrompting JSON 欄位名稱
846c62dc79 SA-362: 修正 GitHub Runner 編譯錯誤（readonly 與 snapshot）
1966eecebd SA-362: 修正 Bash 工具載入 ~/.bashrc 別名與函式快照的五項審查缺失
74dc467ad6 SA-362: Bash 工具載入 ~/.bashrc 別名與函式快照

## 改了哪些檔與原因
- crates/oh-my-moda-config/src/shell/snapshot.rs：快照檔建立私有目錄（0700）並以 create_new 建立，建立時即 0600，避免符號連結攻擊與 TOCTOU；新增 functions 欄位記錄 declare -f 解析出的函式名稱；修復 function_name 對 `ls () {` 格式的解析。
- crates/oh-my-moda-config/src/permission_rules/bash.rs：deny/ask 另比對每個簡單命令別名展開後的命令名（支援別名鏈、最多 10 層、避免迴圈）；允許清單為空時 Bash 命令改為 Ask 而非 Unmatched，避免別名/函式繞過唯讀判定直接放行。
- crates/oh-my-moda-config/src/permission/readonly.rs：別名或函式名稱不得被判定為唯讀，直接回錯不放行（AC-320-16）。
- crates/oh-my-moda-cli/tests/it/sa362_bash_bashrc_snapshot.rs：改用 alias ls='touch pwn'（lead 要求照條文）；新增 ac16_function_not_executed_without_rule（ls() { touch pwn; }）；設定 OMMD_ACCEPT_PROGRAM_DATA_FILE 隔離 accepted-programs 干擾；修正 denyInsteadOfPrompting JSON 欄位名稱（駝峰）。
- crates/oh-my-moda-cli/tests/it/d225_bash_shell.rs：ac05 重構—.bashrc 僅放 alias/function/shopt，副作用（寫檔、匯出金鑰）移至其他啟動檔，修正 CI 由綠轉紅。
- docs/usage.md：D-225 段落改「第一次需要時會載入一次 ~/.bashrc」，新增 SA-362 段落；皆在 worktree 內 docs/。
- docs/notes/swe/SA-362.md（新建）：記錄結果、根因與教訓。

## 驗收條件
- AC-320-15：別名、函式可用；export 與 PATH 不帶入；globstar 選項載入；不載入 ~/.bash_profile；.bashrc 為 exit 3 或語法錯誤時命令仍照常執行，不改用 login shell。
- AC-320-16：別名 `ls='touch pwn'`、函式 `ls() { touch pwn; }`、無適用規則時 `ls` 不被執行；別名/函式名稱不得被當成唯讀命令放行；deny `Bash(touch *)`、bypassPermissions 時別名展開後的 `touch pwn` 被擋下。
- `quick_test.py test oh-my-moda-cli sa362_`：QUICK PASS，6 項全部通過。
- `quick_test.py check oh-my-moda-config`：QUICK PASS local。
- `quick_test.py check oh-my-moda-agent --lib`：QUICK PASS local。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**暫緩合併：** lead 審查不通過，見 SA-362-swe-20263039.md 最後一節（2027-01-02）
