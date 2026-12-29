**Task ID:** D-313
**PR:** #955 https://github.com/wusung/oh-my-moda/pull/955
**分支：** D-313-swe-20262586
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-313-swe-20262586
**Head：** 5aae6f98740006bcf20a5e302e1a619f22f5942b
**標題：** D-313: 子代理使用主會話當下的權限模式
**開立：** task_pr.py 2026-12-29 10:00:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-313（High，安全）
**分支：** `D-313-swe-20262586`（merge base `bb047e0e0`，共 13 個 commit）
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-313-swe-20262586`
**交接單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-313-swe-20262586.md`

## 問題

會話中以 `/permission-mode` 或 `/plan` 切換權限模式後，子代理仍用啟動時的模式（寫檔不詢問）。

## 改動

- `tool/agent/parent_mode.rs`（新）：父會話每次 `run()` 前把自己的 `PlanModeState` 交給 `Agent` 工具；`AgentTool::new_subagent` 建立子代理時採用同一份狀態，並移除 `EnterPlanMode`、`ExitPlanMode`。
- `tool/agent.rs`：子代理建立改走 `new_subagent`（invoke 內一行）。
- `agent.rs`：`build_exec_agent` 直接用父 `plan_mode`、移除計畫模式工具；`build_exec_agent` 改為 `pub(crate)` 供測試。
- `agent/loop_setup.rs`：`new_loop` 前呼叫 `sync_parent_plan_mode()`。
- `agent/tests.rs`：`HOME_LOCK`、`isolated_home`、`set_home` 改為 `pub(crate)`，供單元測試共用。
- `tool/agent/parent_mode/tests.rs`（新）：(d) 執行中切換、(e) `build_exec_agent`，含對照組。
- `crates/oh-my-moda-cli/tests/it/d313_subagent_mode.rs`（新）：(a)(b)(c)(f)(g)(h)，`tests/it/main.rs` 登記一行。
- `docs/usage.md`：權限模式一句說明；`docs/notes/swe/D-313.md`：筆記與測試表。

## 驗收條件

- (a)、(c) 修正前失敗、修正後通過；(b) 前後都通過。（修正前的失敗：run 52421740125、52422101169）
- 兩條建立路徑、巢狀子代理都有測試。
- 子代理無法改變父會話的權限模式（無 EnterPlanMode／ExitPlanMode，含 `--tools` 明列）。

## 測試（GitHub，最終 head `5aae6f987`，產品碼同 `853ac1fd9`）

- `oh-my-moda-cli d313_`：7 passed（run 52429371925）
- `oh-my-moda-agent --lib plan_mode`：2 passed（run 52428970671）
- `oh-my-moda-agent --lib agent`：56 passed（run 52429154285）
- `oh-my-moda-cli sa348_`：53 passed（run 52427821359）
- `oh-my-moda-cli sa203_`：4 passed（run 52428074408）
- `module_lint.py`：OK 1209

## 已知限制

- 主會話 plan 模式核准後仍會寫入，是既有缺陷，另立單：`handoff/PLAN-mode-run-path-pm.md`，本 PR 不修。
- `tool/exit_plan_mode.rs:79` 讀啟動時的值，依 lead 裁決不改。

## git log --oneline main..HEAD

```
5aae6f987 D-313: 筆記更新（(d)(e) 單元測試與最終 run 編號）
853ac1fd9 D-313: 單元測試改用 agent/tests.rs 的共用 HOME_LOCK
7192dbec8 D-313: 單元測試 (d) 執行中切換、(e) build_exec_agent 沿用模式
1a86a9796 D-313: 文件與筆記
9b1a0afee … 810f53d66（測試與產品修正，見交接單）
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)
