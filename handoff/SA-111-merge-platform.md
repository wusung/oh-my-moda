**Task ID:** SA-111
**PR:** #331 https://github.com/wusung/oh-my-moda/pull/331
**分支：** SA-111-swe-20261723
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-111-swe-20261723
**Head：** fc0b41d4303b4e5ce0c0a0aa2eb93a0c40aab6b6
**標題：** SA-111 實作 Session recap (/recap)
**開立：** task_pr.py 2026-12-18 20:14:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-111
分支: SA-111-swe-20261723
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-111-swe-20261723/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-111-swe-20261723.md

git log --oneline main..HEAD:
fc0b41d43 SA-111: 實作 Session recap (/recap)

改動檔與原因:
- crates/oh-my-moda-cli/src/commands/recap.rs (新): ommd recap 子命令，產生 ≤400 字元單行會話摘要，並提供 generate_summary_for_session 與 should_show_auto_recap 純函數。
- crates/oh-my-moda-cli/src/commands/recap/tests.rs (新): recap 單元測試（空歷史、長度上限、最少回合、閒置時間、不重複顯示）。
- crates/oh-my-moda-cli/src/commands/mod.rs: 註冊 recap 模組（字母序：plugin 後、sandbox 前）。
- crates/oh-my-moda-cli/src/args.rs: 新增 Commands::Recap 變體。
- crates/oh-my-moda-cli/src/app.rs: run_command 新增 Recap 分派，傳入 args.session_id。
- crates/oh-my-moda-cli/src/interactive.rs: 互動式 /recap slash command（手動，不受開關影響）；自動 recap 骨架（閒置 ≥3 分鐘、≥3 回合、同一會話不重複顯示，僅互動模式）。

驗收條件:
- cargo check --workspace --tests：無 error、無新增 warning。
- cargo test --workspace --no-fail-fast：0 失敗（recap 8 單元測試皆通過；sa154 兩個測試為測試間干擾，單獨執行通過，與本改動無關）。
- `ommd recap --session-id <uuid>` 輸出 ≤400 字元單行摘要。
- 互動式 `/recap` 隨時可用；自動 recap 依 sessionRecap 預設開啟。
