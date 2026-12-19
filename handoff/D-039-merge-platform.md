**Task ID:** D-039
**PR:** #441 https://github.com/wusung/oh-my-moda/pull/441
**分支：** D-039-swe-20261903
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-039-swe-20261903
**Head：** f527c8f733a8bbaf530fcaf4e470c77402b432d0
**標題：** D-039: todo 測試改參數注入，消除 env 競態
**開立：** task_pr.py 2026-12-20 05:52:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-039: todo 測試改參數注入，消除 env 競態

- Task ID：D-039（defect，Medium）
- 分支：`D-039-swe-20261903`
- worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-039-swe-20261903`
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-039-swe-20261903.md`

### Commits（`git log --oneline main..HEAD`）
```
f527c8f73 D-039: TodoWrite session 路徑／id 改參數注入，測試不再 set_var
```

### 改動檔與原因
- `crates/oh-my-moda-agent/src/tool/todo.rs`：新增 `TodoContext { sessions_dir, session_id }`，`TodoWrite` 持有 `Option<TodoContext>`。`new()`（正式路徑）在每次 invoke 時照舊讀 `OMMD_SESSION_ID`／`OMMD_SESSIONS_DIR`，執行期行為不變；`with_context()` 供測試注入。解析邏輯抽成 `resolve_session()`，空 id 的錯誤訊息仍含 `OMMD_SESSION_ID`。
- `crates/oh-my-moda-agent/src/tool/todo/tests.rs`：每個測試各自建 TempDir＋Uuid 注入，不再 `env::set_var`；空 id 測試改為注入空字串（`empty_session_id_errors`）。

### 證據
- 修改前（`cargo test -p oh-my-moda-agent --lib tool::todo`，跑 3 次）：`3 failed`／`2 failed`／`3 failed`（session store error: No such file or directory）。
- 修改後（同一指令跑 5 次）：5 次都是 `test result: ok. 6 passed; 0 failed`。
- `cargo check --workspace --tests`：Finished。
- `cargo test --workspace --no-fail-fast`：只有 `d018_input_echo`（PTY 計時測試）在全套平行負載下失敗，判定與本 PR 無關：未套本 PR 的 HEAD 單獨跑也失敗，套上本 PR 後單獨跑 4/4 ok。其餘 target 都是 ok。
- `module_lint.py`：MODULE-LINT OK 336。
- 剩下仍 set_var 這兩個變數的位置（本 PR 未改）：`crates/oh-my-moda-agent/src/context_command/tests.rs:223、262`（`OMMD_SESSIONS_DIR`）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #441 abf850bd303fe3e95bb22cf717854e474f8ae5d3（pr_merge.py）
