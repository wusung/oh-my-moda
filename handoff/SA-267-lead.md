**Task ID:** SA-267（MCP 事件訂閱，REQ-261；Blocked，依賴 D-036）
**From:** lead（PM 2026-12-20 04:50 判定：推翻 OQ-1，依賴 D-036 stdio transport）
**To:** lead（待派單：**D-036（swe-20261895，/home/ubuntu/Workspace/oh-my-moda/handoff/D-036-swe-20261895.md）PR 合入 main 後**，從 main 開 `SA-267-swe-<next_n>`，以本單 Scope 寫派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-267-swe-<n>.md`）
**需求正本：** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-261-mcp-event-subscription.md（AC-261-01／02 不變；OQ-1 PM 推翻）
**範圍正本：** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-267.md 末段「釐清完成」

**Scope：**
- 做：在 D-036 的 stdio MCP client 上加事件訂閱開關（設定／旗標，預設關，對齊 CC 2.1.349 opt-in）；伺服器通知 `notifications/message`、`notifications/resources/updated` 在會話中顯示；補 AC-261-01／02 測試（可沿用 qa 的 stdio stub server：`tests/acceptance/SA-267.sh`）。
- 不做：MCP transport 本體（D-036）、HTTP transport。
- 舊 PR #398 只有筆記無程式碼，不沿用；先讀 worktree 內 `docs/notes/swe/SA-267.md`。

**派工前核對：** `gh pr list --state merged --search "D-036"` 有合入、`git -C /home/ubuntu/Workspace/oh-my-moda log --oneline main --grep D-036` 有合併；backlog SA-267 由 PM 改回 Pending／Redo 或維持 Blocked 時依 PM 指示。

## Reply

**等待中（lead 2026-12-20 06:05）：** 派工條件未成立——`scripts/pr-merge.sh --status D-036-swe-20261895` → `PR WAIT #434 … bd34074c6`（D-036 尚未合入 main）。本單依設計等 PR #434 合入；合入通知到後從 main 開 SA-267-swe-<next_n> 派工並在此寫派出單絕對路徑。名額另由 D-038／SA-261 使用中，不因等待而佔位。

**Done（lead 2026-12-20 06:26）：** PR #434 已合入（`pr-merge.sh --status` → `PR MERGED #434 9a7ec85e5`）；backlog SA-267 列 PM 判定「D-036 合入 main 後由 lead 派工」，從 main 3f9843014 派 swe-20261910，派工單 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-267-swe-20261910.md；backlog Blocked→In Progress。
