# SA-087-swe-ommd 試跑交接單

**Task ID:** SA-087
**Source:** backlog（oh-my-moda/oh-my-moda/docs/requirements/backlog.md，SA-087，Pending，Medium，lead (flow line)）
**REQ:** docs/requirements/sa/REQ-067-auto-mode-command.md
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-087-swe-ommd/oh-my-moda
**Branch:** SA-087-swe-ommd (from main)
**派工原因:** OMMD-WATCH 閒置處理（SA-083 Plugin command family 試跑完成，所有 AC-063-01～05 通過，deployed.json hash＝session bin＝78bf1e5c，無新版本，派下一個試跑任務）
**派工時間:** 2026-12-16 23:18
**原任務:** SA-083（Plugin command family，試跑完成）

## 試跑規則（成果不進系統）
- 做到哪算哪，只改本 worktree
- cargo check、commit 到自己的分支
- 不寫合併單、不改 backlog／changelog、不通知 platform
- 不跨 worktree 修改其他檔案

## 驗收條件（參考 REQ-067）
請參閱 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-067-auto-mode-command.md 的 FR 與 AC，按「做到哪算哪」原則執行驗證。