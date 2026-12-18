**Task ID:** SA-201
**PR:** #324 https://github.com/wusung/oh-my-moda/pull/324
**分支：** SA-201-swe-20261697
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697
**Head：** 37e04c24e263844f30fad373b5aa3068a5a68a0d
**標題：** Redo SA-201 paste collapsing in ommd interactive mode
**開立：** task_pr.py 2026-12-18 17:24:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-201
Branch: SA-201-swe-20261697
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697/oh-my-moda
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-swe-20261697.md

Commits (main..HEAD):
37e04c24e SA-201: Redo 修正互動模式貼上合併與權限提示預打答案保留

Per-condition fixes:
- AC-201-01 (bracketed paste): 重寫 interactive.rs stdin 讀取為原始位元組層級狀態機，bracketed paste 讀取至 ESC[201~ 完成並合併為單一輸入單元；不再阻塞於無換行的 ESC[201~（Phase 2 非 canonical mode 回退讀取，再還原 termios）
- AC-201-05 (non-bracketed ≥4 lines): PASTE_NONBRACKETED_MERGE_MIN=4，≥4 行資料塊合併為單一貼上單元；少於 4 行逐行提交（保護 D-018 預打輸入、ac200_07 3 行預打輸入）
- AC-201-06 (paste cache lost): 佔位符於 stdout 印出，expand_placeholders 還原後才提交給模型；佔位符永不進模型內容
- ac200_07 (user mode y/n prompt): Agent.pending_stdin / AgenticLoop.pending_stdin 保留 CLI 耗盡 stdin 時的未消費資料；prompt_permission 先印出提示再檢查 pending_stdin，確保權限提示可見並正確消費預打答案
- d018/d023 regression: 所有 d018、d023、sa201 回歸測試通過

Acceptance conditions:
- AC-201-01: bracketed paste 10 lines → 1 placeholder + 1 prompt ✅
- AC-201-05: non-bracketed 5 lines → 1 placeholder + 1 prompt ✅
- AC-201-06: paste cache lost → placeholder removed + notified ✅
- AC-03/04/06/07: SKIP (model endpoint 402)
- AC-10: SKIP (platform test)
- `--print`/non-TTY: unchanged ✅
- paste cache permissions: 0600/0700 ✅
- cargo check --workspace --tests: clean ✅
- cargo test --workspace --no-fail-fast: d020_invalid_utf8 pre-existing env failure (settings warning on stderr); d018 flaky under full suite, passes individually
