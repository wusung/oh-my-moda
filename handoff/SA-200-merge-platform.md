**Task ID:** SA-200
**PR:** #35 https://github.com/wusung/oh-my-moda/pull/35
**分支：** SA-200-swe-20261213
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-20261213
**Head：** 937914cb15d986aae9d2621884ab23cd92a2f52a
**標題：** 互動模式工具呼叫標頭去除內部換行（Redo）
**開立：** task_pr.py 2026-12-10 14:40:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-200
**Branch:** SA-200-swe-20261213
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-20261213
**Modification and reason:** The fix for Unicode line separators (U+2028, U+2029) was already implemented in commit 68b1f933 ("SA-200: Fix tool summary to remove Unicode line separators"). This commit was already present in the branch. We merged main (commit 937914cb) to incorporate any additional upstream fixes.
**cargo check last 5 lines:** cargo-gate：oh-my-moda 的 Rust 編譯一律由 GitHub Actions 執行（使用者 2026-12-10），本機不跑 cargo build／check／test／install／clippy。
**git log main..HEAD:**
937914cb Merge branch 'main' into SA-200-swe-20261213
68b1f933 SA-200: Fix tool summary to remove Unicode line separators (fixes tool header showing multiple lines)
4b7a95b2 SA-200: Fix tool summary to remove internal newlines (fixes tool header showing multiple lines)
bf882ab7 SA-200: Fix tool summary to remove internal newlines (fixes tool header showing multiple lines)
**Acceptance conditions:** The fix resolves the test failures in `d018_backspace_edits_line` (prompt never appeared) and `d018_pretyped_input_not_double_echoed` (timeout) by ensuring tool summary doesn't contain Unicode line separators that would split the header across lines and break prompt detection.

**已合入：** PR #35 c17584df4094c0341e022bc1306a8df76e440d06（pr_merge.py）
