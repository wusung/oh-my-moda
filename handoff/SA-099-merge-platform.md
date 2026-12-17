**Task ID:** SA-099
**PR:** #278 https://github.com/wusung/oh-my-moda/pull/278
**分支：** SA-099-swe-20261612
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-099-swe-20261612
**Head：** 4156bebca175de45428eb039a7e2ea53405b19dd
**標題：** SA-099: 實作 Context command
**開立：** task_pr.py 2026-12-17 19:21:28（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-099
**分支:** SA-099-swe-20261612
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-099-swe-20261612/oh-my-moda
**派工單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/swe-20261612.md
**提交紀錄 (git log --oneline main..HEAD):**
4156bebc SA-099: 實作 Context command（REQ-080）

**改動檔案與原因:**
- crates/oh-my-moda-cli/src/commands/context.rs（新）：實作 `ommd context [all]`，含 context 使用量分解、80%/100% 容量警示、top 佔用項目與最佳化建議、`/context all` 逐項明細、本地 token 計數、ANSI 網格渲染與窄終端列表降級。
- crates/oh-my-moda-cli/src/commands/context/tests.rs（新）：單元測試（百分比與閾值、超限警告與釋放建議、`/context all` 展開、窄終端降級、bar 長度、建議對應）。
- crates/oh-my-moda-cli/src/commands/mod.rs（修）：登記 `context` 模組（依字母序插入）。
- crates/oh-my-moda-cli/src/args.rs（修）：在 `Commands` enum 新增 `Context { mode }` 變體（依字母序插入）。
- crates/oh-my-moda-cli/src/app.rs（修）：在 `run_command` 新增 `Commands::Context` 分派。

**驗收條件:**
- cargo check --workspace --tests：EXIT=0
- cargo test --workspace --no-fail-fast：本次改動之 context 測試 12/12 通過（d018_input_echo 為需 TTY 的既有互動式測試，單獨運行通過，非本次改動回歸）
- python3 -I scripts/py/module_lint.py：LINT_EXIT=0，未引入新違規
- commit 訊息含 SA-099（4156bebc）
- 以 task_pr.py open SA-099 開 task PR，寫 PR 紀錄 handoff/SA-099-merge-platform.md

不合併、不直接執行 gh、不移除 worktree。

**已合入：** PR #278 f5097337ce4c7e4db49d6417fd0ec0e3f057bb71（pr_merge.py）
