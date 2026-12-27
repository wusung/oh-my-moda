**Task ID:** D-204
**PR:** #888 https://github.com/wusung/oh-my-moda/pull/888
**分支：** D-204-swe-20262513
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-204-swe-20262513
**Head：** b51dd8a09d34ae0dc471bcf2cfacc1325064121f
**標題：** D-204: 將不存在的 /compact 提示改為 /autocompact 或 /clear
**開立：** task_pr.py 2026-12-27 08:50:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-204：畫面與文件多處提示執行不存在的 `/compact`，輸入後顯示 `Unknown command: /compact`。

變更：
- 將提示統一改為目前可用做法：`/autocompact` 重新開啟自動壓縮，或 `/clear` 開始新對話；並說明 `/clear` 不保留對話內容。
- 移除 docs/usage.md 的 `ommd /compact` 範例。
- 涉及檔：crates/oh-my-moda-agent/src/autocompact.rs、context_command.rs；crates/oh-my-moda-cli/src/commands/autocompact.rs；docs/usage.md。
- 新增單元測試並調整既有斷言，驗證提示含 /autocompact /clear 且不含 /compact。

驗證：
- cargo check --workspace --tests：通過。
- cargo test -p oh-my-moda-agent --lib autocompact：19 passed。
- cargo test -p oh-my-moda-agent --lib context_command：14 passed。
- module_lint：MODULE-LINT OK 1105，baseline 未調高。
- docs/notes/swe/D-204.md：已記錄做法與測試結果。

commit: b51dd8a09
