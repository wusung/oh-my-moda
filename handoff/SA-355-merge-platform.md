**Task ID:** SA-355
**PR:** #963 https://github.com/wusung/oh-my-moda/pull/963
**分支：** SA-355-swe-20262596
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262596
**Head：** 051387f8f416cd2e9a9d46a775f4083300950417
**標題：** SA-355: Bash 不再詢問與切換 auto 模式（B2b）
**開立：** task_pr.py 2026-12-29 12:55:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-355（B2b，High，v0.12.0）
分支: SA-355-swe-20262596
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262596
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-355-swe-20262596.md

git log --oneline main..HEAD:
051387f8f SA-355: 唯讀子命令的案例改在效果檢查後驗證
3aa9f51c1 Revert "SA-355: 唯讀命令不產生不再詢問規則"
8759a738a SA-355: 唯讀命令不產生不再詢問規則
727152f9e SA-355: 補規則表兩個案例
32704a0ec SA-355: 文件小修正
f51a59962 Merge branch 'main' into SA-355-swe-20262596
1174b768d SA-355: 修正斷言訊息中的 {bad 被當成 format 位置
367f2fc90 SA-355: 修正 sa355_bash_rules.rs 編譯錯誤、還原 SA-355.md 並補新一節、usage.md 補 Bash B2b 章節
cb25e1329 SA-355: 文件（docs/notes/swe/SA-355.md）
878f1a925 SA-355: 修正 sa355_bash_rules.rs write_raw 傳入 &sb（編譯不過）
52c4cf782 SA-355: auto 選項在 fail-closed 時不提供；{bad 測試拆為啟動前與選單出現後兩案例
e86ae87b9 SA-355: {bad 測試只斷言內容不變與照樣執行（解析失敗時警告由 fail-closed 機制顯示）
31984ef5d SA-355: 審查修正：反向斷言改正、真實重新啟動、子目錄與 worktree、串接與 2>&1 不詢問、唯讀目錄、{bad 不覆寫、保留其他欄位；分類器請求改用 stub 的請求列表；批次寫檔單元測試
d65a902b2 SA-355: 整合測試（Bash 不再詢問、外部 cd、注入寫法、auto 模式）
a023a76e2 SA-355: $HOME 之後含引號或反斜線的 cd 不提供（$HOME/".." 實際是上一層）
fa22d52e3 SA-355: 測試 cd $HOME 規則真的放行；含空白的目錄名（引號內的目錄用去引號後的路徑判定）
734f99365 SA-355: 選項文字測試（多條規則、去掉 Bash() 包裝）
f9b822fca SA-355: 外部 cd 存精確規則 Bash(cd <原文>)，不存 Read；相對路徑指到外部不提供
93ba8c8a9 SA-355: 測試判定傳入 Place（外部 cd 的 Read 規則才會生效）；sort、uniq 移到不提供；補寫檔變化性質測試
53bdf509b SA-355: 修正 bash_files.rs 多餘的大括號
85eb909e3 SA-355: 寫檔判定只看程式（規則為 程式 …*，會涵蓋之後的引數）；sort、uniq 不提供
512282ac7 SA-355: 審查修正：移除重複 mod tests、寫檔判定依引數（uniq a b、sort -o）、OFFERED 預期值改為切片、補 xargs／nohup／sudo 與 find 對照
45d6d8254 SA-355: 審查修正：完整命令清單改用 is_shell／find_wrapper、sed 不提供、寫入程式用命令表、引數不含 /、環境變數值限一般字元、home 由參數傳入、auto 須畫面命令可判斷
484b2fb9d SA-355: 完整命令清單補上 bash（bash -c 不存 bash *）
55297a9a1 SA-355: 核准選單的 Bash「不再詢問」（多條規則一次存）與「切換 auto 模式」
f0e35189f SA-355: Bash 不再詢問的規則產生（suggest）與多條規則一次寫檔（add_allows）

改了哪些檔與原因：
- crates/oh-my-moda-config/src/permission_rules/bash/suggest.rs：新模組，產生 Bash「不再詢問」的候選規則（REQ-316 FR-316-13），支援外部 cd 精確規則、唯讀命令排除、寫入程式拒絕等。
- crates/oh-my-moda-config/src/permission_rules/bash/suggest/tests.rs：suggest 單元測試（25 測試），涵蓋規則表每一格（AC-316-11）。
- crates/oh-my-moda-config/src/permission/bash_files.rs：新增 read_only 判定（後退回，見下）。
- crates/oh-my-moda-config/src/permission_rules/bash.rs：auto_offered 在 fail-closed 時回 false，切換 auto 只在 Manual/AcceptEdits、未停用、非子代理時提供。
- crates/oh-my-moda-agent/src/loop_/offers.rs：Answer::SaveRule(Vec<String>) 多條規則一次寫檔；Answer::AutoMode 切換 auto 模式。
- crates/oh-my-moda-agent/src/loop_/offers/tests.rs：auto_option_is_not_offered_when_fail_closed 單元測試。
- crates/oh-my-moda-config/src/local_rules.rs：add_allows 一次驗證全部規則、一次寫入（all-or-nothing）。
- crates/oh-my-moda-config/src/local_rules/tests.rs：批次寫檔單元測試。
- crates/oh-my-moda-cli/tests/it/sa355_bash_rules.rs：整合測試（AC-316-11～14，附加命令、對照組、外部 cd、{bad}、唯讀目錄、重新啟動）。
- crates/oh-my-moda-cli/tests/it/sa355_auto_mode.rs：整合測試（auto 模式切換、狀態列、disableAutoMode 對照組）。
- crates/oh-my-moda-cli/tests/it/main.rs：依字母序登記 sa355_auto_mode、sa355_bash_rules。
- docs/usage.md：補 Bash「不再詢問」與切換 auto 模式章節（v0.12.0 起）。
- docs/notes/swe/SA-355.md：筆記還原並追加新一節。
- handoff/SA-355-swe-20262596.md：Reply 與 AC-316-11 對照表、測試 run 編號。
- 併入 main 後的回歸測試：已清，不需再合併 main。

驗收條件（全部通過）：
- cli sa355_: 37 passed, 0 failed (run 52445732101)
- cli d184_: 31 passed, 0 failed (run 52445973123)
- cli d219_: 18 passed, 0 failed (run 52446233858)
- agent --lib offers: 20 passed, 0 failed (run 52446449019)
- agent --lib approval_prompt: 40 passed, 0 failed (run 52448807741)
- config --lib local_rules: 17 passed, 0 failed (run 52449859609)
- config --lib bash: 128 passed, 0 failed (run 52449032878)
- config --lib suggest: 25 passed, 0 failed (run 52452024534)
- module_lint: OK 1262

B3（修改規則、tab to amend）未做，說明已寫進 PR。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #963 27b64c8c33af05697e2de435240b506af69225cc（pr_merge.py）
