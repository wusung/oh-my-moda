**Task ID:** RELEASE-v0.10.0-d137-test
**PR:** #669 https://github.com/wusung/oh-my-moda/pull/669
**分支：** RELEASE-v0.10.0-d137-test
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.10.0-d137-test
**Head：** fce29da2c9abb764714e823c91c96091b88c0304
**標題：** D-137、SA-043: 補測試環境隔離
**開立：** task_pr.py 2026-12-23 07:29:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** RELEASE-v0.10.0-d137-test（D-137、SA-043）
**分支：** RELEASE-v0.10.0-d137-test
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.10.0-d137-test
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-v0.10.0-d137-test-rel-swe-20262245.md

**合入時機由 rel-triage 通知**：須在出版 hold 期間合入，合入後 sha 由 PM 立即歸 v0.11.0。原因是分支名 `RELEASE-v0.10.0-*` 會被 v0.10.0 以上各線自動挑回。步驟見 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-hold-merge-window-coordinator.md 。

## 改動
只改測試，3 個檔、新增 14 行、刪除 0 行，不改產品碼。
- `oh-my-moda-cli/tests/d137_mcp_project_approval.rs`：補 managed 設定檔，讓拒絕執行的斷言有效（D-137，已在 v0.10.0-rc.3）。
- `oh-my-moda-agent/src/auth/tests.rs`、`oh-my-moda-cli/tests/auth_status.rs`：清除執行環境的認證變數，避免影響結果（SA-043，已在 v0.10.0-rc.3）。
- `auth_status.rs` 另補清除 `ANTHROPIC_API_KEY`（新增，出版線不補）。

## Commits（`git log --oneline --no-merges main..HEAD`）
```
3620225a6 test(auth): auth_status 一併清除 ANTHROPIC_API_KEY
bae618f9f test(auth): make auth source tests hermetic against env token (SA-043-backport-v0.10.0)
432fe099e D-137: 測試補 managed 設定檔，讓拒絕執行的斷言有效
```

## 驗收（併入最新 main 後重跑）
- 以假值設定 `ANTHROPIC_AUTH_TOKEN`、`ANTHROPIC_API_KEY`、`OMMD_AUTH_TOKEN`：`auth_status` 與 agent `auth::` 全過；補齊前 `auth_status` 有 2 項失敗。
- `d137_mcp_project_approval` 全過；`cargo check --workspace --tests` 通過；`MODULE-LINT OK`。
- 完整測試由本 PR 的 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #669 30cd98c3069d334d981ccf28578a11bc4e9cd5c7（pr_merge.py）
