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

## 封存（lead，2026-12-14）
合併單已過期：PR #126 已合併至 main（merge commit 0aa8b64e IS ancestor of main，實際改動 82610ff IS ancestor of main）。分支 MAIN-DIRECT-9fdbd92-fix-swe-20261326 無本地 worktree，main 上已有對應程式碼 commit，本合併單無進一步處理必要，移至 handoff/archive/ 作廢。

## Reply
**AGENTS.md:** hash=3cbf2f27603cae4259ab311e2f4ccb32238142563147b715ed016fc538237ead, 行數=45
**Decision:** MERGE-UNKNOWN 裁決：作廢。MAIN-DIRECT-9fdbd92-fix-merge-platform.md 對應的 PR #126 已合併至 main（merge commit 0aa8b64e8dbb2c53aea6262ad0288e94e0203175、改動 commit 82610ff02221d5b464bf6e5b3a55f0189555b452 均為 main 祖先），分支 MAIN-DIRECT-9fdbd92-fix-swe-20261326 無本地 worktree，main 上已有程式碼 commit。合併單無進一步處理必要，移至 handoff/archive/ 作廢，無需續做、無需派工。
**派給誰:** 無需派工（PR #126 已合併，合併單已封存）
**不需修:** 是（分支已合入 main，改動已過期，作廢無需修正）
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/archive/MAIN-DIRECT-9fdbd92-fix-merge-platform.md
**預計驗證方式:** 
- 確認 `git merge-base --is-ancestor 82610ff02221d5b464bf6e5b3a55f0189555b452 main` 為 IS ancestor，
- 確認 `git merge-base --is-ancestor 0aa8b64e8dbb2c53aea6262ad0288e94e0203175 main` 為 IS ancestor，
- 確認 `handoff/archive/MAIN-DIRECT-9fdbd92-fix-merge-platform.md` 存在，
- 確認 `handoff/MAIN-DIRECT-9fdbd92-fix-merge-platform.md` 不再存在，
