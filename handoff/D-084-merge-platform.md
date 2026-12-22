**Task ID:** D-084
**PR:** #630 https://github.com/wusung/oh-my-moda/pull/630
**分支：** D-084-swe-20262237
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-084-swe-20262237
**Head：** db6f4c2047594335489cce4207c78d8858a9ccd9
**標題：** 子代理套用類型的 tools 限制
**開立：** task_pr.py 2026-12-23 00:59:46（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-084（Redo）
**分支：** D-084-swe-20262237
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-084-swe-20262237
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-084-swe-20262248.md（前一輪：D-084-swe-20262237.md）

子代理類型的 `tools` 沒有任何地方讀取，自訂類型與內建的 `explorer`、`code-review` 都拿到全部工具。本 PR 讓子代理只拿到清單內的工具（REQ-035 FR-035-04、AC-035-17 的 tools 部分）。

## 本次更新（解衝突）
- 原因：PR 等候 review 期間，main 的 891ae9708 改了 `docs/usage.md` 的同一行。
- 已用 `git merge main` 合併（9243499ba）。衝突只有這一處，程式碼自動合併，功能沒有改動。
- 解法：採用「`tools` 已生效」的說明；main 新增的「還要 deny `fs` 與 `Bash`（D-148）」保留給 v0.10.0 與更早的版本，並在 `tools` 說明補上 `fs`、`Bash` 也能寫檔。
- 新增本輪筆記 `docs/notes/swe/D-084.md`。

```
db6f4c204 D-084: 合併 main，解 docs/usage.md 衝突
6a504623a D-084: 子代理套用類型的 tools 限制
```

## 修正內容
- 新增 `subagent/tool_filter.rs`：從已登記的工具移除清單外的項目，結果是「父層設定允許的工具」與「類型清單」的交集。空清單＝全部。
- 名稱不分大小寫，接受 ommd 與 Claude Code 名稱。不認得的名稱略過並在 stderr 警告一次；沒有任何名稱符合時子代理沒有工具。
- 裸名 deny（`--disallowed-tools Bash`）的工具，即使類型清單列了也不提供。
- 清單外的呼叫走 `loop_.rs` 既有的未知工具分支，回 `is_error: true`；沒有改 `loop_.rs`。

## 各執行路徑
| 路徑 | 結論 |
|---|---|
| `tool/agent.rs` `invoke`（Agent 工具） | 已套用 |
| `agent.rs` `build_exec_agent`（`forward-subagent`、`agent-prompt`） | 已套用；同時改為沿用父層 `subagent_manager`，否則自訂類型會退回 `default` |
| `agent.rs`、`slash_commands.rs` 的 `temp_agent` | 只處理斜線指令，不執行 agent loop，不需套用 |
| `/code-review` 背景審查 | 直接呼叫 `model.generate(…, None)`，不帶工具，不需套用 |
| `create_subagent`、`/forward-subagent` | 只登記或排入訊息，不送模型請求，不需套用 |

## 驗收條件與測試
範圍 1～4（只帶清單內工具、清單外呼叫不執行且回 `is_error: true`、兩種名稱不分大小寫、主會話不受影響）都有測試：`tests/d084_subagent_tools.rs` 9 項（功能修正前 8 項失敗）與 `subagent/tool_filter/tests.rs` 5 項。

合併 main 後在本機重跑：
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：2179 passed、0 failed、2 ignored。
- `module_lint.py`：`MODULE-LINT OK 558`。

## 不在本 PR
- 類型的 `model`、`disallowedTools`、CC record 格式（SA-035）；未知工具的訊息文字（D-065）。
- `-p --tools read,agent` 的主會話仍有全部工具，子代理因此也不受 `--tools` 限制：lead 裁決屬 SA-017。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
