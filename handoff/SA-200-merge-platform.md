**Task ID:** SA-200
**PR:** #35 https://github.com/wusung/oh-my-moda/pull/35
**分支：** SA-200-swe-20261213
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-20261213
**Head：** 68b1f9330aa061262c80884f4aac08a2d2f12918
**標題：** 互動模式工具呼叫標頭去除內部換行（Redo）
**開立：** task_pr.py 2026-12-10 08:09:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-200
Branch: SA-200-swe-20261213
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-20261213
Fix: SA-200: Fix tool summary to remove Unicode line separators (fixes tool header showing multiple lines)
Reason: The test failures were due to the tool summary not removing Unicode line separators (like U+2028, U+2029), causing the tool header to contain newline-like characters, splitting the header across lines and interfering with prompt detection.
Cargo check last 5 lines:
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.20s
git log main..HEAD:
68b1f933 SA-200: Fix tool summary to remove Unicode line separators (fixes tool header showing multiple lines)
4b7a95b2 SA-200: Fix tool summary to remove internal newlines (fixes tool header showing multiple lines)
bf882ab7 SA-200: Fix tool summary to remove internal newlines (fixes tool header showing multiple lines)
Acceptance conditions: The fix resolves the test failures in d018_backspace_edits_line and d018_pretyped_input_not_double_echoed.
