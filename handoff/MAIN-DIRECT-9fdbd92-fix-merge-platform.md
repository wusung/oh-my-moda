**Task ID:** MAIN-DIRECT-9fdbd92-fix
**PR:** #126 https://github.com/wusung/oh-my-moda/pull/126
**分支：** MAIN-DIRECT-9fdbd92-fix-swe-20261326
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-DIRECT-9fdbd92-fix-swe-20261326
**Head：** 82610ff02221d5b464bf6e5b3a55f0189555b452
**標題：** BOOT-3 A4 hook fixture POSIX sh 修復 main CI 紅燈
**開立：** task_pr.py 2026-12-14 12:41:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: MAIN-DIRECT-9fdbd92-fix
分支: MAIN-DIRECT-9fdbd92-fix-swe-20261326
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-DIRECT-9fdbd92-fix-swe-20261326/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-DIRECT-9fdbd92-fix-lead.md

`git log --oneline main..HEAD`:
82610ff0 fix: BOOT-3 A4 hook fixture POSIX sh（消除 here-string，避免 dash 語法錯誤）

改了哪些檔與原因:
- oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs (改): BOOT-3 A4 fixture hook_cmd 由 bash-only here-string (`<<<"$in"`) 改為 POSIX sh (`printf '%s' "$in" | jq …`)，消除 `sh: 2: Syntax error: redirection unexpected`（Ubuntu /bin/sh 為 dash，不支援 here-string），修復 main CI build-test 紅燈（run 49199270251，564 測 1 FAIL＝a4_real_git_guard_blocks_git_stash）。

驗收條件 (MAIN-DIRECT-9fdbd92-fix AC):
- task PR CI build-test 實際執行 cargo test，`a4_real_git_guard_blocks_git_stash` PASS（附 run id）。
- main CI 回綠，所有功能 PR build-test 不再被同一測試誤判 CI FAIL。

本機不編譯、不跑 cargo test（無 cargo），由 GitHub Actions cargo test --workspace 判定。

**已合入：** PR #126 0aa8b64e8dbb2c53aea6262ad0288e94e0203175（pr_merge.py）
