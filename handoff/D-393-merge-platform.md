**Task ID:** D-393
**PR:** #1199 https://github.com/wusung/oh-my-moda/pull/1199
**分支：** D-393-swe-20262842
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-393-swe-20262842
**Head：** 4eab1d5410c39ac902e4916bcacb8dc0f470dce0
**標題：** Grep 尊重 -i 與 head_limit，補齊 offset/-A/-B/-C/-n/-o/multiline 並修正截斷誤報
**開立：** task_pr.py 2027-01-01 13:28:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-393
分支：D-393-swe-20262842
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-393-swe-20262842
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-393-swe-20262902.md
（相關：D-393-lead.md、D-393-merge-platform.md）

## 本次修正（重推，同一張 PR #1199 更新）

`git log --oneline main..HEAD`：
4eab1d5410 D-393: 補寫 swe-20262902 修正筆記（確認 grep.rs 已完整實作 Grep -i/head_limit/offset/-A/-B/-C/-n/-o/multiline 與 param.rs 登記）
74bfdb65b6 D-393: 合併 main 進 D-393-swe-20262842，解決 PR #1199 與 main 的合併衝突（permission_rules/param.rs：保留 grep 欄位完整清單，並保留 main 端的 param 測試模組）
104cca7a25 D-393: 移除合併後重複的 pub mod param（main 與本分支均加入，導致 E0428 重複定義）
96f2e7a078 D-393: 註記 swe-20262892 重推筆記（結果／根因／教訓，引用 D-393-verify-fail.md）
3eefee5c84 D-393: 合併 main 進 D-393-swe-20262842，解決 PR #1199 與 main 的合併衝突（permission_rules/param.rs：保留 grep 欄位完整清單，並保留 main 端的 param 測試模組）
0056a1f4aa D-393: Grep 尊重 -i 與 head_limit，補齊 offset/-A/-B/-C/-n/-o/multiline 並修正截斷誤報
7916aca27a D-393: Grep 尊重 head_limit 與 -i（case_insensitive）

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-agent/src/tool/grep.rs：input_schema 將 `case_insensitive` 改為 CC 規格的 `-i`（boolean）並加入 `additionalProperties: false`；新增 head_limit、offset、-A/-B/-C/context、-n、-o、multiline 欄位；search_bytes 改為先比對再判斷上限，僅在確實還有更多結果時才附截斷提示，提示說明以 offset 取得其餘結果（避免剛好達上限時的誤報）；全域分頁跨檔套用 offset 與 head_limit；負數/非整數 head_limit/offset/context 回錯誤而不 panic。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/grep/tests.rs：補 -i、offset、-o、-A/-B/-C/context、multiline、剛好達上限不附提示、無效 head_limit 回錯誤等測試，共 25 支 grep 測試全過。
- oh-my-moda/crates/oh-my-moda-config/src/permission_rules/param.rs：新增模組並登記 grep 欄位 head_limit、-i、offset、-A、-B、-C、context、-n、-o、multiline（與 main 端合併後保留完整清單）。
- oh-my-moda/crates/oh-my-moda-config/src/permission_rules.rs：新增 `pub mod param;`（合併後移除重複宣告）。
- docs/notes/swe/D-393.md：尾部加 `## 2027-01-01 swe-20262902` 節（結果／根因／教訓，引用 D-393-verify-fail.md）。

本次重推原因：前輪修正已 commit 但未推送（GitHub PR #1199 head 仍停留 7916aca27a，驗收在舊碼上失敗），且本地分支與 main 分叉，故以 `git merge main` 解決分叉並修正合併後的重複定義，再重推同一張 PR。

## 驗收條件
- AC-250-06-01（head_limit 上限 + 行號）：PASS（grep_head_limit_limits_results_with_line_numbers 等）
- AC-250-06-02（-i 不區分大小寫）：PASS（grep_case_insensitive_matches）
- module_lint.py：MODULE-LINT OK（baseline 未調高）
- cargo check -p oh-my-moda-agent -p oh-my-moda-config --tests：exit 0（已本機驗證）
- cargo test -p oh-my-moda-agent --lib grep：25 passed，0 failed（已本機驗證）

依 D-393-lead.md：完成後通知 lead 審查；重推與解除暫緩合併由 lead 處理，不合併、不直接執行 gh。

**暫緩合併：** lead 審查退回：PR 1 範圍未完成、參數名稱錯誤（見 D-393-lead.md）；補齊並經 lead 審查通過後移除本行
