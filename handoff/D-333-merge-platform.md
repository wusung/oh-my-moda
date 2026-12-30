**Task ID:** D-333
**PR:** #1045 https://github.com/wusung/oh-my-moda/pull/1045
**分支：** D-333-swe-20262701
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-333-swe-20262701
**Head：** 7fad8fa4b8680db4408a614c5d4e68cff5569fe0
**標題：** HTTP MCP 伺服器支援 MCP 2026-07-28
**開立：** task_pr.py 2026-12-30 20:16:49（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-333
分支: D-333-swe-20262701
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-333-swe-20262701
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-333-swe-20262701.md

## 目的

HTTP MCP 伺服器支援 MCP 2026-07-28（REQ-261 FR-261-09）。stdio 已由 D-307 完成。

## 行為變更（寫入 changelog）

- 連線時先送 `server/discover` 判斷伺服器版本；不是新版就改用原本的 `initialize`。舊版伺服器除了多一次探測，行為不變。
- 新版連線的請求帶 `_meta`、`MCP-Protocol-Version: 2026-07-28`、`Mcp-Method`、`Mcp-Name`，不使用 session，不開 GET，回應中斷時不接續。
- 工具參數有 `x-mcp-header` 標註時，另外放進 `Mcp-Param-<名稱>` 標頭。標註不合規格的工具不列出，原因寫在 debug log。
- 伺服器對 `tools/call` 回 `-32020` 時，重新列出工具後重試一次。
- 伺服器宣告 `tools.listChanged` 時，以 `subscriptions/listen` 訂閱工具清單變動。
- 設定的 `headers` 不能覆寫 `Mcp-Method`、`Mcp-Name`、`Mcp-Param-*`。

## 一併修正

`ommd respawn` 送出結束訊號時，stdio 伺服器若比 ommd 先結束，會被多啟動一次。這是 main CI `d145_env_background::respawn_reapplies_the_current_settings` 偶發失敗的原因。現在先等 0.3 秒，確認 ommd 不是正在結束才重新啟動。

## 未做

- `events/*` 與 `notifications/events/*` 屬 D-098。本 PR 做到任何方法都能以新版格式送出，訂閱串流收到的通知會交給既有的通知處理。
- 新版伺服器的資源變動通知。
- CLI 測試只驗證 `-p` 呼叫工具；訂閱由 mcp crate 的 `d333_subscriptions` 驗證。

## 測試（GitHub Actions）

| 測試 | 通過 | commit | run |
|---|---|---|---|
| `oh-my-moda-mcp --lib` | 55 | `2d391431e` | 52736240224 |
| `oh-my-moda-mcp`（整合測試全部） | 155 | `2d391431e` | 52736566654 |
| `oh-my-moda-cli d114_` | 63 | `2c89a7ec9` | 52738079003 |
| `oh-my-moda-cli mcp` | 230 | `2c89a7ec9` | 52738524568 |
| `oh-my-moda-cli d333_` | 1 | `2c89a7ec9` | 52739454587 |
| `oh-my-moda-cli d307_` | 2 | `2c89a7ec9` | 52739831364 |
| `oh-my-moda-cli d145_` | 68 | `2c89a7ec9` | 52740236793 |

`mcp` 一組在 `2d391431e` 曾有 1 項失敗（run 52737034588）：`d114_mcp_env` 沒等會話連上遠端伺服器就開始計數。`2c89a7ec9` 只改該測試，產品碼相同，`oh-my-moda-mcp` 兩組因此沒有重跑。之後只併入 main；衝突只有 CLI `tests/it/main.rs` 的相鄰登記行。

第一次 PR CI（run 52741035489）有 4 項失敗，都在 `commands::mcp::health::tests`：假伺服器的回應把 `id` 寫死為 1，`initialize` 現在是第二個請求，因此對不上。已改為回覆請求的 `id`，斷言與產品碼不變。這些是執行檔的單元測試，快速測試跑不到，由本 PR 的 CI 驗證。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1045 50c5877378f1a5a4ad4b1438ffee37adf3d19e1d（pr_merge.py）
