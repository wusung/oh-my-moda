**Task ID:** D-102
**PR:** #592 https://github.com/wusung/oh-my-moda/pull/592
**分支：** D-102-swe-20262186
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-102-swe-20262186
**Head：** 9351175ae1a7971674d05117f8fc95466c93a023
**標題：** D-102: 互動斜線命令共用主會話 skill_manager，外掛技能可由 /skill 觸發
**開立：** task_pr.py 2026-12-22 12:31:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

D-102 修正：互動模式斜線命令看不到外掛技能。SlashCommandHandler::handle_command 建立 temp agent 時未同步主會話的 skill_manager（loaded_skills + config.paths），導致經 --plugin-dir / --plugin-url / registry 載入的外掛技能在斜線命令中不可見，/skill <外掛技能名稱> 回 Unknown command。

## 修改

- `crates/oh-my-moda-agent/src/slash_commands.rs`：在 `SlashCommandHandler::handle_command` 建立 temp agent 後，從 live agent 同步 `skill_manager.loaded_skills` 與 `skill_manager.config.paths` 到 `temp_agent.skill_manager`，讓外掛技能可被 `/skill <名稱>` 找到。
- `crates/oh-my-moda-agent/tests/d102_plugin_slash_command_test.rs`：新增整合測試，驗證 plugin skill 可由 `/skill` 呼叫，未知命令仍回 Unknown command。

## 驗收

- `cargo check --workspace --tests` 無 error
- `cargo test -p oh-my-moda-agent` 409 passed（3 pre-existing auth 失敗未相關）、新增 2 測試全通過
- `cargo test -p oh-my-moda-cli` 未引入新失敗

## 依賴

D-092（PR #529）、D-101（PR #589）已合入 main，前置已滿足。

Co-Authored-By: Claude Code <noreply@anthropic.com>
