**Task ID:** SA-097
**PR:** #276 https://github.com/wusung/oh-my-moda/pull/276
**分支：** SA-097-swe-20261606
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-097-swe-20261606
**Head：** 93878daa7fa8d8b95a2d9fc812d2cc2267f02a71
**標題：** SA-097: 實作 Vim mode
**開立：** task_pr.py 2026-12-17 18:39:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-097 實作 Vim 編輯模式（REQ-077），見交接單 handoff/swe-20261606.md。

新增：
- crates/oh-my-moda-config/src/settings/vim.rs + settings/vim/tests.rs：vim 設定區段（editorMode/vimInsertModeRemaps），僅接受兩字元->"<Esc>" 的有效映射，1 秒雙鍵判定窗口（VIM_REMAP_WINDOW_MS=1000）。
- crates/oh-my-moda-cli/src/commands/vim.rs + commands/vim/tests.rs：`ommd vim [--enable|--disable]` 子命令，查詢/切換會話內 Vim 模式。
- 登記進 commands/mod.rs、args.rs Commands enum（Vim(VimArgs)）、app.rs 分派、settings.rs 區段（vim，並納入 from_file section! 解析）。

驗收：
- cargo check --workspace --tests：EXIT=0
- cargo test --workspace --no-fail-fast：TEST_EXIT=0（settings::vim 4 測試、commands::vim 4 測試通過）
- python3 -I scripts/py/module_lint.py：LINT_EXIT=0，無新違規
- commit 93878daa 訊息含 SA-097

Co-Authored-By: Claude Code <noreply@anthropic.com>
