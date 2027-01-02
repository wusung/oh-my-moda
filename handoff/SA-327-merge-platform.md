**Task ID:** SA-327
**PR:** #1211 https://github.com/wusung/oh-my-moda/pull/1211
**分支：** SA-327-swe-20262907
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-327-swe-20262907
**Head：** eac2048aea875b335da02b9561c51dc74fc8e20a
**標題：** SA-327: glob 權限判定補檢查 path 參數，恢復 sort/limit 與 100 筆上限測試
**開立：** task_pr.py 2027-01-02 15:52:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-327
分支：SA-327-swe-20262907
worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-327-swe-20262907

本次修正與原因：
PR #1211 與 main 合併衝突（handoff/SA-327-verify-fail.md：branch 與 main 衝突，GitHub 無法合併），以及 CI FAIL（d148_rules::d392_glob_deny_checks_path_param、sa321_symlink_rules::c5_search_results_skip_links_to_denied_files）。

修正：
1. 在 worktree 執行 `git merge main` 解衝突（不 rebase）。glob.rs 衝突區解決：保留不含 `/` 的樣式加 `**/` 前綴遞迴比對（D-394 / REQ-250 FR-250-05-05），使 glob 單元測試 glob_star_txt_matches_any_depth 與 glob_sub_star_txt_only_one_layer 通過；path 參數經 file_use() 回傳 FileUse::Path，讓 deny/blockReads 同時檢查 path，避免規則繞過（AC-250-05-01／d392）；保留 sort/limit 回 InputValidationError 與 ranked_files 100 筆上限；保留 #[cfg(test)] mod tests；與六項單元測試。
2. read_fence.rs 已有 `use std::future::Future;`（scope<F: Future> 泛型上界可繫結），無需改動。
3. docs/notes/swe/SA-327.md 補寫 2027-01-02 swe-20263096 筆記（結果、根因、教訓）。

git log --oneline main..HEAD：
$(git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-327-swe-20262907 log --oneline main..HEAD)

驗收條件：
- glob 單元測試 6/6 QUICK PASS（run 53267773818）
- d148_rules 13/13 QUICK PASS（run 53268317341）
- sa321_symlink_rules c5 QUICK PASS（run 53268025201）
- GitHub build 無錯誤（quick-test lib 結束 Finished，無錯誤）
- 只修本任務的問題；未碰 main 與分支既有其他差異

🤖 Generated with [Claude Code](https://claude.com/claude-code)
