**Task ID:** D-284
**PR:** #813 https://github.com/wusung/oh-my-moda/pull/813
**分支：** D-284-swe-20262418
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-284-swe-20262418
**Head：** 243916fe94e8469be8ac870c16c7fd3e13ff18e0
**標題：** D-284／D-285: 子代理的 worktree 進入不改主 session 目錄，結果冒泡到主 TUI
**開立：** task_pr.py 2026-12-25 05:47:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 內容
- D-284：工作目錄依執行單元保存（`exec_cwd`）。子代理的 `EnterWorktree`／`ExitWorktree` 只改寫自己的單元目錄與 worktree 狀態；`set_current_dir` 移除。Bash、檔案判定、hook、block gate、bwrap `--chdir`、標頭顯示、狀態列改讀呼叫者單元目錄。主 session 的寫入範圍判定（FR-189-10）以主 session 狀態為準。
- D-285：互動模式下，子代理的工具呼叫與結果沿用既有列印路徑顯示於主 TUI（`set_render_tool_events`）；子代理不畫動畫列（`suppress_spinner`），列印前清掉主 session 的 Agent 動畫列。stream-json／--print 不變。

## 驗收
- SA-213 重跑（PTY 與 stub）：#1t、#2、#2t、#3、#4、#5、#6、#8、#9、#10、#11、#11t、#12 PASS。#7a／#7b 仍 FAIL（`.worktreeinclude` 複製功能屬 SA-189，未在本 PR）。
- `-p` 探針：子代理進入 worktree 後，主 session `pwd` 仍為專案目錄。
- 新增測試：`exec_cwd` 單元隔離（2 項）、子代理進入後主 session 相對路徑與狀態不變（`worktree_access::tests`）。
- `cargo test --workspace --no-fail-fast`：4561 passed，0 failed。`module_lint` OK。

## Changelog 建議
- 修正：子代理內的 EnterWorktree 不再改變主 session 的工作目錄與寫入範圍。
- 修正：互動模式下子代理的 EnterWorktree 結果顯示於主 TUI。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
