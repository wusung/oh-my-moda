**Task ID:** SA-213
**來源：** 任務分支 `SA-213-swe-20261307` 的 PR #113 review agent FAIL（head dcd7011ae7116558749f212b15180d372f12b0d3），PR https://github.com/wusung/oh-my-moda/pull/113
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-213｜實作缺陷｜ExitWorktreeTool 移除 worktree 前未檢查未提交的變更，也未詢問使用者是否繼續，直接執行 `git worktree remove`（髒樹會失敗、無確認提示）；違反 FR-189-05 與 AC-189-05（應先提示「工作樹內有未提交變更，是否仍要移除？[y/N]」，使用者輸入 y 才移除，n 則保持不變）。
> SA-213｜實作缺陷｜`worktree.baseRef` 設定未讀取:`resolve_base_ref()` 永遠使用 `git branch --show-current`（失敗則退回 main），未從設定讀取 fresh/head；違反 FR-189-07 與 AC-189-06。
> SA-213｜實作缺陷｜`EnterWorktreeTool` 的 `path` 指向 `.claude/worktrees/` 外部時，未實作額外權限批准機制，僅驗證是否為有效 worktree；違反 FR-189-03 與 AC-189-04（外部有效 worktree 應被擋下，除非顯式允許）。
> SA-213｜實作缺陷｜TUI 呈現（● EnterWorktreeTool(<name|path>) / ● ExitWorktreeTool，⎿ 縮排結果＋… +N lines）未實作，diff 未觸及 TUI；違反 FR-189-11 與 AC-189-01／AC-189-02。
> SA-213｜實作缺陷｜worktree 內部存取隔離、`.worktreeinclude` 安全名單、`permissions.blockWritesOutsideWorkingDirectories`、風險 worktree 移除額外權限均未實作（僅將 enterworktree/exitreeworktree 加入 KNOWN_TOOLS）；違反 FR-189-04/06/08/09/10 與 AC-189-03/07/08。

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-213` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
