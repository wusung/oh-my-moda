**Task ID:** D-358
**PR:** #1159 https://github.com/wusung/oh-my-moda/pull/1159
**分支：** D-358-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-358-swe-20262788
**Head：** e5ed851e03d97cd91bfabbf0ff65497e8d653414
**標題：** D-358、D-359: 裸模式判定一致，且不啟動設定中的 MCP 伺服器
**開立：** task_pr.py 2027-01-02 06:05:28（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-358
**分支:** D-358-swe-20262788

環境變數啟用的裸模式與 `--bare` 效果相同，且裸模式不再啟動設定中的 MCP 伺服器（D-358、D-359）。

- 裸模式在啟動時判定一次，之後各處只看同一個結果。以前用 `OMMD_SIMPLE=1`、`CLAUDE_CODE_SIMPLE=1` 啟用時，工具清單、指示檔、外掛等仍照一般模式載入。
- 使用者層、`--settings`、managed 設定的 `env` 可以啟用；專案與 local 層不可以。
- 裸模式只啟動 `--mcp-config` 指定的 MCP 伺服器。
- `ommd context`、`session`、`subagent`、`plugin` 等子命令也接受裸模式；背景工作階段的紀錄保留 `--bare`。

## 測試

Commit `3b2c044a3`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-config `--lib`：1329 項通過（run 53014363992）
- oh-my-moda-agent `--lib`：1724 項通過（run 53015856515）
- oh-my-moda-cli `--lib`：318 項通過（run 53019390080）
- oh-my-moda-cli `d358_`：5 項通過（run 53019959521）

之後併入最新 main（只解測試清單的相鄰行衝突），由本 PR 的 CI 重新驗證。

---

## 本次衝突解法（D-358 task PR #1159 重推）

在 worktree `D-358-swe-20262788` 執行 `git merge main`（不 rebase），兩邊皆保留，不放寬既有斷言。

衝突檔 `oh-my-moda/crates/oh-my-moda-cli/src/commands/session/mod.rs`：
- main 已將 `session` 重構為不建立 Agent、模型或 MCP 連線的純分派 shim（`pub(crate) fn run(cmd, args)`，對應 FR-219-11），工作樹的 `dispatch.rs` 自動合併為 main 版並呼叫該 2 參數同步簽名；故以 main 版為解，D-358 的裸模式行為已保留於自動合併的其他檔（config 載入與 agent `with_bare`）。
- 分支版的完整 SessionManager 實作（`async fn run(..., _mcp_config)`）與 main 的 `dispatch.rs` 簽名不相容，不採用。

衝突檔 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`：
- 依字母序一行一筆：將 `// d358`、`// d359` 預留註解換成 `mod d358_bare_env;`、`mod d359_bare_mcp;`；保留 main 的 `mod d375_in_place;` 與其它預留註解（d345/d350/d351/d353/d366/d374/d377）。

驗證：
- `python3 -I scripts/py/module_lint.py` → `MODULE-LINT OK 1689`（exit 0）
- `quick_test.py test oh-my-moda-cli d358_` → QUICK PASS，5 passed，0 failed
- `quick_test.py test oh-my-moda-cli d359_` → QUICK PASS，1 passed，0 failed

🤖 Generated with [Claude Code](https://claude.com/claude-code)
