**Task ID:** D-207
**PR:** #713 https://github.com/wusung/oh-my-moda/pull/713
**分支：** D-207-swe-20262324
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-207-swe-20262324
**Head：** b756e7096dd4943351e236f2e6d9bdb08459ee82
**標題：** D-207: MCP 伺服器類型統一判定，serverCommand 規則不再被 url 繞過
**開立：** task_pr.py 2026-12-23 16:07:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-207
**分支：** D-207-swe-20262324
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-207-swe-20262324
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-207-swe-20262324.md

## 問題
MCP 伺服器同時寫 `command` 與 `url` 時，ommd 會啟動 `command`，`deniedMcpServers` 的 `serverCommand` 規則卻不會命中，因為各處各自判斷伺服器類型。

## 改動
- 新增 `oh-my-moda-config/src/mcp_transport.rs`：有 `type` 依 `type`；沒有時有 `command` 為 stdio，否則為遠端；不認得的 `type` 不啟動也不連線。
- 政策、連線、核准畫面、健康檢查、`mcp list`／`get`／`login`、`add-json`、Claude Desktop 匯入都改用它，只使用該類型的欄位。
- `serverUrl` 規則符合時，不論類型都隱藏。
- 核准畫面在不會使用的欄位名稱後標示「（不會使用）」。
- `docs/usage.md` 說明類型的決定方式；`docs/notes/swe/D-207.md` 為筆記。

## 請審查者留意
- `ac115_08_server_command_exact_match` 有一條斷言反轉：原本斷言「有 url 就不受 serverCommand 影響」，正是本缺陷。
- `--mcp-config` 原本忽略 `type`，現在會依它決定類型；`type: "http"` 不再啟動 `command`，`ws` 等不支援的類型也不再啟動。
- `add-json` 只有 `url`、沒有 `type` 時改註冊為 `http`（原本為無法使用的 `stdio`）。
- Claude Desktop 匯入會保留 `headers`。

## 驗收
N1～N5 由 `oh-my-moda-cli/tests/d207_mcp_server_type.rs` 驗證（修正前 7 項失敗，修正後 8 項通過），`-p` 與互動模式都有測。N6 的既有測試全部通過。

併入最新 main 後，本機結果：`cargo check --workspace --tests` 通過；CLI 1594 項、config／mcp／agent 1506 項測試通過，0 失敗；module lint 通過。

## Commits
- b756e7096 Merge branch 'main' into D-207-swe-20262324
- 291c614e1 Merge branch 'main' into D-207-swe-20262324
- 64dd17b6b D-207: MCP 伺服器類型統一判定，serverCommand 規則不再被 url 繞過

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #713 6bb46536d25f4939c10dcc06c2680cf95e3c4985（pr_merge.py）
