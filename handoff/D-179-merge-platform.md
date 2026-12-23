**Task ID:** D-179
**PR:** #685 https://github.com/wusung/oh-my-moda/pull/685
**分支：** D-179-swe-20262295
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-179-swe-20262295
**Head：** 5d272511e9a10a83b8c328164cf107b1212e8326
**標題：** D-179: 設定檔損毀時不啟動 MCP 伺服器
**開立：** task_pr.py 2026-12-23 09:58:34（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
設定檔（managed、使用者、專案、local、`OMMD_SETTINGS_FILE`）存在但無法讀取或解析時，`deniedMcpServers` 規則原本會整份消失，被禁止的 MCP 伺服器程式會在會話啟動時執行。現在只要有任一損毀檔，本次就不啟動也不連線任何 MCP 伺服器。

- **Task ID：** D-179（REQ-115 FR-115-13、AC-115-12～17）
- **分支：** D-179-swe-20262295
- **Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-179-swe-20262295
- **交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-179-swe-20262295.md

## Commit
```
5d272511e Merge branch 'main' into D-179-swe-20262295
050b931d8 D-179: 併入 main，解 layer_merge.rs 的 use 衝突
d0f2f4155 D-179: 設定檔損毀時不啟動任何 MCP 伺服器
```

## 改動
- `oh-my-moda-config/src/settings/broken_files.rs`（新）：損毀判定，非 managed 層的權限載入（`layer_merge.rs`）與 `DeniedMcpServers::load()` 共用。
- `oh-my-moda-config/src/denied_mcp.rs`：移除自己的 YAML 讀檔函式，改記錄損毀檔清單。
- `oh-my-moda-cli/src/setup.rs`：`resolve_mcp_config()` 在損毀時回傳空清單，不詢問也不寫入 `.mcp.json` 核准；stderr 警告一次。
- `oh-my-moda-cli/src/commands/mcp/`：`list`、`get` 顯示「未檢查」、結束碼 0；`login` 報錯、結束碼 1；其他子命令不變。
- `docs/usage.md`、`docs/notes/swe/D-179.md`。

## 行為差異
`.json` 設定檔現在只認有效的 JSON。含註解或結尾逗號的檔以前 `deniedMcpServers` 仍有效，現在算損毀（與權限的判定相同）。其餘差異見交接單 Reply。

## 驗收條件與測試
AC-115-12～17 對應 `crates/oh-my-moda-cli/tests/d179_broken_settings_mcp.rs`（11 項，互動案例用 pty）。ommd 目前不載入外掛的 `mcpServers`，AC-115-14 的外掛案例沒有「正常時會啟動」的對照。

- `oh-my-moda-cli`：1263 passed、0 failed
- `oh-my-moda-config`：541 passed、0 failed
- 其餘 crate：945 passed、2 failed；`output_is_unchanged_without_rules` 與 `ac24_tls_certificate_failure_is_not_retried` 單獨重跑 3 次都通過，本 PR 沒有改這兩個 crate

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #685 1d9f8c5650a8c07ac6d0e9dfdef99efab7206a4b（pr_merge.py）
