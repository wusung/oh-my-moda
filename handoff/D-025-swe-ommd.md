# D-025-swe-ommd 試跑交接單

**Task ID:** D-025  
**Source:** backlog（oh-my-moda/oh-my-moda/docs/requirements/backlog.md，D-025，Pending，High，lead）  
**REQ:** 無（缺陷任務，見 backlog 第 309 行）  
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-025-swe-ommd/oh-my-moda  
**Branch:** D-025-swe-ommd (from main)  
**派工原因:** OMMD-WATCH 閒置處理（D-024 已完成，所有 worktree 乾淨，cargo check 通過，未發現謊報完成記錄；deployed.json hash＝session bin＝78bf1e5c，無新版本，派下一個試跑任務）  
**派工時間:** 2026-12-16 19:15  
**原任務:** D-024（ommd 謊報完成缺陷調查，已確認不存在謊報，cargo check 通過）

## 缺陷背景
D-025：ommd Edit 工具失誤：Missing or invalid 'new_string' argument，發生在 main.rs 編輯作業。來源：triage 判定為 ommd 缺陷，PM 裁決立案 defect、High（阻礙 ommd 執行編輯作業）。

## 試跑規則（成果不進系統）
- 做到哪算哪，只改本 worktree
- cargo check、commit 到自己的分支
- 不寫合併單、不改 backlog／changelog、不通知 platform
- 不跨 worktree 修改其他檔案

## 建議調查方向
1. 讀 /home/ubuntu/Workspace/oh-my-moda-wt/D-025-swe-ommd/oh-my-moda 的工作樹狀態（有 uncommitted changes：device_code_flow.rs，需決定是 commit 還是捨棄）
2. 檢查 ommd Edit 工具的 realisation，確認 new_string 參數傳遞邏輯是否正確
3. 若發現 Edit 工具缺陷，嘗試在本 worktree 內修正，cargo check 通過後 commit

## 注意
- 左 pane（wD:pDM）目前顯示 ommd 閒置於 `[SA-060-swe-ommd-verify-fail-swe-ommd] >` 提示，準備接收新任務 D-025。
- D-025 worktree 已有 uncommitted changes（device_code_flow.rs），在派發前請先決定處理方式（commit 或捨棄）。
- 若再次遇到 HTTP 402，請依 OMMD-WATCH-monitor.md 第 32 行回報 triage，不當作閒置處理。
