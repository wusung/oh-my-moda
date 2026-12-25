**Task ID:** D-102
**PR:** #816 https://github.com/wusung/oh-my-moda/pull/816
**分支：** D-102-swe-20262433
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-102-swe-20262433
**Head：** acbef5fd18f3072b31a2be270b7ecb5931bfc32c
**標題：** D-102: 頂層 /<外掛技能> 分派
**開立：** task_pr.py 2026-12-25 12:54:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-102（Redo 修正，swe-20262436 接手；退回依據 `handoff/D-102-verify-fail.md`）

**分支：** D-102-swe-20262433　**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-102-swe-20262433

**退回項目：** 互動模式送出頂層 `/<外掛技能>`（`/qadir`）時，`interactive.rs` 只印出技能內文，未送進模型（模型請求 0 次，`tests/acceptance/D-102.sh` 的 `hit=False`）。

**本次修正與原因：**
- `SlashCommandHandler::top_level_skill_prompt`（`slash_commands.rs`）：頂層 `/<名稱>` 不在判定表內且解析為已載入或外掛技能時，回傳技能內文。
- `SkillManager::resolve_skill`：與 `/skill <名稱>` 共用查找路徑（loaded_skills → find_skill）。
- `interactive.rs` `handle_input_line`：技能內文取代輸入，走一般回合（`goal_loop::run_turn`），模型請求含技能內文。
- 未知名稱仍回 `Unknown command`；判定表（REQ-296 NFR-296-02）未改；`/skill <名稱>` 與 temp agent 同步程式未改。

**範圍逐條：** 退回檔僅列 #1～#3（頂層 `/<外掛技能>` 觸發）；無「屬其他任務／阻塞於其他 REQ」之未做項目。

**本機驗證：**
- `cargo check --workspace --tests`：Finished。
- `cargo test --workspace --no-fail-fast`：EXIT 0，合計 4637 passed／0 failed。
- `cargo test -p oh-my-moda-agent --test d102_plugin_slash_command_test`：7 passed（新增 `top_level_skill_prompt_returns_body_d102`、`top_level_skill_prompt_ignores_unknown_and_builtin_d102`）。
- `module_lint.py --repo <worktree>`：`MODULE-LINT OK 1029`。
- 未執行：`tests/acceptance/D-102.sh`（PTY 黑箱，依派工單由 qa 重跑 #1～#3）；本機 `cargo build` 被 cargo-gate 擋下（僅放行 check／test）。

**commit（main..HEAD）：**
```
acbef5fd1 D-102: 互動模式頂層 /<技能> 把技能內文送進模型
fc6f61aa0 D-102: 頂層 /<外掛技能> 分派
```
