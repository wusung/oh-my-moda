**Task ID:** D-307
**PR:** #1038 https://github.com/wusung/oh-my-moda/pull/1038
**分支：** D-307-swe-20262684
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-307-swe-20262684
**Head：** a275a14c998d08109b75e3dc73c46316937f3536
**標題：** stdio MCP 伺服器支援 2026-07-28 協定，自動判斷新舊版
**開立：** task_pr.py 2026-12-30 17:09:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-307
分支: D-307-swe-20262684
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-307-swe-20262684
交接單與審查紀錄: /home/ubuntu/Workspace/oh-my-moda/handoff/D-307-swe-20262684.md
REQ: REQ-261（FR-261-09，stdio 部分）

## 問題

MCP 2026-07-28 移除 `initialize`，改用 `server/discover` 協商版本。ommd 只會送 `initialize`，因此只支援新版協定的 stdio 伺服器無法連線。

## 行為變更

- stdio 伺服器先送 `server/discover` 判斷新舊版：新版伺服器的每個請求都帶 `_meta` 三個欄位，不再送 `initialize`；舊版伺服器照常握手。同一次執行中會記住判斷結果。
- 不回應未知方法的舊版伺服器，第一次連線會多等，上限為 5 秒與 `MCP_TIMEOUT` 一半取小者；總時間仍不超過 `MCP_TIMEOUT`。因探測而結束的伺服器會重新啟動一次，直接用舊版握手；ommd 正在結束時不重新啟動。
- 新版伺服器宣告 `tools.listChanged` 時，訂閱工具清單變動，變動後使用新的清單。
- 伺服器只支援 ommd 不支援的版本時報錯，列出雙方版本。
- 新版伺服器回 `input_required` 時，該次呼叫失敗並說明尚未支援。

## 改動

- `oh-my-moda-mcp`：新檔 `era.rs`（判斷與快取）、`modern.rs`（新版握手）；`connection.rs`、`transport.rs`、`client.rs` 接線。
- 測試：`d307_stdio_era.rs`、`d307_subscriptions.rs`、假伺服器 `fake_discover_server.py`；CLI 的 `d307_mcp_subscriptions.rs`。
- `docs/usage.md`、`docs/notes/swe/D-307.md`。

## 不在本次範圍

- HTTP 傳輸的新版協定（D-333）；遠端伺服器仍以舊版協定連線。
- 新版伺服器的資源變動通知。

## 測試（GitHub Actions）

| 套件與過濾 | commit | 結果 |
|---|---|---|
| `oh-my-moda-mcp --lib` | `5c412076e` | 43 過，0 失敗（run 52709712618） |
| `oh-my-moda-mcp` 整合測試 | `5c412076e` | 131 過，0 失敗（run 52709944571） |
| `oh-my-moda-cli mcp` | `5c412076e` | 226 過，0 失敗（run 52710285262） |
| `oh-my-moda-cli d307_` | `5c412076e` | 1 過，0 失敗（run 52710834751） |
| `oh-my-moda-cli d307_` | `e6b9856b5`（較早版本） | 編譯失敗（run 52708240713）：匯入誤刪，之後已還原 |

第一次 PR CI（`b9353e9c3`，run 52712335318）有 1 項失敗：`d145_env_background::respawn_reapplies_the_current_settings`。原因是 ommd 收到結束訊號時會先關閉 MCP 伺服器，還在探測的連線誤判成伺服器自行結束而再啟動一次。`a275a14c9` 修正，並新增測試 `d307_servers_are_not_restarted_while_exiting`。修正後重跑：

| 套件與過濾 | commit | 結果 |
|---|---|---|
| `oh-my-moda-mcp` 整合測試 | `a275a14c9` | 131 過，0 失敗（run 52716571627） |
| `oh-my-moda-cli d307_` | `a275a14c9` | 2 過，0 失敗（run 52717125715） |
| `oh-my-moda-cli d145_` | `a275a14c9` | 68 過，0 失敗（run 52717595169） |

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1038 9e4dc2e2a9487e8e1f0c1442407ef0beae64e0f5（pr_merge.py）
