**Task ID:** FLAKY-d226-repeated-swaps
**PR:** #838 https://github.com/wusung/oh-my-moda/pull/838
**分支：** FLAKY-d226-repeated-swaps-swe-20262446
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/FLAKY-d226-repeated-swaps-swe-20262446
**Head：** f62b1251aba7a9474bd86cd0a08a91f557a10be1
**標題：** FLAKY-d226-repeated-swaps: d226 repeated_swaps 背景迴圈以 done 停止，hold 結尾 wait
**開立：** task_pr.py 2026-12-26 03:58:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## FLAKY-d226-repeated-swaps：測試端修正

`d226_sandbox_links::repeated_swaps_never_reach_another_session` 偶發失敗（main CI 紅燈 `fcde94c9b`，run 51801453421）。

**根因（測試設計缺口）**：背景換連結迴圈為無上限 `while :`，`hold` 結束時沒有 `wait`、也沒有停止條件；沙箱收尾時迴圈的 `rm`／`ln` 與還原競爭，偶發留下登記，第 203 行 `!registry(&env).exists()` 失敗。

**變更（僅 `crates/oh-my-moda-cli/tests/d226_sandbox_links.rs`）**
- 迴圈改為 `while [ ! -e done ]`，以 `finish()` 寫入的 `done` 停止。
- 新增 `hold_waiting`（`hold` 結尾加 `wait`），只供此測試使用；其他測試的 `hold` 行為不變。
- 產品碼未改。

**驗證（worktree 內實跑）**
- 修前：重現 50 次，1 次失敗（run 47，EXIT=101，`d226_sandbox_links.rs:203:5`）。
- 修後：單測連跑 50 次，50/50 EXIT=0，無 panic、無 SKIPPED。
- 全檔 `cargo test -p oh-my-moda-cli --test d226_sandbox_links`：21 passed, 0 failed。
- `module_lint.py --repo <worktree>`：`MODULE-LINT OK 1032`。
- `cargo check --workspace --tests`：EXIT=0。
- `cargo test --workspace --no-fail-fast`：4648 passed；3 failed 為 `d114_git_matrix`（`outer_repo_settings`、`submodule_settings`，PTY 60 秒逾時）與 `stdin_gate` 的一次性負載失敗。d114 單獨重跑仍失敗，本 PR 未改該檔，未在 base 上對照驗證；`stdin_gate` 單獨重跑通過。CI 為最終判定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #838 d54fc0a4bb9f4a68382599b1d9817aedff0d470c（pr_merge.py）
