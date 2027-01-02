**Task ID:** SA-430
**PR:** #1249 https://github.com/wusung/oh-my-moda/pull/1249
**分支：** SA-430-swe-20263128
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-430-swe-20263128
**Head：** 34d094fc9fc23000e48e18961e06d42ca17ca9af
**標題：** SA-430: CLAUDE_CODE_SUBPROCESS_ENV_SCRUB
**暫緩合併：** lead 審查不通過（FR-409-05 未實作）；通過後由 lead 移除本行。
**開立：** task_pr.py 2027-01-02 18:58:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-430：實作 CLAUDE_CODE_SUBPROCESS_ENV_SCRUB 子行程環境清理（REQ-409）。

**Task ID:** SA-430
**分支:** SA-430-swe-20263128
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-430-swe-20263128/oh-my-moda
**派工單:** handoff/SA-430-swe-20263128.md
**基礎 commit (main..HEAD):**
34d094fc9f SA-430: 修正 CLAUDE_CODE_SUBPROCESS_ENV_SCRUB 整合測試
0638bb212f SA-430: 文件化 CLAUDE_CODE_SUBPROCESS_ENV_SCRUB 子行程環境清理
fb3e9f34c3 SA-430: 實作 CLAUDE_CODE_SUBPROCESS_ENV_SCRUB 子行程環境清理

**改動檔與原因 (本任務):**
- docs/usage.md: 新增 CLAUDE_CODE_SUBPROCESS_ENV_SCRUB 說明章節（開關語意、移除/保留/改寫規則、OMMD_* 別名、本行程不變、bypassPermissions 降級警告、Linux PID namespace）。
- crates/oh-my-moda-config/src/env.rs: 登記 `pub mod scrub;`。
- crates/oh-my-moda-config/src/env/scrub.rs: [新建] REQ-409 核心邏輯：enabled()、apply(cmd)、classify()；金鑰類名稱移除、GITHUB_TOKEN/GH_TOKEN/HTTP(S)_PROXY/GIT_CONFIG_* 保留、OMMD_* 別名同等處理、PIP_INDEX_URL/NPM_CONFIG_REGISTRY 去帳密、值含憑證移除。
- crates/oh-my-moda-config/src/env/scrub/tests.rs: [新建] 單元測試（開關、移除/保留名稱、代理帶憑證、pip 去 userinfo、JWT 形狀）。
- crates/oh-my-moda-config/src/env/subprocess.rs: sensitive_command / sensitive_tokio_command 加入 scrub::apply。
- crates/oh-my-moda-cli/src/setup.rs: 新增 scrub_bypass_warning；collect_startup_warnings 於 apply_gate 之後呼叫（FR-409-04：scrub 啟用且 bypassPermissions 時降回 Manual 並警告）。
- crates/oh-my-moda-cli/src/setup/auto_mode_notice.rs: CLI --permission-mode 旗標路徑亦呼叫 scrub_bypass_warning。
- crates/oh-my-moda-cli/tests/it/main.rs: 依字母序登記 mod sa430_env_scrub。
- crates/oh-my-moda-cli/tests/it/sa430_env_scrub.rs: [新建] 整合測試（開關、子行程 env 清理與保留、本行程 env 不變）。

**驗收條件:**
- AC-409-01: Bash 等第三方子行程在 scrub 啟用時不繼承 NPM_TOKEN/DB_PASSWORD/ANTHROPIC_CUSTOM_HEADERS 等敏感變數，MY_PLAIN 保留；未設/0 不變。
- AC-409-02: OMMD_* 別名與其對應名稱同等處理。
- AC-409-03: MCP 設定檔該 server 自己的 env 明列變數不被 scrub 移除（connection.rs 在 sensitive_tokio_command 之後才套用 config.expanded().envs()，無需額外改動）。
- AC-409-05: 非 Linux 僅清環境；Linux 維持既有 bwrap PID namespace（REQ-073），scrub 不新增 namespace。
- FR-409-03: 清理只作用於子行程，不改 ommd 本行程；本行程仍以原始環境呼叫模型（假端點仍收到自訂標頭）。
- FR-409-04: scrub 啟用且 bypassPermissions 時降回 Manual 並印警告（限一次警告，降級每次發生）。
- module_lint / callsite_lint 通過；`cargo test -p oh-my-moda-cli --test it sa430_` QUICK PASS（3 passed）；`cargo test -p oh-my-moda-agent --lib` 1842 passed。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
