**Task ID:** D-406
**PR:** #1163 https://github.com/wusung/oh-my-moda/pull/1163
**分支：** D-406-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-406-swe-20262775
**Head：** 42e79525c7dee0e2c3498160f024c2813858552f
**標題：** -p 下 PreToolUse hook 回 defer 於無終端機執行時拒絕該工具
**開立：** task_pr.py 2027-01-01 15:17:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-406
**分支:** D-406-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-406-swe-20262775
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-406-swe-20262914.md

本次修正（重推 PR #1163，對應 D-406-verify-fail.md 兩段退回）：
1. `git merge main`（分支頭未併入 main，PR 與 main 衝突）：解決唯一衝突 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`，依字母序保留 `d378_plans_dir_scope`、`d406_defer_refused`、`d420_session_start_long`，併入 main 侧 `sa384_plugin_mcp`、`sa384_plugin_mcp_policy`
2. `handoff/` 與 main 內容完全相同（`git diff main HEAD -- handoff/` 為空）：task PR 不得改 handoff/，消除 merge-guard FAIL
3. `docs/notes/swe/D-406.md` 補本輪筆記（## 2027-01-01 swe-20262914：結果、根因、教訓）

`git log --oneline main..HEAD`:
42e79525c7 D-406: 合併 main 並解決 PR #1163 衝突，handoff/ 與 main 對齊

改了哪些檔與原因：
- docs/notes/swe/D-406.md：補 2027-01-01 swe-20262914 輪筆記
- docs/usage.md：更新 `"defer"` 說明（v0.12.0 起，尚未出版）
- oh-my-moda/crates/oh-my-moda-agent/src/loop_/pre_tool_hook.rs：headless/remote/非終端機時設 prepared.denied（固定訊息）
- oh-my-moda/crates/oh-my-moda-agent/src/loop_/pre_tool_hook/tests.rs：補單元測試
- oh-my-moda/crates/oh-my-moda-agent/src/remote_control/host_tools.rs：remote 標記加 #[serde(skip)]
- oh-my-moda/crates/oh-my-moda-agent/src/remote_control/host_tools/tests.rs：only_ask 執行後 permissions.remote 為真
- oh-my-moda/crates/oh-my-moda-cli/src/settings/permissions_settings.rs：remote 加 #[serde(skip)]
- oh-my-moda/crates/oh-my-moda-cli/tests/it/d406_defer_refused.rs：d406_ 整合測試
- oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs：登記 d406_defer_refused（依字母序）

驗收條件：
- PR #1163 與 main 可合併（merge-guard、衝突檢查通過）：`git diff main HEAD -- handoff/` 為空
- quick_test.py test oh-my-moda-cli d406_：QUICK PASS https://github.com/wusung/oh-my-moda/actions/runs/53105418299（6 passed, 0 failed）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
