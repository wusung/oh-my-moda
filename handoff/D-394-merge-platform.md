**Task ID:** D-394
**PR:** #1201 https://github.com/wusung/oh-my-moda/pull/1201
**分支：** D-394-swe-20262844
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-394-swe-20262844
**Head：** de420f7188d7d1493c3686ca908eb43092fac4e6
**標題：** Glob *.txt 遞迴比對子目錄，對齊 Claude Code
**開立：** task_pr.py 2027-01-01 09:20:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-394：Glob 的 `*.txt` 不遞迴比對子目錄，Claude Code 會遞迴。改為 `*.txt` 等同 `**/*.txt`，列出任何深度的符合檔，對齊 REQ-250 FR-250-05-05 與 AC-250-05-04。

變更：
- crates/oh-my-moda-agent/src/tool/glob.rs：pattern 不含 '/' 時自動前綴 '**/'；含目錄部分的樣式只比該層不變。
- crates/oh-my-moda-agent/src/tool/glob/tests.rs：新增 glob_star_txt_matches_any_depth、glob_sub_star_txt_only_one_layer 單元測試（測試不放實作檔）。

測試結果（本機）：
- cargo check -p oh-my-moda-agent --tests：QUICK PASS local
- cargo test -p oh-my-moda-agent glob::：2 passed
- 受影響既有整合測試單獨皆 PASS：d148_rules::ac_298_11、d144_tool_wildcards（7）、sa172_outside_block::glob_and_grep_do_not_leak_outside_names、d133_auto_order::e_reads_and_edits_inside_the_directory_run_directly、sa346_updated_output::sa346_a_hook_can_edit_what_it_received、sa314_bash_output::ac09_own_results_need_no_approval
- module_lint.py：MODULE-LINT OK 1677（baseline 不變）
- 本機全量 cargo test -p oh-my-moda-cli --test it 大量失敗（3155）與 glob 無關（環境缺模型端點）；直接相關測試應在 GitHub 以 quick_test.py test 跑到 QUICK PASS。

文件：docs/notes/swe/D-394.md（做法、測試結果）。docs/usage.md 無 glob/Grep 內容，無需更新。

PR 併入 D-392 同一張 PR，單獨一個 commit（backlog 要求）。
TASKPR OPEN
