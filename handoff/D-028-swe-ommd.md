# D-028-swe-ommd 試跑交接單

**Task ID:** D-028  
**Source:** backlog（oh-my-moda/oh-my-moda/docs/requirements/backlog.md，D-028，Pending，High，lead）  
**REQ:** 無（缺陷任務，見 backlog 第 312 行）  
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-028-swe-ommd/oh-my-moda  
**Branch:** D-028-swe-ommd (from main)  
**派工原因:** OMMD-WATCH 閒置處理（D-027 已完成，session/task 一致，cargo check 通過；deployed.json hash＝session bin＝78bf1e5c，無新版本，派下一個試跑任務）  
**派工時間:** 2026-12-16 19:03  
**原任務:** D-027（session/task 不匹配缺陷調查，已確認 session 與 worktree Task ID 一致，swe-ommd-start.sh 已修正根源）

## 缺陷背景
D-028：SA-078-swe-ommd 跨工作樹寫入：agent 在 SA-078-swe-ommd worktree 但寫入 SA-205-swe-ommd worktree 檔案（main.rs、device_code_flow.rs），違反 AGENTS.md Git Worktree §1。來源：triage 判定為 ommd 缺陷，PM 裁決立案 defect、High（違反工作樹隔離規則，可能導致數據損壞）；指派 swe-N 修復 worktree 隔離機制。

## 試跑規則（成果不進系統）
- 做到哪算哪，只改本 worktree
- cargo check、commit 到自己的分支
- 不寫合併單、不改 backlog／changelog、不通知 platform
- 不跨 worktree 修改其他檔案

## 建議調查方向
1. 讀 /home/ubuntu/Workspace/oh-my-moda-wt/SA-078-swe-ommd/oh-my-moda 與 SA-205-swe-ommd/oh-my-moda 的工作樹狀態
2. 讀 /home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-start.sh，檢查 ommd 啟動時 cwd 與 worktree 的對應邏輯
3. 檢查 ommd agent 寫入檔案時是否正確使用當前 worktree 路徑而非硬編碼或錯誤的 worktree 路徑
4. 若確認缺陷，嘗試在本 worktree 內修正相關邏輯，cargo check 通過後 commit

## 注意
- 左 pane（wD:pDM）目前顯示 ommd 閒置於 `[SA-060-swe-ommd-verify-fail-swe-ommd] >` 提示，準備接收新任務 D-028。
- 若再次遇到 HTTP 402，請依 OMMD-WATCH-monitor.md 第 32 行回報 triage，不當作閒置處理。
- 不得跨 worktree 修改 SA-078-swe-ommd 或 SA-205-swe-ommd 的檔案，只能在 D-028 worktree 內修改。
