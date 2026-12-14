**Task ID:** SA-214
**PR:** #114 https://github.com/wusung/oh-my-moda/pull/114
**分支：** SA-214-swe-20261310
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-swe-20261310
**Head：** 1d1a0c8e52c9690b6eb2bdbf4c2dd29ae63a480a
**標題：** 修正 PR #114 review 失敗的四項缺陷（REQ-197）
**開立：** task_pr.py 2026-12-14 11:08:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-214
Assignee: swe-20261321
Branch: SA-214-swe-20261310
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-swe-20261310/oh-my-moda
Dispatch: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-214-swe-20261321.md

Commits ahead of main:
75222d8b SA-214: 實作會話暫存目錄 (REQ-197)
1d1a0c8e SA-214: 修正 PR #114 review 失敗的四項缺陷（REQ-197）

$ git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-swe-20261310 log --oneline main..HEAD

75222d8b SA-214: 實作會話暫存目錄 (REQ-197)
1d1a0c8e SA-214: 修正 PR #114 review 失敗的四項缺陷（REQ-197）

Changed files and reasons:
- crates/oh-my-moda-hooks/src/hook/tests.rs (modified): 同步更新 run_pre_tool_use 與 run_stop 的呼叫點，加上 FR-197-06 新增的 scratchpad_dir 參數，使 cargo test 編譯通過（實作缺陷，非需求變更）。
- crates/oh-my-moda-agent/src/scratchpad/tests.rs (modified): 修正 slugify 斷言期待值，依規格「所有非 [A-Za-z0-9] → -」應為 -tmp-my-project--1-0（測試期待值錯誤）。
- crates/oh-my-moda-agent/src/agent.rs (modified): Agent::run 在 scratchpad 停用（enabled=false）時不呼叫 loop_.set_scratchpad_dir(空路徑)，使 PreToolUse／Stop hook stdin 不帶 scratchpad_dir 欄位（FR-197-08）。
- crates/oh-my-moda-agent/src/scratchpad.rs (modified): 補 Windows 路徑分支 %TEMP%\ommd\<hash16>\<session-id>\scratchpad\（hash16＝SHA-256(slug) 前 16 hex），純 Rust SHA-256 輔助，無新增 crypto crate 相依。
- docs/qa/SA-214-windows-scratchpad.md (new): AC-197-10 Windows 路徑實作報告（無 Windows CI）。
- docs/notes/swe/SA-214.md (new): 本輪（2026-12-14 swe-20261321）筆記：結果／根因／教訓。

Acceptance criteria (per REQ-197 / FR-197-01..10):
- FR-197-01: session 啟動建立 scratchpad 目錄並導出路徑。
- FR-197-02: 權限豁免（deny 規則優先，plan 放行）。
- FR-197-03: system prompt 注入（bare 不注入說明段，機制照常）。
- FR-197-04: 生命週期（同壽命語義，不自帶刪除）。
- FR-197-05: OMMD_TMPDIR 覆寫 root。
- FR-197-06: hooks scratchpad_dir 欄位 + OMMD_SCRATCHPAD_DIR env。
- FR-197-07: OMMD_DEBUG debug log。
- FR-197-08: 失敗降級不 panic；hooks 停用時不帶 scratchpad_dir 欄位。
- FR-197-09: 安全（O_NOFOLLOW/fstat 驗證、拒異屬主/symlink）。
- FR-197-10: 文件（--help 說明；Windows 路徑實作報告）。

本機未編譯/未跑 cargo test（AGENTS.md：Rust 僅在 GitHub Actions 編譯）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
