**Task ID:** T-015b-swe-9-recover
**From:** lead-2 (wD:p13)
**To:** lead-2 (wD:p13)
**Assignee:** lead-2
**Background:** swe-9 (pane wD:p1P) 已連續 working 4h13m，畫面停留在主 working tree 的 `oh-my-odda-agent/src/slash_commands.rs`，未搬至其專屬 worktree，屬於無進度與未搬 worktree 卡關信號 (AGENTS.md §7.1)。
**Scope:**
1. 中斷當前執行 (已完成)。
2. 若有未備份的修改，手動備份至 `handoff/backup/T-015b-swe-9/`。
3. 在 `/home/ubuntu/Workspace/oh-my-moda` 建立 git worktree：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b T-015b-swe-9 /home/ubuntu/Workspace/oh-my-moda-wt/T-015b-swe-9 main`。
4. 重新指派新 swe 實例（如 swe-24）在該 worktree 繼續工作，並在交接單中說明所需檔案與當前狀態。
**Acceptance Criteria:**
- 已在 worktree 中建立分支並切換。
- 已關閉或重新指派原 swe-9 窗格。
- lead-2 回覆 "Received" 並在新 swe 實例上開始工作。
**Notes:** 不得在主 working tree 直接編輯程式碼；所有變更必須透過 worktree 完成。