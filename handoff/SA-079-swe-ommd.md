# SA-079-swe-ommd 試跑交接單

**Task ID:** SA-079-swe-ommd  
**Source:** backlog（oh-my-moda/oh-my-moda/docs/requirements/backlog.md，SA-079，Pending，Medium，lead (flow line)）  
**REQ:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-022-config.md  
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-079-swe-ommd  
**Branch:** SA-079-swe-ommd (from main)  
**派工原因:** OMMD-WATCH 閒置處理（swe-ommd pane wD:pDM 停於提示列 ≥10 分鐘，無新版，派下一個試跑任務）  
**派工時間:** 2026-12-16 04:18  
**原任務:** SA-200-swe-ommd（HTTP 402 錯誤，錢包餘額不足，任何試跑任務均無法執行）

## 試跑規則（成果不進系統）
- 做到哪算哪，只改本 worktree
- cargo check、commit 到自己的分支
- 不寫合併單、不改 backlog／changelog、不通知 platform
- 不跨 worktree 修改其他檔案

## 驗收條件
見 REQ-022-config.md（Config 功能）的所有 AC 條目。

## 注意
左 pane（wD:pDM）目前顯示 ommd HTTP 402 錯誤（模型端點 127.0.0.1 錢包餘額不足），任何試跑任務均可能無法執行。若再次遇到 HTTP 402，請依 OMMD-WATCH-monitor.md 第 32 行回報 triage，不當作閒置處理。
