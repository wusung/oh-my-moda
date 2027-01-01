**Task ID:** D-393
**PR:** #1199 https://github.com/wusung/oh-my-moda/pull/1199
**分支：** D-393-swe-20262842
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-393-swe-20262842
**Head：** 0056a1f4aaf0d73e36ae75bf8e26eef0548e4697
**標題：** Grep 尊重 -i 與 head_limit，補齊 offset/-A/-B/-C/-n/-o/multiline 並修正截斷誤報
**開立：** task_pr.py 2027-01-01 11:27:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-393
分支：D-393-swe-20262842
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-393-swe-20262842
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-393-verify-fail.md
（相關：D-393-lead.md、D-393-merge-platform.md）

## 本次修正（重推，同一張 PR #1199 更新）

`git log --oneline main..HEAD`：
0056a1f4aa D-393: Grep 尊重 -i 與 head_limit，補齊 offset/-A/-B/-C/-n/-o/multiline 並修正截斷誤報
7916aca27a D-393: Grep 尊重 head_limit 與 -i（case_insensitive）

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-agent/src/tool/grep.rs：input_schema 將 `case_insensitive` 改為 CC 規格的 `-i`（boolean）並加入 `additionalProperties: false`；新增 head_limit、offset、-A/-B/-C/context、-n、-o、multiline 欄位；search_bytes 改為先比對再判斷上限，僅在確實還有更多結果時才附截斷提示，提示說明以 offset 取得其餘結果（避免剛好達上限時的誤報）；全域分頁跨檔套用 offset 與 head_limit；負數/非整數 head_limit/offset/context 回錯誤而不 panic。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/grep/tests.rs：補 11 支測試（-i、offset、-o、-A/-B/-C/context、multiline、剛好達上限不附提示、無效 head_limit 回錯誤），共 25 支 grep 測試全過。
- oh-my-moda/crates/oh-my-moda-config/src/permission_rules/param.rs（新增於 worktree，並註冊 grep 欄位）：head_limit、-i、offset、-A、-B、-C、context、-n、-o、multiline。
- oh-my-moda/crates/oh-my-moda-config/src/permission_rules.rs：新增 `pub mod param;`。
- docs/notes/swe/D-393.md：尾部加 `## 2027-01-01 swe-20262873` 節（結果／根因／教訓）。

## 驗收條件
- AC-250-06-01（head_limit 上限 + 行號）：PASS（grep_head_limit_limits_results_with_line_numbers 等）
- AC-250-06-02（-i 不區分大小寫）：PASS（grep_case_insensitive_matches）
- module_lint.py：MODULE-LINT OK（baseline 未調高）
- cargo check -p oh-my-moda-agent -p oh-my-moda-config --tests：exit 0
- cargo test -p oh-my-moda-agent --lib grep：25 passed，0 failed
- quick_test.py test oh-my-moda-agent grep（GitHub）：QUICK PASS，0 失敗

依 D-393-lead.md：完成後通知 lead 審查；重推與解除暫緩合併由 lead 處理，不合併、不直接執行 gh。

**暫緩合併：** lead 審查退回：PR 1 範圍未完成、參數名稱錯誤（見 D-393-lead.md）；補齊並經 lead 審查通過後移除本行
