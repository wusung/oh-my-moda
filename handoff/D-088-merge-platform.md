**Task ID:** D-088
**PR:** #562 https://github.com/wusung/oh-my-moda/pull/562
**分支：** D-088-swe-20262122
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-088-swe-20262122
**Head：** 5e045a81e508f0fa040009deebbb4f16c0402e69
**標題：** D-088 修正：互動模式 /code-review／/review 背景執行並注入 task notification
**開立：** task_pr.py 2026-12-21 09:32:56（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-088: 互動模式 `/code-review`/`/review` 背景執行並注入 task notification（修正推送）

Task ID：D-088
分支：D-088-swe-20262122
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-088-swe-20262122
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-088-swe-20262133.md
退回檔：/home/ubuntu/Workspace/oh-my-moda/handoff/D-088-verify-fail.md（CI FAIL，run 50704407738；僅修本任務問題）

本次修正與原因：
- PR #562 CI FAIL：`code_review_command_test::d088_code_review_returns_immediately_in_interactive`（head d532639d）。
- 根因：測試以固定 40×100ms＝4s 輪詢背景 task notification；SlowModel(2s) 在較慢 CI 上會超出視窗，導致斷言 `seen` 失敗；非背景分派邏輯缺陷。
- 修正：`oh-my-moda/crates/oh-my-moda-agent/tests/code_review_command_test.rs` 改為以 20 秒截止時間輪詢（每 200ms），保留「< 1s 立即回到提示字元」與「Running in the background」斷言不變。
- 加 `docs/notes/swe/D-088.md` 修正筆記（結果／根因／教訓）。

驗收條件：
- `cargo check --workspace --tests`：無編譯錯誤。
- `cargo test --test code_review_command_test`：17 passed, 0 failed（含 D-088 三項 d088_*）。
- `git log --oneline main..HEAD`：
  5e045a81e D-088: 放寬互動模式背景審查 notification 輪詢視窗，避免慢 CI 誤判
  d532639de D-088: 互動模式 /code-review／/review 背景執行並注入 task notification

🤖 Generated with [Claude Code](https://claude.com/claude-code)
