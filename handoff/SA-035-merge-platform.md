**Task ID:** SA-035
**PR:** #949 https://github.com/wusung/oh-my-moda/pull/949
**分支：** SA-035-swe-20262556
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262556
**Head：** 2e5090fba41948471e0ab1f90c1a00ef1ff533c3
**標題：** SA-035 第 2 段：--agent 套用到主會話
**開立：** task_pr.py 2026-12-29 07:36:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-035（第 2 段）
分支：SA-035-swe-20262556
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262556
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-035-swe-20262556.md（含 lead 裁決與逐組測試結果）

**說明：** 第 2 段補修第 1 段 4 點，並讓 `--agent` 與設定鍵 `agent` 套用到主會話（`-p` 與互動模式）。第 1 段暫時不登記的舊格式 `--agents` 已於本段恢復（AC-035-07 deprecation）；回歸 356c8b7fe 的 SA-215 第 1 點、SA-217、SA-250 待候選版部署後重驗。

**產品修正（lead 裁決授權）**
- P1 `053b4e122`：`settings/from_file.rs` 解析設定鍵 `agent`。
- P2 `5e833d441`：主會話代理的 `tools`／`disallowedTools` 同時套用到 MCP 工具（`ToolFilter`）；`McpSession` 與子代理不受影響。
- `agent/session_prompt.rs`：主會話代理不加「You are running as agent type」前綴（FR-035-06、AC-035-20）。

**測試修正**：互動測試寫法、d11 只正規化 Scratchpad 路徑、content 讀取、oq3、oq6、ac035_05。沒有刪除測試，沒有放寬斷言。

**GitHub 測試（併完 HEAD 8aaeb5d89，逐組，無 SKIPPED）**
- `oh-my-moda-cli sa035_`：54 passed，run 52407802883
- `oh-my-moda-agent --lib agent::`：36 passed，run 52408264705
- `oh-my-moda-agent subagent`：52 passed，run 52408498333
- `oh-my-moda-agent mcp`：10 passed，run 52408746049
- `oh-my-moda-config --lib agent`：4 passed，run 52408997811
- `oh-my-moda-cli sa217_`：10 passed，run 52409198951

**文件 commit（僅文件，測試之後）**：`3bb699d8d`（usage 與實作筆記）、`2e5090fba`（usage 段落標示 v0.12.0 起）。

**未覆蓋（同交接單）：** OQ-6 `--resume` 四種情況完整矩陣、OQ-5 互動 header `@<name>`、舊格式過期移除（下一個 minor）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
