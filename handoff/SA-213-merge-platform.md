**Task ID:** SA-213
**PR:** #113 https://github.com/wusung/oh-my-moda/pull/113
**分支：** SA-213-swe-20261307
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261307
**Head：** 9a5629ac9232b9983a0dd6119c5b2c921f307184
**標題：** SA-213: EnterWorktree／ExitWorktree 工具與 worktree 存取隔離（REQ-189）
**開立：** task_pr.py 2026-12-15 02:14:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## Task
- **Task ID：** SA-213（REQ-189）
- **分支：** SA-213-swe-20261307
- **worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261307
- **交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-swe-20261347.md（CI FAIL 修正單）、/home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-round-limit-lead.md、/home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-verify-fail.md、/home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-merge-platform.md

## CI FAIL 根因（run 49256248116）
僅 `lint` job 的 module_lint 步驟失敗（build-test、windows-build、clippy 均通過）：loop_.rs 1394>1375、process_tool_call 159>141、settings.rs 1564>1543、worktree_access.rs 檔內測試 66>30。由 914a71d6 修正，9a5629ac 移除測試死碼。

## Commits（git log --oneline main..HEAD）
```
9a5629ac SA-213: 移除 worktree_access 測試中未使用的 test_settings（REQ-189）
914a71d6 SA-213: 修正 module lint 超標：worktree 設定與測試拆檔、process_tool_call 回到基準內（REQ-189）
325b2656 SA-213: 以 git 库根定位 worktree 狀態檔，修正進入/退出後找不到 state 的缺陷（REQ-189）
36ca7249 Merge branch 'main' into SA-213-swe-20261307
13ea366d SA-213: 修正 PR #113 review FAIL：baseRef 解析、worktree cwd 切換、Bash 工作樹隔離（REQ-189）
6ab5ab58 SA-213: 實作 worktree 存取隔離、.worktreeinclude 與 blockWritesOutsideWorkingDirectories（REQ-189）
31d953fd SA-213: 實作 worktree.baseRef 設定讀取與 blockWritesOutsideWorkingDirectories 欄位（REQ-189）
d7708962 SA-213: 修正 EnterWorktree／ExitWorktree 防護與 TUI 呈現（REQ-189）
dcd7011a SA-213: 實作 EnterWorktree／ExitWorktree worktree 工具（REQ-189）
```

## 改動檔案與原因
- `agent/src/tool/enter_worktree_tool.rs`（新）：EnterWorktree；`worktree.baseRef` fresh/head 解析、`.claude/worktrees` 外路徑需額外批准、set_current_dir 切換 cwd。
- `agent/src/tool/exit_worktree_tool.rs`（新）：ExitWorktree；移除前檢查未提交變更並確認、還原 cwd。
- `agent/src/tool/worktree_access.rs`（新）＋`worktree_access/tests.rs`：worktree 存取隔離、`.worktreeinclude`、`blockWritesOutsideWorkingDirectories`（含 Bash）；狀態檔以 `git rev-parse --git-common-dir` 定位庫根；`deny_message()` 供 loop 使用。
- `agent/src/loop_.rs`：派發前呼叫 `worktree_access::deny_message`；既有 global args 合併抽至 `loop_/merge_args.rs`（行為不變，為讓 `process_tool_call` 回到 lint 基準內）。
- `agent/src/tool/mod.rs`、`agent.rs`、`tool_render.rs`、`config/src/permission_rules.rs`：工具登記、KNOWN_TOOLS、TUI 呈現。
- `config/src/settings.rs`：`worktree` 區塊與 `permissions.blockWritesOutsideWorkingDirectories`；`WorktreeSettings` 放 `settings/worktree.rs`；既有 `ContextSettings` 純搬移至 `settings/context.rs`（`pub use` 保持公開路徑），讓 settings.rs 不超過 lint 基準。
- `scripts/module-baseline.json`：`--write-baseline` 下修（只降不升）。
- `docs/notes/swe/SA-213.md`：swe 筆記。

## 驗證（本機實跑，head 9a5629ac）
- `cargo check --workspace --tests`：Finished，無 error
- `cargo test --workspace --no-fail-fast`：55 個 test binary，passed=575 failed=0
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 127

## 驗收條件（REQ-189）
- EnterWorktree 依 `worktree.baseRef`（預設 fresh）建立 worktree 並切換 cwd；ExitWorktree 回原目錄，有未提交變更時先確認。
- worktree 內工具僅能存取 worktree 內或 `.worktreeinclude` 路徑；`blockWritesOutsideWorkingDirectories=true` 封鎖工作樹外寫入（含 Bash）。
- 進入／退出後狀態檔可被 ExitWorktree 與存取檢查讀到（以 git 庫根定位）。
- CI lint（module_lint）通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
