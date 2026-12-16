# D-029-swe-ommd 試跑交接單

**Task ID:** D-029  
**Source:** backlog（oh-my-moda/oh-my-moda/docs/requirements/backlog.md，D-029，Pending，High，lead）  
**REQ:** 無（缺陷任務，見 backlog 第 314 行）  
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-029-swe-ommd/oh-my-moda  
**Branch:** D-029-swe-ommd (from main)  
**派工原因:** OMMD-WATCH 閒置處理（D-026 已回到提示列，worktree 無實質變更，確認 session/task 不匹配缺陷；deployed.json hash＝session bin＝78bf1e5c，無新版本，派下一個試跑任務）  
**派工時間:** 2026-12-16 18:48  
**原任務:** D-026（session/task 不匹配缺陷調查，已確認缺陷存在，worktree 無變更）

## 缺陷背景
D-029：SA-205-swe-ommd worktree has uncommitted changes after merge: main.rs modified, device_code_flow.rs added。來源：triage 判定為 ommd 缺陷，PM 裁決立案 defect、High（工作樹衛生問題，可能導致混淆和跨工作樹問題）；指派 swe-N 清理工作樹（提交或捨棄變更）並確保工作樹乾淨。

## 試跑規則（成果不進系統）
- 做到哪算哪，只改本 worktree
- cargo check、commit 到自己的分支
- 不寫合併單、不改 backlog／changelog、不通知 platform
- 不跨 worktree 修改其他檔案

## 建議調查方向
1. 讀 /home/ubuntu/Workspace/oh-my-moda-wt/D-029-swe-ommd/oh-my-moda 的工作樹狀態（git status --short）
2. 檢查 uncommitted changes 的內容（main.rs modified, device_code_flow.rs added）
3. 決定是 commit 還是捨棄這些變更，確保工作樹乾淨
4. cargo check --workspace 通過後 commit

## 注意
- 左 pane（wD:pDM）目前顯示 ommd 閒置於 `[SA-060-swe-ommd-verify-fail-swe-ommd] >` 提示，準備接收新任務 D-029。
- 若再次遇到 HTTP 402，請依 OMMD-WATCH-monitor.md 第 32 行回報 triage，不當作閒置處理。
