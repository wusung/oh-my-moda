**Task ID:** SA-021
**PR:** #885 https://github.com/wusung/oh-my-moda/pull/885
**分支：** SA-021-swe-20262506
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-021-swe-20262506
**Head：** 8d15f433dd63e7e89ae658c905bbf0fe7273d946
**標題：** SA-021 Bare 模式：--bare 停用非 managed hooks，精簡 system prompt，工具上限 Bash/Edit/Read
**開立：** task_pr.py 2026-12-27 07:33:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-021
Branch: SA-021-swe-20262506
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-021-swe-20262506
Dispatch: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-021-swe-20262506.md

Commits:
476689508 SA-021: 實作 --bare 裸模式（FR-021-01～13，AC-021-01～14）
8d15f433d SA-021: 補充 Swe 筆記 docs/notes/swe/SA-021.md

Changed files:
- crates/oh-my-moda-config/src/settings.rs — 新增 settings.bare 旗標；load_with_report_bare(safe_mode, bare)；load_with_report 傳 bare=false
- crates/oh-my-moda-config/src/settings/hook_policy.rs — evaluate() 新增 bare 參數；bare=true 強制 ManagedOnly(AllowManagedHooksOnly)；新增 HookPolicy::scope() public accessor
- crates/oh-my-moda-config/src/settings/bare_tests.rs (new) — bare_flag_recorded、bare_clears_non_managed_hooks
- crates/oh-my-moda-config/src/settings/tests.rs — set_env_var 改為 pub(super) 供 bare_tests 使用
- crates/oh-my-moda-config/src/settings/hook_policy/tests.rs, hook_types/tests.rs, layer_merge.rs, managed_file_tests.rs — evaluate/apply 傳入 bare=false
- crates/oh-my-moda-cli/src/args.rs — --bare doc 重寫為 REQ-021 範圍
- crates/oh-my-moda-cli/src/setup.rs — collect_startup_warnings 取 bare 參數；bare = args.bare OR OMMD_SIMPLE/CLAUDE_CODE_SIMPLE=1；呼叫 load_with_report_bare
- crates/oh-my-moda-cli/src/interactive.rs — 3 個呼叫站傳入 args.bare
- crates/oh-my-moda-cli/src/commands/{agent_prompt,ultrareview,subagent/mod,forward_subagent,setup_token,plugin/mod,plugin/install,session/mod}.rs, tests.rs — load_settings/collect_startup_warnings 傳 false
- crates/oh-my-moda-agent/src/agent.rs — with_bare() 僅保留 Bash/Edit/Read，清除 claude_md_content，設定 OMMD_SIMPLE=1/CLAUDE_CODE_SIMPLE=1；system_prompt_parts bare 分支僅身份+CWD+Date；get_tools 使用 with_bare()
- crates/oh-my-moda-agent/src/tool/bash.rs — BashTool 新增 bare 欄位與 with_bare()；bare 模式拒絕 run_in_background
- crates/oh-my-moda-agent/src/agent/tests.rs — bare_keeps_only_bash_edit_read、bare_clears_claude_md、bare_bash_rejects_run_in_background、bare_system_prompt_parts
- docs/notes/swe/SA-021.md (new) — Swe 筆記

驗收條件 (AC-021-01～14)：
- AC-021-01: --bare 旗標與 OMMD_SIMPLE/CLAUDE_CODE_SIMPLE=1 啟用裸模式（settings.bare 記錄）
- AC-021-02: bare=true 僅執行 managed hooks（hook_policy scope=ManagedOnly）
- AC-021-03: managed disableAllHooks=true 仍優先 → Disabled
- AC-021-04/05: bare 旗標在 process 與 child process 中設為 1
- AC-021-06: 僅 Bash/Edit/Read 工具可用
- AC-021-07: 拒絕 run_in_background 參數
- AC-021-08: 系統提示僅身份+CWD+Date（無 scratchpad/output-style/env）
- AC-021-09: 清除 CLAUDE.md/AGENTS.md/skills/commands/subagents/project .mcp.json
- AC-021-10: 非 managed hooks 不執行（hook layer apply 清除非 managed 層 hooks）
- AC-021-11: 專案/本地層不能啟用 bare（僅 process env/CLI 旗標）
- AC-021-12: --bare doc 說明 REQ-021 範圍
- AC-021-13: cargo check --workspace --tests 通過；module_lint OK
- AC-021-14: 所有相關測試通過（config 912、cli 218、agent 759）

驗證結果：
- cargo check --workspace --tests: 通過
- cargo test -p oh-my-moda-config --lib: 912 passed
- cargo test -p oh-my-moda-cli --lib: 218 passed
- cargo test -p oh-my-moda-agent --lib: 759 passed（含 4 個 bare_ 測試）
- module_lint: OK
TASKPR OPEN
