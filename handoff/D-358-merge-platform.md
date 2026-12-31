**Task ID:** D-358
**PR:** #1159 https://github.com/wusung/oh-my-moda/pull/1159
**分支：** D-358-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-358-swe-20262788
**Head：** c2dfede333196c133d7066c086fb1f01bdd29725
**標題：** D-358、D-359: 裸模式判定一致，且不啟動設定中的 MCP 伺服器
**開立：** task_pr.py 2027-01-01 03:31:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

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

🤖 Generated with [Claude Code](https://claude.com/claude-code)
