**Task ID:** MAIN-CI-fail-41b923d90cb2
**PR:** #232 https://github.com/wusung/oh-my-moda/pull/232
**分支：** MAIN-CI-fail-41b923d90cb2-swe-20261536
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-41b923d90cb2-swe-20261536
**Head：** 3ede35f8a6c8609cc2019d2d0ccb509f57afa63c
**標題：** 修正：args.rs 已於 main 拆分符合 800 行上限（773/775 行），僅補寫 swe-20261538 筆記
**開立：** task_pr.py 2026-12-17 01:16:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**純文件：** 是

Task ID: MAIN-CI-fail-41b923d90cb2
分支: MAIN-CI-fail-41b923d90cb2-swe-20261536
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-41b923d90cb2-swe-20261536

本次修正與原因:
PR #232 merge-guard FAIL（退回檔 MAIN-CI-fail-41b923d90cb2-verify-fail.md 原文：「crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」」。
branch 自合併基底 0673995a 僅異動 docs/notes/swe/MAIN-CI-fail-41b923d90cb2.md（本次 5 行），無 crates/ 程式碼異動。
經實測，args.rs lint 缺陷（802 行 > FILE_MAX=800，新違規未列入 module-baseline.json）已於 main 修正：拆分為 commands/args/{agent_prompt,forward_subagent}.rs（mod.rs 清單字母序），args.rs 僅保留頂層 Parser 與 Commands 分派；main args.rs 773 行、本 branch 775 行，皆 ≤ 800；python3 -I scripts/py/module_lint.py --report 輸出 MODULE-LINT OK 200，args.rs 不在違規列表；cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast 其餘全部通過，唯一失敗在 commands::import::tests（tempdir 路徑斷言，與 args.rs 無關，pre-existing）。
本輪無程式碼異動，僅補寫 swe-20261538 筆記（commit 3ede35f8，筆記與修正同一個 commit），詳見 docs/notes/swe/MAIN-CI-fail-41b923d90cb2.md ## 2026-12-17 swe-20261538。未為通過 merge-guard 而加碼改檔（違反「只修本任務的問題」；純搬移另開 PR）。

git log --oneline main..HEAD:
3ede35f8 MAIN-CI-fail-41b923d90cb2: args.rs lint 缺陷已於 main 修正，本分支無程式碼異動，僅補寫 swe-20261538 筆記
36de29d8 MAIN-CI-fail-41b923d90cb2: 確認 args.rs lint 已通過，補寫 swe-20261536 筆記

驗收條件:
- cargo check --workspace --tests 通過（本 worktree 已實測，exit 0）
- cargo test --workspace --no-fail-fast（本 worktree 已實測；唯一 commands::import::tests pre-existing 失敗，與 args.rs 無關）
- python3 -I scripts/py/module_lint.py --report 輸出 MODULE-LINT OK，args.rs 行數 ≤ 800，無新違規（本 worktree 已實測）
- CI lint job PASS（CI 為最終判定，無法由本機覆蓋）

本輪不要求合併；TASKPR OPEN 後由推進器開 review tab 審查，merge-guard／CI／review 通過且分級 auto 後由 pr-merge.sh 合併。

**已合入：** PR #232 c3ee2bda4a283db8726e9c69e2452bcb3ed6045e（pr_merge.py）
