# FLAKY-d226-repeated-swaps 測試報告

## PR #838

分支 FLAKY-d226-repeated-swaps-swe-20262446，head f62b1251aba7a9474bd86cd0a08a91f557a10be1，由 pr-merge.sh 以 merge commit 合入 main（d54fc0a4bb9f4a68382599b1d9817aedff0d470c）。

`d226_sandbox_links::repeated_swaps_never_reach_another_session` 偶發失敗修正（main CI 紅燈 `fcde94c9b`，run 51801453421）。變更僅限 `crates/oh-my-moda-cli/tests/d226_sandbox_links.rs`：背景換連結迴圈改為 `while [ ! -e done ]`，以 `finish()` 寫入的 `done` 停止；新增 `hold_waiting`（`hold` 結尾加 `wait`），只供此測試使用；產品碼未改。

```
RUN 51840020134 commit=f62b1251aba7a9474bd86cd0a08a91f557a10be1 branch=FLAKY-d226-repeated-swaps-swe-20262446
JOB changes success
JOB repeat-d197 skipped
JOB scripts-e2e success
JOB fmt success
JOB build-test success
JOB deps success
JOB windows-build success
JOB lint success
JOB release-bin skipped
BASE 51808031119 failed=0
CI NOREGRESS run=51840020134 base=51808031119 known=0
```

Build PASS / Test PASS（必要 job 全部 success；沒有 FAILED，沒有 BASEFAIL；BASE failed=0，known=0）。

本機測試（PR 說明所列，收尾時未重跑）：修前重現 50 次，1 次失敗（run 47，EXIT=101，`d226_sandbox_links.rs:203:5`）；修後單測連跑 50 次，50/50 EXIT=0；全檔 `cargo test -p oh-my-moda-cli --test d226_sandbox_links`：21 passed, 0 failed；`module_lint.py --repo <worktree>`：`MODULE-LINT OK 1032`；`cargo check --workspace --tests`：EXIT=0；`cargo test --workspace --no-fail-fast`：4648 passed；3 failed 為 `d114_git_matrix`（`outer_repo_settings`、`submodule_settings`，PTY 60 秒逾時）與 `stdin_gate` 的一次性負載失敗，與本 PR 無關，由 CI 判定。
