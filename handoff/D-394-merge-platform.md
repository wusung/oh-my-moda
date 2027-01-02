**Task ID:** D-394
**PR:** #1201 https://github.com/wusung/oh-my-moda/pull/1201
**分支：** D-394-swe-20262844
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-394-swe-20262844
**Head：** 8cee3ea996f3145cc595bbac738a95a3b4140f43
**標題：** Glob *.txt 遞迴比對子目錄，對齊 Claude Code
**開立：** task_pr.py 2027-01-01 16:32:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-394 swe-20262928：PR #1201 因與 main 衝突退回，重推修正

Task ID: D-394（swe-20262928）
分支: D-394-swe-20262844
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-394-swe-20262844

本次修正與原因：
- PR #1201 與 main 衝突（head de420f7188，HEAD..main 約百餘 commit），merge-guard 擋下合併；退回原因歸類為實作缺陷（handoff/D-394-verify-fail.md）。
- 在 worktree 內 git merge main（不 rebase、不 force），解決 oh-my-moda/crates/oh-my-moda-agent/src/tool/glob.rs 與 glob/tests.rs 的衝突：保留 main 的 path／sort/limit／依 mtime 排序／100 筆上限與 hint 機制，並保留 D-394 核心行為——無 path 且不含 / 的樣式前綴 **/，使 *.txt 等同 **/*.txt 遞迴比對子目錄，對標 Claude Code（REQ-250 FR-250-05-05、AC-250-05-04）。
- glob/tests.rs：合併 D-394 遞迴比對測試與 main 的 path/排序/上限測試。
- docs/notes/swe/D-394.md：補寫 2027-01-01 swe-20262928 修正筆記（結果、根因、教訓）。
- 未實作項目：無。退回原因僅為分支與 main 衝突；glob 行為修正已在 de420f7188 完成，本輪不新增其他功能。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-394-swe-20262844 log --oneline main..HEAD：
8cee3ea996 D-394: merge main 解決 PR #1201 與 main 衝突；保留 *.txt 等同 **/*.txt 遞迴比對
de420f7188 D-394: Glob *.txt 遞迴比對子目錄，對齊 Claude Code

驗收條件：
- *.txt 列出任何深度的符合檔（頂層、子目錄、深層、隱藏檔），不列副檔名不符的檔。
- sub/*.txt 只比該層，不列深層。
- path 參數、sort/limit 回 InputValidationError、依 mtime 排序、100 筆上限與 hint 與 main 行為一致。
- cargo check -p oh-my-moda-agent --tests：QUICK PASS（GitHub run 53113054463）。
- cargo test -p oh-my-moda-agent glob::：8 passed（GitHub run 53113305947）。
- module_lint：baseline 不變（glob.rs 未超標，glob/tests.rs 為測試檔，src 內測試區塊僅一行）。

TASKPR OPEN

**已合入：** PR #1201 95de0ebf133bb943a28338426930a4ed3b2507eb（pr_merge.py）
