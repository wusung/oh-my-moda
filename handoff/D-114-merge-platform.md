**Task ID:** D-114
**PR:** #898 https://github.com/wusung/oh-my-moda/pull/898
**分支：** D-114-swe-20262516
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-114-swe-20262516
**Head：** 2cf96d67eef537f7b326f73fa69f37fad45ecee4
**標題：** D-114: 完成資料夾信任機制三項缺陷修復
**開立：** task_pr.py 2026-12-27 14:02:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-114 修正 CI FAIL（PR #898 run 52060084344）：oh_my_moda_agent::repo_git::tests::untrusted_diff_still_shows_submodule_pointer_changes。

Task ID: D-114
分支: D-114-swe-20262516
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-114-swe-20262516

本次修正：
- oh-my-moda/crates/oh-my-moda-agent/src/repo_git/tests.rs：untrusted_diff_still_shows_submodule_pointer_changes 測試在 Git 2.53.0 下因 GIT_ALLOW_PROTOCOL=file 設在 submodule add 之後，導致 submodule 建立失敗而中斷。已將 file 協定允許設定移至 submodule add 之前，並補父 repo commit 身分識別。
- docs/notes/swe/D-114.md：補 2026-12-27 swe-20262527 筆記（結果、根因、教訓）。

沿用主任務（e3c9e2881）三項修正，均已在本機驗證：
1. AC-293-01：--dangerously-skip-permissions 不得略過信任對話框（d114_dialog 測試）。
2. AC-293-23：attach 以目前資料夾重新判定信任（d114_background 測試）。
3. FR-293-11：repo_git runs_programs 不再使用 restricted()，PROGRAM_KEYS 移除 log.showSignature（repo_git 程式碼）。

驗證結果：
- cargo test -p oh-my-moda-agent --lib repo_git::tests::untrusted_diff_still_shows_submodule_pointer_changes：pass
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：本任務相關測試全通；另有 4 個與本任務無關的基線失敗（d089_thinking thinking budget、doctor hooks 格式、d106_default_retry TLS、d115_redirect_key_guard cross-host redirect），不在本任務範圍內，未修改。

git log --oneline main..HEAD:
2cf96d67e D-114: 修復 CI 失敗的 submodule diff 測試環境設定順序
e3c9e2881 D-114: 完成資料夾信任機制三項缺陷修復

驗收條件（FR-293-11 / AC-293-01 / AC-293-23）：
- 未信任資料夾的 git 不得執行 repo 設定指定的程式（pager、條件式 include、submodule diff 防護均已防護）。
- --dangerously-skip-permissions 不得略過信任對話框。
- attach 以目前資料夾重新判定信任，不以紀錄路徑優先。

PR 內不含 handoff/；未改 backlog／changelog；未合併 PR；未 amend、rebase、force push。

**已合入：** PR #898 9cbba3b7f9d8ab0bc60e1be0b32b680241d42c62（pr_merge.py）
