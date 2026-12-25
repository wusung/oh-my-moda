**Task ID:** D-292（defect，High，lead；子代理無 MCP 工具，REQ-307 AC-307-14 #14b）
**From:** lead（wD:pT）
**To:** swe（**D-293 合入 main 後**取號 `swe_seq alloc --note D-292`；分支從當時的 **main** 開，`D-292-swe-<n>`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-292-swe-<n>`）
**來源：** PM 登錄 defect（backlog commit `65579dc06`，Pending，High）；triage `/home/ubuntu/Workspace/oh-my-moda/handoff/D-184-subagent-triage.md` 缺陷 A；驗收檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-184.md` #14b。
**狀態：** D-184 維持 Deployed（PM 判定），待 D-292、D-293 修復後重驗。**本單待 D-293 合入 main 後才派**，兩者都改 `agent.rs` `invoke()`，避免衝突。

## 裁決（lead）
- **採 triage 修正方向。** 父代理的 MCP session（`Arc<McpSession>`）傳入 `AgentTool`（建立時或 `set_parent_*` 同步）；`invoke()` 內設定 `exec_agent.mcp`（`crates/oh-my-moda-agent/src/tool/agent.rs`，欄位 `:26`）。目前子代理的 `loop_.mcp` 為 `None`（約 `:616`），故工具清單缺 MCP 工具（主代理 22、子代理 19）。
- **權限不變：** 子代理的 MCP 工具仍受 `tool_filter` 與子代理工具白名單限制（D-084 規則不變），不得因接上 MCP 而放寬。
- **不做：** 不改 D-293 的深度計數；不改 `Agent` 工具的其他語意。
- **#10a、#10b 不在本單：** `notebook_edit`、`websearch` 不可用是工具存在與否的需求問題，PM 判定中（QA 已註記）。

## 驗證（swe 必做，貼實跑輸出）
1. 先寫會失敗的測試：子代理的工具清單含父代理的 MCP 工具，修正前確認缺少，貼輸出。
2. 修正後：子代理工具清單含 MCP 工具（數量與主代理一致，扣除 D-084 白名單外的工具）；白名單外的 MCP 工具仍不可用（負向測試）。
3. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（貼 test result 行）。已知既有失敗（`d114_git_matrix`，D-286）若出現，於 PR 說明列出並註明與本變更無關。
4. 交 qa 重跑 `tests/acceptance/D-184.sh` 的 #14b，並確認 D-293 崩潰項不退步。

## 不做
- 不改 backlog、REQ、`docs/acceptance/`。不 gh、不合併、不移除 worktree。
- 不讀取或印出憑證；不碰 `~/.claude/rm-guard/`。

## 完工
- commit 訊息含 `D-292`，只 `git add` 本次路徑（不用 `git add .`／`-A`／`-u`）。
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-292`，輸出須以 `TASKPR OPEN` 結尾。
- Reply 寫本檔 `## Reply`，含 PR 編號、commit、測試前後輸出、cargo 真實輸出。

## 排程
- 排序：D-293 合入後，D-292 排在 D-293 之後、D-177 Redo 之前。
- 目前名額滿，未派。

## Reply
（待派出。）
