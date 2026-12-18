**Task ID:** SA-110
**PR:** #337 https://github.com/wusung/oh-my-moda/pull/337
**分支：** SA-110-swe-20261735
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-110-swe-20261735
**Head：** 871a19c090acf9094150a0f479d981286097435e
**標題：** 修正 /goal 完成條件評估（FR-091-01／FR-091-02）並重推 PR #337
**開立：** task_pr.py 2026-12-18 23:43:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-110: 修正 /goal 完成條件評估（FR-091-01／FR-091-02）並重推 PR #337

Task ID：SA-110
分支：SA-110-swe-20261735
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-110-swe-20261735
交接單：handoff/SA-110-swe-20261748.md（原退回：handoff/SA-110-verify-fail.md）

本次修正與原因：
PR #337 先後被 CI lint（run 50310469814／run 50323447760，job=lint）與 review agent 退回，分類為實作缺陷。本次修正只修本任務的三個問題：

1. FR-091-02：`handle_input_line` 每回合結束評估 /goal 時，將「條件＋完整對話」（過往對話歷史＋本輪使用者輸入＋本輪助手輸出 answer）送評估模型；無 history_recorder 時回退為本輪雙向對話。網域邏輯在 `oh-my-moda/crates/oh-my-moda-agent/src/goal.rs`，介面層在 `oh-my-moda/crates/oh-my-moda-cli/src/interactive/goal_command.rs`（先由 ebcbbcc8b 合入）。
2. FR-091-01：`set_goal` 對超過 4,000 字元條件回傳 `GoalSetResult::TooLong`，介面層印「Goal condition too long (max 4000 characters).」，不再誤判為 Empty 並印「Goal condition must not be empty.」。
3. CI lint：`oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs` 單檔由 802 行壓到 799 行（≤ AGENTS.md FILE_MAX 800），消除 module_lint 新違規（不在 `scripts/module-baseline.json` 基準內）。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-110-swe-20261735 log --oneline main..HEAD：
871a19c09 SA-110: 修正 /goal 完成條件評估與 CI lint（FR-091-01／FR-091-02）

驗收條件（沿用 PR #337 原說明）：cargo check --workspace --tests EXIT=0；cargo test --workspace --no-fail-fast 通過；goal::tests 9/9 通過；module_lint.py MODULE-LINT OK。本機已全數驗證通過。

只修本任務的問題；未實作退回檔註明「屬其他任務」的條件（無）。

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #337 e199a39ef0c03ff52fc009c030e729af1fc3f6fa（pr_merge.py）
