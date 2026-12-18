**Task ID:** D-028
**PR:** #309 https://github.com/wusung/oh-my-moda/pull/309
**分支：** D-028-swe-20261684
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-028-swe-20261684
**Head：** 5f2fa78970beedf4d45ed7aee67c5064c52fa6b0
**標題：** 修復 SA-078 跨工作樹寫入缺陷（D-028）
**開立：** task_pr.py 2026-12-18 10:36:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-028
**Branch:** D-028-swe-20261684
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-028-swe-20261684/oh-my-moda
**Original handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-028-swe-20261684.md

## 摘要
修復 SA-078-swe-ommd 跨工作樹寫入缺陷：agent 身處 worktree A 卻可寫入 worktree B 檔案（main.rs、device_code_flow.rs），違反 AGENTS.md Git Worktree §1 隔離規則。

## 缺陷根因
`worktree_access::current_worktree_root()` 僅依賴 `.enter_worktree_state.json` state 檔。
CLI 在 git worktree 內直接啟動（未經 EnterWorktreeTool、亦無 `--worktree` 參數）時 state 檔不存在，
`current_worktree_root()` 回傳 `None`，`is_path_allowed` 規則 1 一律允許所有存取，worktree 隔離形同虛設。

## 修改
- `crates/oh-my-moda-agent/src/tool/worktree_access.rs`：
  - `current_worktree_root()` 優先讀 state，無 state 時 fallback 偵測 cwd 所在的 git worktree 根（`git rev-parse --show-toplevel`），使 worktree 隔離在 CLI 直接於 worktree 內啟動時仍能正常施加，禁止跨工作樹存取（REQ-189 FR-189-04/09）。
  - 新增 `worktree_access::write_state()` 公共函數，持久化 current_worktree 與 original_dir。
- `crates/oh-my-moda-cli/src/setup.rs`：
  - `setup_worktree` 建立 worktree 並切換 cwd 後，呼叫 `write_state` 綁定當前 worktree。
- `crates/oh-my-moda-agent/src/tool/worktree_access/tests.rs`：
  - 新增 `test_current_worktree_root_cwd_fallback` 與 `test_write_state_then_current_worktree_root` 單元測試（測試不放實作檔）。

## 驗收條件
- `cargo check --workspace --tests` 無 error、無新增 warning。
- `cargo test --workspace --no-fail-fast`：新增 2 個 worktree_access 測試通過；其餘失敗（`test_no_progress_aborts_on_repeated_identical_tool_calls`、`test_plan_mode_readonly_and_nonreadonly`、`boot2_tool_loop` 等）為預先存在，與本修改無關。
- `git log --oneline main..HEAD`: 5f2fa7897 D-028: 修復 SA-078 跨工作樹寫入缺陷，綁定 worktree 根於 cwd
