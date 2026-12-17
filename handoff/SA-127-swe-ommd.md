# SA-127-swe-ommd 交接單（試跑）

## 任務
SA-127 managed settings hooks 載入失敗警告 — 實作 managed settings 中 hooks 無法載入時於對話中／非互動主機警告

## REQ
docs/requirements/sa/REQ-118-managed-hooks-load-failure-warning.md

## 驗收條件
- 研究 REQ-118-managed-hooks-load-failure-warning.md，理解 managed settings hooks 載入失敗警告範圍（FR-118-01～08、NFR-118-01～03、AC-118-01～06）
- 在 SA-127-swe-ommd worktree 內實作 managed settings hooks 載入失敗警告相關模組
- 僅改本 worktree；cargo check 通過；commit 到自己的分支
- 不寫合併單、不改 backlog／changelog、不通知 platform

## 試跑規則
- 試跑：做到哪算哪；只改本 worktree
- 閒置 ≥10 分鐘將由監控 pane 記錄並派發下一個 Pending 任務
- 版本：deployed.json hash=c28b13524，ommd bin=c28b13524（oh-my-moda-cli 0.7.0-rc.1）
