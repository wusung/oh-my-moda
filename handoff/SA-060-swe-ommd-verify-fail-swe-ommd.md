# SA-060-swe-ommd-verify-fail 試跑交接單

**Task ID:** SA-060-swe-ommd-verify-fail  
**Source:** backlog（oh-my-moda/oh-my-moda/docs/requirements/backlog.md，SA-060-swe-ommd-verify-fail，Pending，High，lead）  
**REQ:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-060-ultrareview.md  
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-verify-fail-swe-ommd/oh-my-moda  
**Branch:** SA-060-swe-ommd-verify-fail-swe-ommd (from main)  
**派工原因:** OMMD-WATCH 閒置處理（SA-079-swe-ommd 已完成 REQ-022-config --config 旗標實作，閒置於 `[SA-079-swe-ommd] >` 提示 ≥20 分鐘，deployed.json hash＝session bin＝78bf1e5c，無新版本，派下一個試跑任務）  
**派工時間:** 2026-12-16 18:31  
**原任務:** SA-079-swe-ommd（REQ-022-config `--config` 旗標實作，已完成）

## 試跑規則（成果不進系統）
- 做到哪算哪，只改本 worktree
- cargo check、commit 到自己的分支
- 不寫合併單、不改 backlog／changelog、不通知 platform
- 不跨 worktree 修改其他檔案

## 驗收條件
見 SA-060-swe-ommd-verify-fail 交接單（/home/ubuntu/Workspace/oh-my-moda/handoff/SA-060-swe-ommd-verify-fail.md）：
1. cargo check --workspace 通過
2. 已 commit 所有變更
3. 已寫 handoff/SA-060-swe-ommd-verify-fail-merge-platform.md
4. ommd 內部 grep 命令不再產生 regex parse error 處理 'Ultrareview {' 模式

## 注意
- 左 pane（wD:pDM）目前顯示 ommd 已啟動新任務 SA-060-swe-ommd-verify-fail，session 426f3354-ee4c-4fda-9df7-57f6463be3a7，--permission-prompts auto，狀態 working。
- 若再次遇到 HTTP 402，請依 OMMD-WATCH-monitor.md 第 32 行回報 triage，不當作閒置處理。
