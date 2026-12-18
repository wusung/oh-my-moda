**Task ID:** SA-110
**PR:** #337 https://github.com/wusung/oh-my-moda/pull/337
**分支：** SA-110-swe-20261735
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-110-swe-20261735
**Head：** 9292b3434e2398ff056b9b9183f030e9ee70f994
**標題：** 修正 CI lint：將 /goal 指令拆出 interactive.rs，單檔回到 800 行以下
**開立：** task_pr.py 2026-12-18 23:10:42（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-110: 修正 /goal 完成條件評估（FR-091-01／FR-091-02）並重推 PR #337

Task ID：SA-110
分支：SA-110-swe-20261735
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-110-swe-20261735
交接單：handoff/SA-110-swe-20261745.md（原退回：handoff/SA-110-verify-fail.md）

本次修正與原因：
PR #337 被 CI lint（run 50310469814，job=lint）與 review agent 退回（head 6dbc9cd8e），分類為實作缺陷。本次修正只修本任務的兩個問題：

1. FR-091-02：`handle_input_line` 每回合結束評估 /goal 時，將「條件＋完整對話」（過往對話歷史＋本輪使用者輸入＋本輪助手輸出 answer）送評估模型，而非僅傳入本輪輸入列。無 history_recorder 時回退為本輪雙向對話。新增 goal::format_conversation。
2. FR-091-01：`set_goal` 對超過 4,000 字元條件回傳 GoalSetResult::TooLong，不再誤判為 Empty；介面層印出「Goal condition too long (max 4000 characters).」，避免誤導。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-110-swe-20261735 log --oneline main..HEAD：
9292b3434 SA-110: 合入 main 以解決分支歧合（不 rebase）
7913a63ff SA-110: 合入 main 以解決分支歧合（不 rebase）
ebcbbcc8b SA-110: 修正 /goal 完成條件評估（FR-091-01／FR-091-02）
6dbc9cd8e SA-110: 合入 main 以解決分支歧合（不 rebase）
d31689a60 SA-110: 修正 CI lint：將 /goal 指令拆出 interactive.rs，單檔回到 800 行以下
1e2123f48 SA-110: 實作 /goal 完成條件迴圈 (REQ-091)

驗收條件（沿用 PR #337 原說明）：cargo check --workspace --tests EXIT=0；cargo test --workspace --no-fail-fast 通過；goal::tests 9/9 通過；module_lint.py MODULE-LINT OK。

只修本任務的問題；未實作退回檔註明「屬其他任務」的條件（無）。

Co-Authored-By: Claude Code <noreply@anthropic.com>
