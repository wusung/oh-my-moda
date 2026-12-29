**Task ID:** D-315
**PR:** #954 https://github.com/wusung/oh-my-moda/pull/954
**分支：** D-315-swe-20262590
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-315-swe-20262590
**Head：** 8fd1b71f7ffe1c59ce58b450808ca17f6c3c6b85
**標題：** D-315: 遠端 MCP 伺服器回 401／403 時顯示 Server message
**開立：** task_pr.py 2026-12-29 09:57:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-315
**分支：** D-315-swe-20262590
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-315-swe-20262590
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-315-swe-20262590.md

## 缺陷

SA-359 批次 1b 造成：遠端 MCP 伺服器回 HTTP 401／403 且本體是 JSON-RPC `error` 時，`ommd mcp get` 只顯示「需要登入」狀態，不顯示 Server message。

## 改動

- `oh-my-moda-mcp/src/http.rs`、`server_error.rs`：401／403 保留 JSON-RPC `code` 與 `message`（已遮蔽、截斷），與 4xx 共用 `rpc_fields`。`Display` 文字不變。
- `oh-my-moda-cli/src/commands/mcp/health.rs`：新增 `HealthStatus::Denied`，只在有 JSON-RPC 錯誤時產生；無 JSON-RPC 時維持 `Unreachable`（AC-122-03）。
- `oh-my-moda-cli/src/commands/mcp/server_message.rs`：狀態行 `不可達（<狀態>；JSON-RPC 錯誤 <code>）` ＋ Server message。
- `oh-my-moda-cli/tests/it/d315_mcp_denied_message.rs`、`tests/it/main.rs`：新增 5 項測試。
- `docs/usage.md`、`docs/notes/swe/D-315.md`：文件與筆記。

## 驗收

- 改產品碼前：run 52427875893，(a)(b)(c)(e) 失敗、(d) 通過。
- 改後：`d315_` 5 passed（run 52428382439）；`oh-my-moda-cli sa359_` 20 passed（run 52428605823）；`oh-my-moda-cli mcp` 183 passed（run 52428827638）；`oh-my-moda-mcp sa359_` 41 passed（run 52429066911）。
- 本機：`quick_test.py check` 對 `oh-my-moda-mcp`、`oh-my-moda-cli` 皆 QUICK PASS（406a2d39b）；`module_lint.py` OK。
- `SA-131.sh` 項目 1b 由 lead 以 PR 的 CI 執行檔實跑。

## Commits

```
8fd1b71f7 D-315: usage.md 非 JSON-RPC 401 範例改為現行輸出
e43b664ff D-315: 文件——usage.md 補 401／403 Server message（v0.12.0 起）；筆記 docs/notes/swe/D-315.md
406a2d39b D-315: 401／403 且本體為 JSON-RPC error 時保留 code 與 message，mcp get 顯示 Server message
ee234b2ee D-315: 先寫測試：403／401＋JSON-RPC 錯誤應顯示 Server message（產品碼未改，預期失敗）
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #954 72a7d47987b7dec19e63b22bcbf5af3e252ee791（pr_merge.py）
