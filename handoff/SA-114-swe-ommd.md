# SA-114-swe-ommd 交接單（試跑）

## 任務
SA-114 Copy command (/copy) — 實作 /copy 指令功能

## REQ
docs/requirements/sa/REQ-095-copy-command.md

## 驗收條件
- 研究 REQ-095-copy-command.md，理解 /copy 功能範圍
- 在 SA-114-swe-ommd worktree 內實作 /copy 子命令（或相關模組）
- 僅改本 worktree；cargo check 通過；commit 到自己的分支
- 不寫合併單、不改 backlog／changelog、不通知 platform

## 試跑規則
- 試跑：做到哪算哪；只改本 worktree
- 閒置 ≥10 分鐘將由監控 pane 記錄並派發下一個 Pending 任務
- 版本：deployed.json hash=78bf1e5c，ommd bin=78bf1e5c（oh-my-moda-cli 0.6.0）
