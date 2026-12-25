**Task ID:** D-102
**PR:** #816 https://github.com/wusung/oh-my-moda/pull/816
**分支：** D-102-swe-20262433
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-102-swe-20262433
**Head：** fc6f61aa0ab9cab695af26ea1062cb436909a4a0
**標題：** D-102: 頂層 /<外掛技能> 分派
**開立：** task_pr.py 2026-12-25 10:33:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-102（Redo）

**範圍：** `handle_slash_command` 的 `_ =>` 分支改為 `run_top_level_skill_or_unknown`：頂層 `/<名稱>` 不在判定表時，與 `/skill <名稱>` 共用查找路徑（loaded_skills → find_skill），找到即執行技能內文，找不到仍回 `Unknown command: {parts[0]}`。判定表（REQ-296 NFR-296-02）未改，互動與 `-p` 共用。`/skill <名稱>` 與 D-102 temp agent 同步程式未改。

**測試：**
- 先寫測試，未修正程式上 3 個新測試 FAILED（`Unknown command: /greet-plugin`）。
- 新增 `top_level_plugin_skill_{plugin_dir,plugin_url,registry}_d102`；既有 `plugin_skill_visible_to_slash_command_d102`、`unknown_command_still_unknown_d102` 斷言未改。
- `cargo test -p oh-my-moda-agent --test d102_plugin_slash_command_test`：5 passed。
- `cargo check --workspace --tests`：Finished。
- `cargo test --workspace --no-fail-fast`：兩次全量皆 exit 101，兩次均為 `d258_secret_echo::a_terminating_signal_restores_the_terminal` 與 `sa314_bash_output::unsaved_session_uses_a_private_directory_that_is_removed` FAILED（PTY 等待行程結束逾時）；兩者單獨執行皆 ok。`cargo test -p oh-my-moda-cli` 單獨執行 2461 passed／0 failed。
- `module_lint.py`：`MODULE-LINT OK 1029`。

**判定依據：** `handoff/D-102-redo-lead.md`；PM 判定 commit `829216f9f`（`docs/acceptance/D-102.md`）。
