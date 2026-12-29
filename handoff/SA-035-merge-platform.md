**Task ID:** SA-035
**PR:** #949 https://github.com/wusung/oh-my-moda/pull/949
**分支：** SA-035-swe-20262556
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262556
**Head：** 27770903155662cdb331fec716b1ab4e115e65ab
**標題：** SA-035 第 2 段：--agent 套用到主會話
**開立：** task_pr.py 2026-12-29 08:22:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-035（第 2 段，PR #949 退回重推）
分支：SA-035-swe-20262556
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262556
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-035-swe-20262584.md

**本次修正（退回原因：CI build-test 5 項 FAIL＋與 main 衝突）**
- 合併 main（`agent.rs` 衝突）：採 main 的 `new_loop`，並將 `tool_filter` 補到 `agent/loop_setup.rs` 的 `new_loop`（lead 裁決）。
- 存留代理讀取改唯讀：`SessionStore::read_existing`（`oh-my-moda-agent/src/cli_session_store.rs`）不改 `runs`／`last_used_unix`；`session_agent.rs`（啟動）與 `interactive/session_switch.rs`（/clear）改用。根因：`load_existing` 會累計 runs，兩處只為讀欄位卻累計，`session_id`、`session_no_persistence`、`d124_` 的 runs 斷言因此失敗。切換到既有會話仍用 `load_existing`。
- 新增 `tests/it/sa035_session_runs.rs`：第一次 `--agent` 啟動存入會話，第二次 `--session-id` 續用不帶 `--agent`，斷言代理仍沿用且 runs 只加 1。

**未實作（退回檔無此條件，無項目排除）**：無。

**GitHub 測試（HEAD 277709031，逐組 QUICK PASS）**
- `oh-my-moda-cli d124_`：16 passed
- `oh-my-moda-cli session_`：125 passed
- `oh-my-moda-cli sa035_`：55 passed
- `oh-my-moda-cli fork_session`：6 passed
- `oh-my-moda-cli sa347_`：18 passed
- `oh-my-moda-agent --lib session`：35 passed
- `oh-my-moda-agent --lib agent::`：38 passed

**commit**：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262556 log --oneline main..HEAD` 見 PR commit 列表；本 head 為 277709031（合併 main）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
