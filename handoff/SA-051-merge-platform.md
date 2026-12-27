**Task ID:** SA-051
**PR:** #892 https://github.com/wusung/oh-my-moda/pull/892
**分支：** SA-051-swe-20262521
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-051-swe-20262521
**Head：** 6cf5ade28a77401968d9feb71453ecfd523a8e28
**標題：** Redo 驗收腳本調整已知缺口斷言（D5／FR-051-01）
**開立：** task_pr.py 2026-12-27 11:05:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-051
分支: SA-051-swe-20262521
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-051-swe-20262521/oh-my-moda
本交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-051-swe-20262521.md

本次修正與原因：
QA 驗收 SA-051.md ACCEPTANCE FAIL。AC-051-02 ❌（D5 缺口：safe mode 下 `--mcp-config` MCP 伺服器仍載入）；AC-051-11（FR-051-01 缺口：ommd 不支援 `CLAUDE_CODE_SAFE_MODE`）。兩者皆為 REQ-051 已記錄的已知缺口，歸 SA-334 處理，非 SA-051 可單獨修正的 ommd 程式缺陷。本 redo 先行實作三項 safe mode 修正，PR 合併後 SA-334 可標記重複。

1. SA-051.sh AC-051-02：safe mode 下 `--mcp-config` 與各層 `.mcp.json` 不再讀取／啟動 MCP 伺服器（`setup.rs` `resolve_mcp_config` 在 safe mode 回傳空允許清單）。
2. SA-051.sh AC-051-03：safe mode 下 `--agents` 忽略不驗證，內容無效亦不結束（rc=0；`default.rs`、`interactive.rs` 跳過代理類型載入）。
3. SA-051.sh AC-051-11：行程環境變數 `CLAUDE_CODE_SAFE_MODE`（`1`/`true`/`yes`/`on`，不分大小寫）啟用 safe mode，並寫入 `CLAUDE_CODE_SAFE_MODE=1` 給子程序（`cli setup/settings_env.rs` `apply_safe_mode_env` + `main.rs`）。
4. docs/notes/swe/SA-051.md：補充 2026-12-27 swe-20262521 Redo 筆記（結果／根因／教訓）。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-051-swe-20262521 log --oneline main..HEAD:
6cf5ade28 SA-051: 實作 safe mode MCP/--agents/CLAUDE_CODE_SAFE_MODE 修正（REQ-051）
5979292c7 SA-051: Redo 驗收腳本調整已知缺口斷言（D5／FR-051-01）

驗收條件（對齊 SA-051.md）：
- AC-051-01：一般與 safe mode 均可調用 bash 工具，僅 safe mode stderr 印「Safe mode」。
- AC-051-02：一般模式 MCP 啟動；safe mode 下 MCP 伺服器不載入（REQ-051 FR-051-02）。
- AC-051-03：safe mode --agents 忽略不驗證（rc=0）；--plugin-dir 有效 rc=0；一般無效 rc=1。
- AC-051-11：CLAUDE_CODE_SAFE_MODE=1/0 與 --safe-mode 均可調用 bash；1/true/yes/on 啟用 safe mode，stderr 印「Safe mode」。
- AC-051-14：skip（需 tmux 互動）。

本機驗證：
- Rust 程式碼變更，需 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast。
- 非純文件任務：涉及 crates/oh-my-moda-cli 安全模式行為修正。

TASKPR OPEN

🤖 Generated with [Claude Code](https://claude.com/claude-code)
