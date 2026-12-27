**Task ID:** SA-051
**PR:** #892 https://github.com/wusung/oh-my-moda/pull/892
**分支：** SA-051-swe-20262521
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-051-swe-20262521
**Head：** 295db0325e7a29c71512e1c8b9667c0e02e67a53
**標題：** Redo 修正 safe mode MCP/--agents/CLAUDE_CODE_SAFE_MODE 三個驗收缺口（REQ-051）
**開立：** task_pr.py 2026-12-27 13:02:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-051
分支: SA-051-swe-20262521
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-051-swe-20262521/oh-my-moda
本交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-051-swe-20262521.md

本次修正與原因：
QA 驗收 SA-051.md ACCEPTANCE FAIL。AC-051-02 ❌（safe mode 下 `--mcp-config` MCP 伺服器仍載入）；AC-051-03（safe mode `--agents` 仍驗證 JSON 內容）；AC-051-11（CLAUDE_CODE_SAFE_MODE 環境變數未支援）。三者皆為 REQ-051 已記錄的已知缺口（D5／D6／FR-051-01），歸屬 SA-334（Pending，未派工）。本 redo 先行實作三項 safe mode 修正，使驗收條件符合 REQ-051；PR 合併後 SA-334 可標記重複。

1. AC-051-02：safe mode 下 `--mcp-config` 與各層 `.mcp.json` 不再讀取／啟動 MCP 伺服器（`setup.rs` `resolve_mcp_config` 在 safe mode 回傳 McpConfig::empty）。
2. AC-051-03：safe mode 下 `--agents` 忽略不驗證，內容無效亦不結束（rc=0；`default.rs`、`interactive.rs` 跳過代理類型載入）。
3. AC-051-11：行程環境變數 `CLAUDE_CODE_SAFE_MODE`（`1`/`true`/`yes`/`on`，不分大小寫）啟用 safe mode，並寫入 `CLAUDE_CODE_SAFE_MODE=1` 給子程序（`cli setup/settings_env.rs` `apply_safe_mode_env` + `main.rs`）。
4. 同步更新 `setup/safe_mode_notice.rs` 提示內容（MCP 與 `--agents` 改列為停用項目）；`tests/acceptance/SA-051.sh` 斷言（AC-051-03 預期 rc=0；AC-051-11 補上環境變數啟用 safe mode 的觀察點）；`tests/d174_safe_mode_policy.rs` `managed_denied_mcp_servers_apply` 改為斷言 safe mode 下 MCP 伺服器一律不運行。
5. docs/notes/swe/SA-051.md：補充 2026-12-27 swe-20262521 Redo 筆記（結果／根因／教訓）。
6. crates/oh-my-moda-cli/tests/d179_broken_settings_mcp.rs：新增 `assert_blocked`/`assert_started` 的 `safe_mode` 參數，安全模式下警告預期為 0 次、MCP 不運行（SA-334 歸屬，由 SA-051 redo 先行修正）。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-051-swe-20262521 log --oneline main..HEAD:
295db0325 SA-051: 修正 d179 測試在 safe mode 下不期待 MCP 警告（SA-334 歸屬）
6cf5ade28 SA-051: 實作 safe mode MCP/--agents/CLAUDE_CODE_SAFE_MODE 修正（REQ-051）
5979292c7 SA-051: Redo 驗收腳本調整已知缺口斷言（D5／FR-051-01）

驗收條件（對齊 SA-051.md）：
- AC-051-01：一般與 safe mode 均可調用 bash 工具，僅 safe mode stderr 印「Safe mode」。
- AC-051-02：一般模式 MCP 啟動；safe mode 下 MCP 伺服器不載入（REQ-051 FR-051-02）。
- AC-051-03：safe mode --agents 忽略不驗證（rc=0）；--plugin-dir 有效 rc=0；一般無效 rc=1。
- AC-051-11：CLAUDE_CODE_SAFE_MODE=1/0 與 --safe-mode 均可調用 bash；1/true/yes/on 啟用 safe mode，stderr 印「Safe mode」。
- AC-051-14：skip（需 tmux 互動）。

本機驗證：
- cargo check --workspace --tests：通過（exit code 0）。
- cargo test --workspace --no-fail-fast：d174（24 passed）與 d179（11 passed）均通過；其餘 5 個測試目標失敗（d089_thinking、doctor、d106_default_retry、d115_redirect_key_guard）為與 safe mode 無關的預先存在問題，未由本任務修正。

退回條件歸屬說明：
- AC-051-02、AC-051-11：已記錄已知缺口，歸 SA-334（Pending，未派工）；本 redo 先行修正，PR 合併後 SA-334 可標記重複。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
