**Task ID:** SA-101
**PR:** #280 https://github.com/wusung/oh-my-moda/pull/280
**分支：** SA-101-swe-20261618
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-101-swe-20261618
**Head：** 9bb84f20d63731f8984450226c174d8b7efb744e
**標題：** SA-101: 實作 Insights command（REQ-082）
**開立：** task_pr.py 2026-12-17 20:12:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-101 實作 `/insights` 本機使用模式分析報告（REQ-082）。

變更：
- 新增 crates/oh-my-moda-cli/src/commands/insights.rs：掃描本機會話歷史、最多 200 個未分析會話、過短會話略過、HTML 報告寫入 ~/.claude/usage-data/report.html + 帶時間戳副本、cleanupPeriodDays（預設 30 天）逾期清理、標頭 analyzed sessions (total)、auto mode 權限提示估算。
- 新增 crates/oh-my-moda-cli/src/commands/insights/tests.rs（13 單元測試）。
- 登記 commands/mod.rs、args.rs（Commands::Insights）、app.rs 分派。

驗證：
- cargo check --workspace --tests：EXIT=0
- cargo test --workspace --no-fail-fast：insights 13 測試通過；唯一失敗 d018_input_echo 為預先存在 PTY 環境問題，與本任務無關
- module_lint：MODULE-LINT OK，無新違規

commit：9bb84f20 SA-101: 實作 Insights command（REQ-082）
