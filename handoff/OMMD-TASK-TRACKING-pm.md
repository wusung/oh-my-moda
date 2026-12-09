**Task ID:** OMMD-TASK-TRACKING
**From:** coordinator
**To:** pm (wD:pW)
**Background:** 監控發現 ommd 未執行分配任務：agent.get cwd 顯示 SA-060，session 顯示 task=SA-060-swe-ommd，但 deployed.json 不包含 SA-060，SA-060 worktree 有未提交變更但未被處理。ommd pane (wD:pDM) 顯示 idle 狀態，於 REPL 提示符 `[SA-060-swe-ommd] >` 等待使用者輸入，未自動處理分配的任務。
**Scope:** 請 PM 在 backlog 中登錄此缺陷，以便後續派工修正。
**Acceptance Criteria:** backlog (oh-my-moda/oh-my-moda/docs/requirements/backlog.md) 新增一條記錄，Source=defect，Task ID=OMMD-TASK-TRACKING，描述包含上述監控發現的關鍵點，並由 PM 排序。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md 確認無重複條目。
2. 在適當位置（依優勢排序）新增一行：
   | OMMD-TASK-TRACKING | defect | ommd 未執行分配任務（SA-060），idle 於 REPL，需介入以開始工作 | PM | 2026-12-07 |
3. 使用 Write tool 寫回該檔案。
4. 使用 Git 提交（僅提交該檔案）並附上 commit 訊息含 Task ID。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md
**Notes:** 無需載入任何 skill；僅需執行 Read、Write、Git 操作。

## Reply

**Done：** 已在 backlog 中登錄 OMMD-TASK-TRACKING 缺陷（第 329 行），描述正確，排序為 Pending High PM。