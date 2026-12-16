**Task ID:** MAIN-CI-fail-41b923d90cb2
**PR:** #236 https://github.com/wusung/oh-my-moda/pull/236
**分支：** MAIN-CI-fail-41b923d90cb2-swe-20261538
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-41b923d90cb2-swe-20261538
**Head：** ca8e8f5ab9d3c7f3ec7aa98042fd54ff637e4d36
**標題：** 修正：args.rs 已於 main 拆分符合 800 行上限（773/775 行），僅補寫 swe-20261538 筆記
**開立：** task_pr.py 2026-12-17 01:35:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**純文件：** 是

Task ID: MAIN-CI-fail-41b923d90cb2
分支: MAIN-CI-fail-41b923d90cb2-swe-20261538
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-41b923d90cb2-swe-20261538

本次修正與原因:
PR #232 已合併進 main（5ec8268e PR-232 MAIN-CI-fail-41b923d90cb2: 合入收尾報告），commit 3ede35f8 已入主線，args.rs lint 缺陷（802 行 > FILE_MAX=800）已修正為 771 行（≤ 800），module_lint MODULE-LINT OK 202，args.rs 不在違規列表。
verify-fail.md 最後一段記錄 PR #232（head 3ede35f8）merge-guard FAIL，原因「crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」」。前一輪（swe-20261536）以僅含筆記的空程式碼異動開 task PR 被擋下；重推加入 `**純文件：** 是` 後通過並合併。
新 worktree 基於已含修正的 main（5ec8268e），無 crates/ 程式碼異動，僅補寫 swe-20261538 筆記（commit ca8e8f5a，筆記與修正同一個 commit），詳見 docs/notes/swe/MAIN-CI-fail-41b923d90cb2.md ## 2026-12-17 swe-20261538。未為通過守門而加碼改檔（違反「只修本任務的問題」；純搬移屬另開 PR）。

git log --oneline main..HEAD:
ca8e8f5a MAIN-CI-fail-41b923d90cb2: PR #232 已合併進 main（5ec8268e），args.rs lint 缺陷已修正，僅補寫 swe-20261538 筆記

驗收條件:
- cargo check --workspace --tests 通過（新 worktree 已實測，exit 0）
- cargo test --workspace --no-fail-fast 通過（新 worktree 已實測，65 個目標全 pass）
- python3 -I scripts/py/module_lint.py --report 輸出 MODULE-LINT OK，args.rs 行數 ≤ 800，無新違規（新 worktree 已實測）
- CI lint job PASS（CI 為最終判定，無法由本機覆蓋）

本輪不要求合併；TASKPR OPEN 後由推進器開 review tab 審查，merge-guard／CI／review 通過且分級 auto 後由 pr-merge.sh 合併。

**已合入：** PR #236 5bd236fb9875744d6ace07c9b3798cdf6c8dff90（pr_merge.py）
