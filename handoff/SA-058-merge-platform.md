**Task ID:** SA-058
**PR:** #320 https://github.com/wusung/oh-my-moda/pull/320
**分支：** SA-058-swe-20261701
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-058-swe-20261701
**Head：** c438198720e83c9f7e76a31df811fe0a384198e3
**標題：** Redo 補寫 SA-058 swe 筆記，記錄 AC-058 驗收退回根因與教訓
**開立：** task_pr.py 2026-12-18 16:32:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-058
分支: SA-058-swe-20261701
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-058-swe-20261701
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-058-swe-20261706.md
本次修正：補寫 docs/notes/swe/SA-058.md 2026-12-18 swe-20261706 節（結果、根因、教訓），記錄 PR #320 merge-guard FAIL 根因（crates/ 沒有淨改動、程式碼任務沒有程式碼；PR 說明僅寫 `純文件：是（僅增補 swe 筆記，無行為改動）`，不符合 scripts/merge-guard.sh 的 `**純文件：** 是` 比對格式）與修正（重推說明補寫 `**純文件：** 是`；SA-058 原始碼 --chrome/--no-chrome 與 crates/oh-my-moda-cli/tests/no_chrome.rs 三則 AC 整合測試已於 65d398e2 併入，本輪無行為改動）。
`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-058-swe-20261701 log --oneline main..HEAD`:
c43819872 SA-058: 補寫 swe-20261706 筆記，記錄 merge-guard FAIL 根因與純文件標記修正
324782b6c SA-058: Redo 補寫 swe 筆記，記錄 AC-058 驗收退回根因與教訓

驗收條件：
- `cargo check --workspace --tests`：通過（EXIT=0）
- `cargo test --workspace --no-fail-fast`：全區 0 失敗（EXIT=0）
- `cargo test -p oh-my-moda-cli --test no_chrome`：3 passed，AC-058-01/02/03 全通過（no_chrome_flag_is_accepted、chrome_and_no_chrome_together_are_accepted、no_option_behaviour_unchanged）

**純文件：** 是

**已合入：** PR #320 a82d3d6d17a2d0fc18f30249167634cf6f5f5e41（pr_merge.py）
