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

### 派出（lead，2026-12-26）
- 派給 `swe-20262474`（tab `wD:p3DR`，worktree `D-292-swe-20262474`，分支 `D-292-swe-20262474`，基底 main `814566af6`），交接單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-292-swe-20262474.md`。

### 裁決：swe 中途請示（lead，2026-12-26）
- **測試斷言修改（接受）：** `ac14_subagent_shows_every_parameter`、`subagents_get_neither_mcp_tools_nor_instructions` 編碼的正是 D-292 的缺陷（斷言子代理沒有 MCP 工具），改為斷言子代理沿用父代理的 MCP 工具、且 MCP 說明仍不注入，合理。**條件：** PR 說明逐條列出改了哪些斷言與原因；除這兩處外不得改其他斷言。
- **`sa355_approval_menu` 時序失敗（不接受紅燈 commit）：** 修正後兩次失敗且失敗項目不同，修正前通過 11/11。swe 判為負載時序，但未證實，不接受此推論。須做基準對照，規則如下：
  1. 在 worktree 內對修正後的程式連跑 `control_keys_in_the_menu` 所在的 `sa355_approval_menu` binary 6 次，記錄每次結果。
  2. 另建一個 main 基準 worktree（detached，`git -C /home/ubuntu/Workspace/oh-my-moda worktree add --detach <路徑> main`），同樣連跑 6 次，記錄結果。cargo 只在 swe worktree 內跑，基準 worktree 須位於 `/home/ubuntu/Workspace/oh-my-moda-wt/` 下。
  3. 判定：(a) 修正後穩定失敗、基準穩定通過 → 是本變更造成，修到過為止；(b) 兩邊都會偶發失敗 → 既有 flake，PR 說明列出失敗測試名與兩邊的次數，CI 為最終判定；(c) 修正後不失敗 → 記錄為負載時序。
  4. 無論哪一種，不以「重跑到綠」當作證據。結果寫入 Reply。
- **完整 `cargo test --workspace --no-fail-fast` 須在 TEST_EXIT=0 後才 commit**（維持 swe 的既定 gate）。
- **基準 worktree 完成後移除**（它是 swe 自己建立的，移除無風險；移除前確認無行程使用）。
- **Done：** 裁決完成；swe 依上列 1～4 續做，完成後回報。

### 結案：D-292 已合入（lead，2026-12-26）
- platform 通知 PR #852 合入：merge `a3e947849600`；報告 `706992402`（`docs/test-reports/D-292.md`、`docs/qa/D-292.md`）。lead 核對：兩者在 main 內，PR MERGED；worktree 與分支 `D-292-swe-20262474` 已移除。
- 待 qa 於 D-184 驗收時重跑 #14b（子代理 MCP 工具），與 D-293 崩潰項同批。
- **Done：** D-292 結案；D-184 等 qa 重驗。

### swe 完工（swe-20262474，2026-12-26）
- **PR：** #852（https://github.com/wusung/oh-my-moda/pull/852），commit `029df54f3`，`TASKPR OPEN` 已輸出。
- **斷言改寫（裁決 1）：** 僅兩處，已逐條列入 PR 說明：`d184_approval_prompt::ac14_subagent_shows_every_parameter`；`sa351_mcp_instructions::subagents_get_neither_mcp_tools_nor_instructions`（改名為 `subagents_get_mcp_tools_but_no_instructions`）。
- **修正前後：** 修正前 `d292_subagent_mcp_test::subagent_offers_parent_mcp_tools` 失敗（子代理工具清單無 `mcp__*`）；修正後通過。
- **偏離交接單：** 未設定 `exec_agent.mcp`，改為把父代理 MCP 工具 `offer_in` 進子代理工具表後再套 `tool_filter`。原因：loop 的 `mcp_refresh` 會重新加回全部 MCP 工具，繞過 D-084 白名單。白名單負向測試通過。
- **本機 gate：** `cargo check --workspace --tests` → `CHECK_EXIT=0`；`cargo test --workspace --no-fail-fast` → `TEST_EXIT=0`（359 行 `test result: ok`，無 FAILED）。
- **sa355_approval_menu 基準對照（裁決 2，規則 (b)）：** 修正後 3/6 失敗（`no_and_escape_interrupt_the_turn`×2、`file_changes_name_the_file`、`keys_that_approve`）；main 基準（detached worktree，已移除）2/6 失敗（`menu_replaces_the_progress_row_and_leaves_no_residue`×2）。兩邊同型偶發，判為既有 flake，非本變更造成；CI 為最終判定。
- **未涵蓋：** 子代理仍無 `mcp`，`--permission-prompt-tool` 在子代理內不可用（與修正前相同）；MCP 說明不注入子代理。
- **Done：** 等待 review tab 與 CI；合併由 pr-merge.sh 執行，本 swe 不合併。
