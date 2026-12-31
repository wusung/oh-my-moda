**Task ID:** D-210
**PR:** #1099 https://github.com/wusung/oh-my-moda/pull/1099
**分支：** D-210-swe-20262774
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-210-swe-20262774
**Head：** 9d2ef2ad8c64620e627766f125913a208fb00834
**標題：** mcp add-json 只有 url 沒有 type 時報錯
**開立：** task_pr.py 2026-12-31 19:25:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-210
**分支:** D-210-swe-20262774

`ommd mcp add-json` 的 JSON 只有 `url`、沒有 `type` 時，改為報錯並以結束碼 1 停止，不寫入設定檔。與 Claude Code 相同。先前會註冊成 `http`，SSE 或 WebSocket 伺服器因此連不上。

錯誤訊息：`MCP server '<名稱>': Invalid configuration: it has a "url" but no "type". Add "type": "http" (or "sse" / "ws").`

**行為變更：** 依賴舊行為的腳本要在 JSON 補上 `"type"`。

不受影響：只有 `command`、同時有 `command` 與 `url` 的 JSON，以及設定檔、`--mcp-config` 與 Claude Desktop 匯入中只有 `url` 的伺服器（仍視為 `http`）。

`d207_mcp_server_type.rs` 中只有 `url` 的那一列改為預期失敗，其餘不變。

## 測試

Commit `9d2ef2ad8`：

- oh-my-moda-cli `d210_`：4 項通過（run 52954676125）
- oh-my-moda-cli `d207_`：9 項通過（run 52954912165）
- oh-my-moda-cli `sa316_`：16 項通過（run 52955225858）
- oh-my-moda-cli `d079_`：11 項通過（run 52955501595）
- oh-my-moda-cli `d151_`：24 項通過（run 52955769000）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1099 9df8282b7ac0995d5bdcef2269d8aa52dfdc0784（pr_merge.py）
