**Task ID:** SA-051
**PR:** #892 https://github.com/wusung/oh-my-moda/pull/892
**分支：** SA-051-swe-20262521
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-051-swe-20262521
**Head：** 365e42e7f186c7d1f6ab1b546812004e214773b1
**標題：** Redo 修正 safe mode MCP/--agents/CLAUDE_CODE_SAFE_MODE 三個驗收缺口（REQ-051）
**開立：** task_pr.py 2026-12-27 14:30:38（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-051
分支: SA-051-swe-20262521
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-051-swe-20262521
本交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-051-swe-20262521.md

本次修正與原因：
PR #892 先前因「crates/ 沒有任何改動（純文件任務） merge-guard FAIL」與 CI lint FAIL（job=lint，module_lint 4 違規：main.rs 202>200 新違規；async_main 449>444、default.rs::run 252>248、interactive_loop 207>204 基準內變大）退回。
本輪在原分支上修正並重推：

1. 縮減 safe mode 三項修正（--mcp-config 回傳 McpConfig::empty；--agents 安全模式忽略；CLAUDE_CODE_SAFE_MODE 旗標）的行數：
   - app.rs：async_main 的 MCP 分支抽為 resolve_mcp_config_or_empty 輔助函式（449→444 行，回到基準值）。
   - main.rs：apply_safe_mode_env 併入 settings_env::apply，移除單獨呼叫（202→200 行，消除新違規）。
   - default.rs：--agents 忽略改為單行呼叫（252→248 行，回到基準值）。
   - interactive.rs：--agents 忽略改為 load_custom_agent_types 輔助函式（207→200 行，回到基準值）。
2. module_lint：MODULE-LINT OK 1106，無違規。
3. cargo check --workspace --tests：通過。
4. cargo test --workspace --no-fail-fast：d174（24 passed）與 d179（11 passed）通過；其餘 5 個測試目標失敗（d089_thinking、doctor、d194_expansion_limits、d106_default_retry、d115_redirect_key_guard）為與 safe mode 無關的預先存在問題，未由本任務修正。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-051-swe-20262521 log --oneline main..HEAD:
365e42e7f SA-051: 縮減 safe mode 修正行數使 module_lint 通過
295db0325 SA-051: 修正 d179 測試在 safe mode 下不期待 MCP 警告（SA-334 歸屬）
6cf5ade28 SA-051: 實作 safe mode MCP/--agents/CLAUDE_CODE_SAFE_MODE 修正（REQ-051）
5979292c7 SA-051: Redo 驗收腳本調整已知缺口斷言（D5／FR-051-01）

驗收條件（對齊 SA-051.md）：
- AC-051-01：一般與 safe mode 均可調用 bash 工具，僅 safe mode stderr 印「Safe mode」。
- AC-051-02：一般模式 MCP 啟動；safe mode 下 MCP 伺服器不載入（REQ-051 FR-051-02）。
- AC-051-03：safe mode --agents 忽略不驗證（rc=0）；--plugin-dir 有效 rc=0；一般無效 rc=1。
- AC-051-11：CLAUDE_CODE_SAFE_MODE=1/0 與 --safe-mode 均可調用 bash；1/true/yes/on 啟用 safe mode，stderr 印「Safe mode」。
- AC-051-14：skip（需 tmux 互動）。

退回條件歸屬說明：
- AC-051-02、AC-051-11：已記錄已知缺口，歸 SA-334（Pending，未派工）；本 redo 先行修正，PR 合併後 SA-334 可標記重複。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #892 211e46aa27358f9d296b7625fe4ce6b3d3438e8a（pr_merge.py）
