**Task ID:** D-084
**PR:** #630 https://github.com/wusung/oh-my-moda/pull/630
**分支：** D-084-swe-20262237
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-084-swe-20262237
**Head：** a2a979c0a7c17f2dc123d10f66367004abd913f6
**標題：** 子代理套用類型的 tools 限制
**開立：** task_pr.py 2026-12-23 08:13:13（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-084（Redo）
**分支：** D-084-swe-20262237
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-084-swe-20262237
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-084-swe-20262285.md（前兩輪：D-084-swe-20262248.md、D-084-swe-20262237.md）

子代理類型的 `tools` 沒有任何地方讀取，自訂類型與內建的 `explorer`、`code-review` 都拿到全部工具。本 PR 讓子代理只拿到清單內的工具（REQ-035 FR-035-04、AC-035-17 的 tools 部分）。

## 本次更新（解衝突）
- 原因：PR 等候 review 期間，D-103（PR #612）在兩條子代理建立路徑的同一位置加了 `inherit_skills`。
- 解法：`agent.rs` 的 `build_exec_agent` 與 `tool/agent.rs` 的 `invoke` 都保留兩行，先 `inherit_skills`，最後才 `tool_filter::apply`，篩選以最終的工具表為準。
- 配合 main 的工具變動（SA-305 移除通用 `mcp`、D-103 新增 `Skill`）：`tool_filter.rs` 的已知工具清單加入 `Skill` 與兩個 MCP resource 工具；測試期望值同步更新，並補一項列出 `skill` 的檢查。
- 之後又併入第一批合入後的 main（含 D-065、D-103 第 2 張），沒有衝突。
- 新增本輪筆記 `docs/notes/swe/D-084.md`。

```
a2a979c0a Merge branch 'main' into D-084-swe-20262237
5137d2b8a D-084: 合併 main，解子代理建立路徑衝突並同步內建工具清單
db6f4c204 D-084: 合併 main，解 docs/usage.md 衝突
6a504623a D-084: 子代理套用類型的 tools 限制
```

## 修正內容
- 新增 `subagent/tool_filter.rs`：從已登記的工具移除清單外的項目，結果是「父層設定允許的工具」與「類型清單」的交集。空清單＝全部。
- 名稱不分大小寫，接受 ommd 與 Claude Code 名稱。不認得的名稱略過並在 stderr 警告一次；沒有任何名稱符合時子代理沒有工具。
- 裸名 deny（`--disallowed-tools Bash`）的工具，即使類型清單列了也不提供。
- 清單外的呼叫走 `loop_.rs` 既有的未知工具分支（訊息由 D-065 決定），回 `is_error: true`；沒有改 `loop_.rs`。

## 各執行路徑
| 路徑 | 結論 |
|---|---|
| `tool/agent.rs` `invoke`（Agent 工具） | 已套用 |
| `agent.rs` `build_exec_agent`（`forward-subagent`、`agent-prompt`） | 已套用；同時改為沿用父層 `subagent_manager`，否則自訂類型會退回 `default` |
| `agent.rs`、`slash_commands.rs` 的 `temp_agent` | 只處理斜線指令，不執行 agent loop，不需套用 |
| `/code-review` 背景審查 | 直接呼叫 `model.generate(…, None)`，不帶工具，不需套用 |
| `create_subagent`、`/forward-subagent` | 只登記或排入訊息，不送模型請求，不需套用 |

## 驗收條件與測試
範圍 1～4（只帶清單內工具、清單外呼叫不執行且回 `is_error: true`、兩種名稱不分大小寫、主會話不受影響）都有測試：`tests/d084_subagent_tools.rs` 9 項與 `subagent/tool_filter/tests.rs` 5 項，全部通過。

在 `a2a979c0a` 本機重跑：
- `cargo check --workspace --tests`：通過。
- 全 workspace 測試（分成 `--workspace --exclude oh-my-moda-cli` 與 `-p oh-my-moda-cli` 同時跑，都加 `--no-fail-fast`）：2585 passed、**5 failed**、4 ignored。
- 5 項失敗全在 `d052_mcp_session_load`。lead 確認是 main 的既有問題（#631 改訊息後測試沒跟上），由 `MAIN-CI-fail-9ea27610b461` 另開 PR 修正，本分支不改。在它合入前，本 PR 的 CI 可能出現同樣 5 項失敗。
- 併入第一批之前的 `5137d2b8a`：2479 passed、0 failed、4 ignored。
- `module_lint.py`：`MODULE-LINT OK 646`。

## 不在本 PR
- 類型的 `model`、`disallowedTools`、CC record 格式（SA-035）。
- `--tools` 對子代理的限制：lead 裁決屬 SA-017。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #630 84a29b0a1a059a94b487fa4789f529e8724d7be5（pr_merge.py）
