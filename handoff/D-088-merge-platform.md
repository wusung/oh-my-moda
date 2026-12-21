**Task ID:** D-088
**PR:** #562 https://github.com/wusung/oh-my-moda/pull/562
**分支：** D-088-swe-20262122
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-088-swe-20262122
**Head：** d532639dea6636dfe3649928f75500b2a5acd8b2
**標題：** D-088: 互動模式 /code-review／/review 背景執行並注入 task notification
**開立：** task_pr.py 2026-12-21 08:59:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-088: 互動模式 `/code-review`/`/review` 背景執行並注入 task notification

非 `ultra` 時以 `tokio::spawn` 背景執行審查，立即回到提示字元；審查完成後以 `[task-notification]` 注入主對話並觸發主模型回應。`-p` 路徑不經斜線指令處理，維持前景；`ultra` 同樣維持前景，直接等待 `code_review::command::handle` 完成。

## 變更
- `crates/oh-my-moda-agent/src/slash_commands.rs`：`SkillManager` 新增 `background_notifications`，`/code-review` 與 `/review` 改為呼叫 `handle_code_review_background`；非 ultra 時背景化、ultra 時前景。
- `crates/oh-my-moda-agent/tests/code_review_command_test.rs`：新增 `SlowModel`、`background_handler` 與三個 D-088 測試；修正 `background_handler` 重複 lock 導致的 Mutex 鎖死。

## 測試
`cargo test --test code_review_command_test`：17 passed, 0 failed。
`cargo check --workspace --tests`：無編譯錯誤。

Co-Authored-By: Claude Code <noreply@anthropic.com>
🤖 Generated with [Claude Code](https://claude.com/claude-code)
