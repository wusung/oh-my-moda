**Task ID:** SA-035
**PR:** #949 https://github.com/wusung/oh-my-moda/pull/949
**分支：** SA-035-swe-20262556
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262556
**Head：** 907fda8ac9d835c8c443b16b14efcfd3057cf5f1
**標題：** SA-035 第 2 段：--agent 套用到主會話
**開立：** task_pr.py 2026-12-29 08:28:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-035（第 2 段，PR #949 退回重推）
分支：SA-035-swe-20262556
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262556
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-035-swe-20262584.md

**本次修正（退回原因：CI build-test 5 項 FAIL、與 main 衝突）**
- 合併 main（`agent.rs` 衝突）：採 main 的 `new_loop`，`tool_filter` 補到 `agent/loop_setup.rs::new_loop`（lead 裁決）。
- 再合併 main（PR #948，`loop_setup.rs` 衝突）：`set_plugin_hooks` 與 `tool_filter` 兩行都保留（lead 裁決）。
- 存留代理讀取改唯讀：新增 `SessionStore::read_existing`（`oh-my-moda-agent/src/cli_session_store.rs`），不改 `runs`／`last_used_unix`；`session_agent.rs`（啟動）與 `interactive/session_switch.rs`（/clear）改用。根因：`load_existing` 會累計 runs，兩處只為讀欄位卻累計。切換到既有會話仍用 `load_existing`。
- 新增 `tests/it/sa035_session_runs.rs`：第一次 `--agent` 存入會話，第二次 `--session-id` 續用不帶 `--agent`，斷言代理沿用且 runs 只加 1。

**未實作（退回檔無此條件，無項目排除）**：無。

**GitHub 測試**
- HEAD 8fb4f51e8（本次 head）：`oh-my-moda-cli sa035_` 55 passed（run 52416322489）；`oh-my-moda-cli sa348_` 53 passed（run 52416505994）；`oh-my-moda-agent --lib agent::` 38 passed（run 52416743641）。
- HEAD 277709031（前一 head，僅差 PR #948 合併）：`d124_` 16、`session_` 125、`fork_session` 6、`oh-my-moda-agent --lib session` 35、`oh-my-moda-cli sa347_` 18 passed。
- 本機 `quick_test.py check oh-my-moda-cli`：QUICK PASS；`module_lint.py`：OK。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #949 882edfa2ed934d38a2e6b2eed7c59c81c729c2d5（pr_merge.py）
