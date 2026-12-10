**Task ID:** SA-200
**PR:** #35 https://github.com/wusung/oh-my-moda/pull/35
**分支：** SA-200-swe-20261213
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-20261213
**Head：** 4b7a95b259aba974fa18686205d6724e2670a792
**標題：** 互動模式工具呼叫標頭去除內部換行（Redo）
**開立：** task_pr.py 2026-12-10 07:59:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-200
Branch: SA-200-swe-20261213
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-20261213
Fix: SA-200: Fix tool summary to remove internal newlines (fixes tool header showing multiple lines)
Reason: The test failures were due to the tool summary incorrectly removing internal newlines, causing the prompt "> " to be split across lines, leading to the prompt not being detected in the test output.
Cargo check last 5 lines:
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removinging the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.23s
git log main..HEAD:
4b7a95b2 SA-200: Fix tool summary to remove internal newlines (fixes tool header showing multiple lines)
bf882ab7 SA-200: Fix tool summary to remove internal newlines (fixes tool header showing multiple lines)
Acceptance conditions: The fix resolves the test failures in d018_backspace_edits_line and d018_pretyped_input_not_double_echoed.
