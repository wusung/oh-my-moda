**Task ID:** D-102
**PR:** #816 https://github.com/wusung/oh-my-moda/pull/816
**分支：** D-102-swe-20262433
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-102-swe-20262433
**Head：** 1d401984c5f119d496f2caf8d97dab5b705b6b02
**標題：** D-102: 頂層 /<外掛技能> 分派
**開立：** task_pr.py 2026-12-25 13:55:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-102（PR 檢查修正，swe-20262438 接手；退回依據 `handoff/D-102-verify-fail.md` 兩段：第一段互動模式 `/<技能>`；第二段 review FAIL acbef5fd1 安全問題）

**分支：** D-102-swe-20262433　**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-102-swe-20262433

**退回項目與處理：**
- 互動模式頂層 `/<外掛技能>` 只印出技能內文、未送模型（`tests/acceptance/D-102.sh` `hit=False`）：已於 acbef5fd1 修正（`interactive.rs` 技能內文取代輸入，走 `goal_loop::run_turn`）。
- 安全問題：遠端已認證用戶端送 `/deploy x` 可執行本機技能腳本。根因：`remote_control/slash.rs` `refusal` 只檢查判定表內名稱，判定表外名稱（含頂層技能）回 `None` 放行，經 `handle_command` `_ =>` 分支執行技能。修正：遠端改為白名單，判定表外名稱一律拒絕，不交給處理程式；`slash/tests.rs` 改為斷言 `/no-such-command`、`/deploy x`、`/qadir` 被拒絕，`/help` 放行（原測試斷言未知名稱放行，已隨之更正）。

**範圍逐條：** 退回檔兩段所列項目皆在本任務範圍內，全部已實作；無「屬其他任務／阻塞於其他 REQ」之未做項目。

**本機驗證（merge main 之後）：**
- `cargo check --workspace --tests`：Finished。
- `cargo test --workspace --no-fail-fast`：EXIT 0，合計 4638 passed／0 failed。
- `cargo test -p oh-my-moda-cli --bin ommd remote_control`：6 passed。
- `cargo test -p oh-my-moda-agent --test d102_plugin_slash_command_test`：7 passed。
- `module_lint.py --repo <worktree>`：`MODULE-LINT OK 1029`。
- 未執行：`tests/acceptance/D-102.sh`（PTY 黑箱，由 qa 重跑 #1～#3）；本機 `cargo build` 被 cargo-gate 擋下。

**commit（main..HEAD）：**
```
1d401984c Merge main into D-102-swe-20262433
7fba59a31 D-102: 遠端拒絕判定表外名稱（含頂層技能），堵住遠端執行本機技能
acbef5fd1 D-102: 互動模式頂層 /<技能> 把技能內文送進模型
fc6f61aa0 D-102: 頂層 /<外掛技能> 分派
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #816 ce127e6df7895d72b6f477e1dae3d02db8890294（pr_merge.py）
