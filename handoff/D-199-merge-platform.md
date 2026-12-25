**Task ID:** D-199
**PR:** #825 https://github.com/wusung/oh-my-moda/pull/825
**分支：** D-199-swe-20262434
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-199-swe-20262434
**Head：** 1627e59407dc1b459fcc58af616ee9904c89acbb
**標題：** D-199: 工具執行中訊息在該批工具結束後送給模型
**開立：** task_pr.py 2026-12-26 01:34:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-199

**範圍：** REQ-308 FR-308-10、AC-308-11～15。工作中排入的一般訊息在工具批次全部結束後，隨工具結果送出（同一回合）；`run` 與 `run_streaming` 一致；`/`、`!` 命令不提前；訊息不影響權限判定。

**測試結果（本機）：**
- `cargo check --workspace --tests`：通過。
- `module_lint`：`MODULE-LINT OK 1029`。
- 新增 `crates/oh-my-moda-agent/tests/d199_mid_turn_messages.rs`（3 項）：通過。
- `cargo test --workspace --no-fail-fast`：三次比較，D-199 與 main 基準（9df977994）的失敗集合相同。

**與 main 相同的既有失敗（非 D-199 造成，依 lead 裁決 B）：**
- `outer_repo_settings`
- `submodule_settings`
- `auto_mode_reset::eof_and_ctrl_c_do_nothing`
- `import::eof_and_ctrl_c_do_nothing`
- `import_pick::eof_and_ctrl_c_do_nothing`
- `purge::eof_and_ctrl_c_do_nothing`
- `purge_all::eof_and_ctrl_c_do_nothing`
- `purge_all_each::eof_and_ctrl_c_do_nothing`
- `purge_each::eof_and_ctrl_c_do_nothing`
- `ultrareview::eof_and_ctrl_c_do_nothing`
- `commands::a_terminating_signal_restores_the_terminal`（偶發，main 第 2 次結果不完整）
- `unsaved_session_uses_a_private_directory_that_is_removed`（偶發）

根因追蹤由 D-286 承接。

**修正內容（測試）：** D-198 CLI 測試更新為 D-199 送達時序（固定底部區）；Plain 視圖維持回合結束送出（FR-308-09）。`enter_racing_a_prompt` 競態修正：等到請求實際含 racing 才斷言（300 次壓力測試通過）。

**交接單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-199-swe-20262434.md`

🤖 Generated with [Claude Code](https://claude.com/claude-code)
