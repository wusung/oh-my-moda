**Task ID:** SA-214
**PR:** #114 https://github.com/wusung/oh-my-moda/pull/114
**分支：** SA-214-swe-20261310
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-swe-20261310
**Head：** 57790838063a3c19781b160d5dd71ac3e544b446
**標題：** 修正 PR #114 CI FAIL：module_lint、Windows 編譯、scratchpad 測試掛載（REQ-197）
**開立：** task_pr.py 2026-12-14 20:46:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-214
Branch: SA-214-swe-20261310
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-swe-20261310
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-214-swe-20261339.md

本次修正與原因（head 67cb1b3b CI FAIL run 49260430696；本機依 ci.yml 逐 job 重現）：
- lint job MODULE-LINT FAIL 4 → OK：
  - crates/oh-my-moda-agent/src/loop_.rs 1396 > 基準 1375：AgenticLoop::new() 委派 with_system_prompt(None)＋設 render_tool_events（行為不變，免兩處重複初始化）；scratchpad 權限豁免判斷移到 scratchpad::exempts_permission。現為 1374。
  - scratchpad.rs::new 102 > 100：降級分支收斂為 Scratchpad::disabled()（印同一行 stderr 警告、回傳 enabled=false）。
  - default.rs::run 319 > 318、interactive.rs::interactive_loop 314 > 313：改用 Agent::with_bare(args.bare) builder，不增行。
  - scripts/module-baseline.json：依實際行數下修（loop_.rs 1374、main.rs 256、agent.rs::run 156；皆與 origin/main 或本分支實際值一致）。
- windows-build：scratchpad_root 的 #[cfg(not(unix))] 分支對 Result 呼叫 .filter（E0599），補 .ok()。本機 cargo check --workspace --target x86_64-pc-windows-gnu 0 error。
- 測試未掛載：scratchpad.rs 缺 #[cfg(test)] mod tests;，scratchpad/tests.rs 從未編譯。補上後修正 edition 2024 unsafe remove_var、改用 PermissionsExt；改以 OMMD_TMPDIR＋mutex 隔離（不改 HOME／cwd，避免干擾同行程其他測試）；新增 exempts_permission（deny 優先、停用不豁免）與 SHA-256 FIPS 180-4 向量測試。9 項全過。
- oh-my-moda/docs/qa/SA-214-windows-scratchpad.md：更正「CI 無 Windows 節點」為「Windows job 只 build 不跑測試」，更新測試清單。
- docs/notes/swe/SA-214.md：補 swe-20261339 筆記。

未在本機驗證：cargo clippy（本機 cargo gate 擋 clippy，交 CI 判定）。
已知既有 flaky：oh-my-moda-cli d018_input_echo 在 cargo test 多執行緒下偶發失敗（PTY 並行 fork 互擾，--test-threads=1 4/4 通過）；CI 以 nextest 每測試獨立行程執行，本次未改動。

Commits ahead of main:
57790838 SA-214: 修正 PR #114 CI FAIL：module_lint 超標、Windows 編譯錯誤、scratchpad 測試未掛載（REQ-197）
67cb1b3b Merge branch 'main' into SA-214-swe-20261310
f740af95 SA-214: 修正 PR #114 與 main 衝突，移除重複 Windows scratchpad QA 報告（REQ-197）
5613c119 SA-214: 修正 PR #114 review 失敗項目（REQ-197）
1d1a0c8e SA-214: 修正 PR #114 review 失敗的四項缺陷（REQ-197）
75222d8b SA-214: 實作會話暫存目錄 (REQ-197)

驗收條件（REQ-197 / FR-197-01..10、AC-197-10）：本機 cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast rc=0（583 passed、0 failed）；module_lint OK；Windows 目標 cargo check 0 error。CI（GitHub Actions）為最終判定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
