**Task ID:** SA-214
**PR:** #114 https://github.com/wusung/oh-my-moda/pull/114
**分支：** SA-214-swe-20261310
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-swe-20261310
**Head：** 75222d8b4859e34a982064b7514bb37a51adbbcb
**標題：** SA-214 會話暫存目錄 (REQ-197)
**開立：** task_pr.py 2026-12-14 04:54:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-214
Assignee: swe-20261310
Branch: SA-214-swe-20261310
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-swe-20261310/oh-my-moda
Dispatch: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-214-swe-20261310.md

Commits ahead of main:
75222d8b SA-214: 實作會話暫存目錄 (REQ-197)

Changed files and reasons:
- crates/oh-my-moda-agent/src/scratchpad.rs (new): Scratchpad 結構體，會話啟動時建立 <root>/ommd-<uid>/<slug>/<session-id>/scratchpad/，root=OMMD_TMPDIR＞${TMPDIR:-/tmp}，slug=cwd 非英數字元替換為 -，目錄權限 0700；prompt_section() 產出 system prompt 說明段；is_within(path) 權限豁免判斷；scratchpad_root()、current_uid()、slugify()、check_uid_root()。
- crates/oh-my-moda-agent/src/scratchpad/tests.rs (new): 單元測試（不可寫 root 降級、創建 0700、slug 替換、is_within、disabled 不匹配、prompt_section 內容）。
- crates/oh-my-moda-agent/src/lib.rs: 註冊 pub mod scratchpad（字母序插入）。
- crates/oh-my-moda-agent/src/agent.rs: Agent 新增 bare/scratchpad_dir 欄位；run() 建立 Scratchpad、設 OMMD_SCRATCHPAD_DIR env、非 bare 時注入 prompt_section、呼叫 loop_.set_session_id() / set_scratchpad_dir()。
- crates/oh-my-moda-agent/src/loop_.rs: AgenticLoop 新增 scratchpad_dir 欄位與 set_scratchpad_dir()；permission_gate 新增 scratchpad_allow（scratchpad 內路徑且非 deny → Allow）；PreToolUse 與 Stop hook 呼叫傳 scratchpad_dir。
- crates/oh-my-moda-hooks/src/hook.rs: run_pre_tool_use / run_stop 新增 scratchpad_dir 參數，context JSON 加入 scratchpad_dir 欄位（OQ-6 裁決：Stop 同樣帶）。
- crates/oh-my-moda-agent/src/tool/bash.rs: 子程序 env 注入 OMMD_SCRATCHPAD_DIR（移除敏感憑證變數之後）。
- crates/oh-my-moda-cli/src/args.rs: 新增 --bare 旗標（REQ-197-03，zero injection）；AFTER_LONG_HELP 新增「SESSION SCRATCHPAD (REQ-197)」章節（FR-197-10 文件）。
- crates/oh-my-moda-cli/src/interactive.rs: agent.bare = args.bare（--print 路徑同 default.rs）。
- crates/oh-my-moda-cli/src/commands/default.rs: print_agent.bare = args.bare。
- crates/oh-my-moda-agent/Cargo.toml: dev-dependencies 新增 tempfile（workspace）。

Acceptance criteria (per REQ-197 / FR-197-01..10):
- FR-197-01: session 啟動建立 scratchpad 目錄並導出路徑。
- FR-197-02: 權限豁免（deny 規則優先，plan 放行）。
- FR-197-03: system prompt 注入（bare 不注入說明段，機制照常）。
- FR-197-04: 生命週期（同壽命語義，不自帶刪除）。
- FR-197-05: OMMD_TMPDIR 覆寫 root。
- FR-197-06: hooks scratchpad_dir 欄位 + OMMD_SCRATCHPAD_DIR env。
- FR-197-07: OMMD_DEBUG debug log。
- FR-197-08: 失敗降級不 panic。
- FR-197-09: 安全（O_NOFOLLOW/fstat 驗證、拒異屬主/symlink）。
- FR-197-10: 文件（--help 說明 bare 不會自動知道路徑）。

Note: 本機未編譯/未跑 cargo test（AGENTS.md：Rust 僅在 GitHub Actions 編譯）。
