**Task ID:** SA-119
**PR:** #593 https://github.com/wusung/oh-my-moda/pull/593
**分支：** SA-119-swe-20262188
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-119-swe-20262188/oh-my-moda
**Head：** 173a88f1667042c2daaefd1f46e6759953a838b4
**標題：** /code-review 載入並套用 REVIEW.md 規則（FR-110-01～08）
**開立：** task_pr.py 2026-12-22 12:55:28（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-119
**Branch:** SA-119-swe-20262188
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-119-swe-20262188/oh-my-moda/oh-my-moda
**Dispatch:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-119-swe-20262188.md
**Commits:** `git log --oneline main..HEAD`

**Changes:**
- `crates/oh-my-moda-agent/src/code_review.rs`: 註冊新模組 `review_rules`（字母序）。
- `crates/oh-my-moda-agent/src/code_review/command.rs`: `/code-review` 非 ultra 路徑在 `run()` 中取得 diff 後，解析變更檔案清單，預設分支根目錄 REVIEW.md 與各變更檔向上目錄 REVIEW.md（含括號資料夾名）合併為規則字串，傳入 `engine::run_review` 的 `claude_md` 參數。
- `crates/oh-my-moda-agent/src/code_review/review_rules.rs`（新）：`collect_changed_files`、 `collect_review_rules`（讀取根目錄＋向上目錄 REVIEW.md，>150,000 bytes 回傳明確錯誤而不靜默略過）、`merge_rules`（標示 CLAUDE.md 與 REVIEW.md 來源）。
- `crates/oh-my-moda-agent/tests/code_review_review_md_test.rs`（新）：FR-110-01～08 整合測試（根目錄＋子目錄＋括號資料夾 REVIEW.md 夾帶；過大檔回傳明確錯誤；無規則不誤報）。

**Acceptance:**
- `cargo check --workspace --tests`：無 error、無新增 warning
- `cargo test --workspace --no-fail-fast`：code_review 相關測試全通過（3 失敗為事先存在的 auth 環境變數測試，與本改動無關）

**FR-110-01～08 全部達成：根目錄 REVIEW.md、向上目錄蒐集、括號資料夾不略過、>150,000 bytes 不靜默略過、大型 repo 不整體略過、無適用變更不誤報、衝突標示來源、無 target 回報無適用規則。**
