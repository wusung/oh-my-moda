**Task ID:** D-088
**PR:** #562 https://github.com/wusung/oh-my-moda/pull/562
**分支：** D-088-swe-20262122
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-088-swe-20262122
**Head：** 1a592f65274754b5dd397e512d7d4b70a79cb42f
**標題：** D-088 修正：互動模式 /code-review／/review 背景執行並注入 task notification
**開立：** task_pr.py 2026-12-21 10:30:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-088: 互動模式 `/code-review`/`/review` 背景執行並注入 task notification（修正推送）

Task ID：D-088
分支：D-088-swe-20262122
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-088-swe-20262122
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-088-swe-20262137.md
退回檔：/home/ubuntu/Workspace/oh-my-moda/handoff/D-088-verify-fail.md（CI FAIL，run 50708208333；僅修本任務問題）

本次修正與原因：
- PR #562 CI FAIL：`code_review_command_test::d088_code_review_returns_immediately_in_interactive`（head 5e045a81e，同一項仍失敗；放寬輪詢視窗未修到根因）。
- 根因：背景任務呼叫 `ReviewEnv::from_cwd()` -> `default_base` 需解析 origin/HEAD/main/master；CI PR checkout 無這些分支參照，`merge-base` 失敗，背景任務回錯而非 `finished`，輪詢至截止視窗斷言失敗；非視窗太短的時序問題。
- 修正：`oh-my-moda/crates/oh-my-moda-agent/tests/code_review_command_test.rs` 三個 D-088 測試各自建立自備 git fixture（main 分支＋待審查變更），並以 `set_current_dir` 切入，使測試與 CI checkout 狀態無關；加 `docs/notes/swe/D-088.md` 修正筆記（結果／根因／教訓）。

驗收條件：
- `cargo check --workspace --tests`：無編譯錯誤。
- `cargo test --test code_review_command_test`：17 passed, 0 failed（含 D-088 三項 d088_*）。
- `git log --oneline main..HEAD`：
  1a592f652 D-088: 互動模式 /code-review 背景任務不依賴環境 cwd git 分支（CI checkout 無 main 參照導致 default_base 失敗）
  5e045a81e D-088: 放寬互動模式背景審查 notification 輪詢視窗，避免慢 CI 誤判
  d532639de D-088: 互動模式 /code-review／/review 背景執行並注入 task notification

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #562 6b279d83406b43738edcb59b7da5336e408e074b（pr_merge.py）

**已合入：** PR #562 6b279d83406b43738edcb59b7da5336e408e074b（pr_merge.py）
