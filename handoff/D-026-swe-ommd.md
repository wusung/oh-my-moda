# D-026-swe-ommd 試跑交接單

**Task ID:** D-026  
**Source:** backlog（oh-my-moda/oh-my-moda/docs/requirements/backlog.md，D-026，Pending，High，lead）  
**REQ:** 無（缺陷任務，見 backlog 第 310 行）  
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-026-swe-ommd/oh-my-moda  
**Branch:** D-026-swe-ommd (from main)  
**派工原因:** OMMD-WATCH 閒置處理（SA-060-swe-ommd-verify-fail 已完成，閒置於 `[SA-060-swe-ommd-verify-fail-swe-ommd] >` 提示，deployed.json hash＝session bin＝78bf1e5c，無新版本，派下一個試跑任務）  
**派工時間:** 2026-12-16 18:42  
**原任務:** SA-060-swe-ommd-verify-fail（ommd 內部 grep 正則表達式錯誤修正，已完成）

## 缺陷背景
D-026：SA-204-swe-ommd session/task 不匹配：session 檔案顯示 task=SA-001-swe-ommd 但實際工作目錄為 SA-204-swe-ommd。來源：triage 判定為 ommd 缺陷，PM 裁決立案 defect、High（可能導致 ommd 行為異常，需要修復 session 管理邏輯）。

## 試跑規則（成果不進系統）
- 做到哪算哪，只改本 worktree
- cargo check、commit 到自己的分支
- 不寫合併單、不改 backlog／changelog、不通知 platform
- 不跨 worktree 修改其他檔案

## 建議調查方向
1. 讀 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session 確認 session task 與 cwd 是否一致
2. 讀 /home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-start.sh 與 swe-ommd-reload.sh，檢查 ommd 啟動是否傳遞 --name 參數（見 OMMD-TASK-TRACKING.md 根因分析）
3. 若確認缺陷，嘗試在本 worktree 內修正相關邏輯，cargo check 通過後 commit

## 注意
- 左 pane（wD:pDM）目前顯示 ommd 閒置於 `[SA-060-swe-ommd-verify-fail-swe-ommd] >` 提示，準備接收新任務 D-026。
- 若再次遇到 HTTP 402，請依 OMMD-WATCH-monitor.md 第 32 行回報 triage，不當作閒置處理。
