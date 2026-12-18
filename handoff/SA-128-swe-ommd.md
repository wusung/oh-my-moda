# SA-128-swe-ommd 交接單（試跑）

## 任務
SA-128 prompt hook `model` 欄位接受模型別名 — 實作 prompt 型 hook model 欄位別名解析

## REQ
docs/requirements/sa/REQ-119-prompt-hook-model-alias.md

## 驗收條件
- 研究 REQ-119-prompt-hook-model-alias.md，理解 prompt hook model 欄位別名解析範圍（FR-119-01～06、NFR-119-01～02、AC-119-01～05）
- 在 SA-128-swe-ommd worktree 內實作 prompt hook model 欄位別名解析相關模組
- 僅改本 worktree；cargo check 通過；commit 到自己的分支
- 不寫合併單、不改 backlog／changelog、不通知 platform

## 試跑規則
- 試跑：做到哪算哪；只改本 worktree
- 閒置 ≥10 分鐘將由監控 pane 記錄並派發下一個 Pending 任務
- 版本：deployed.json hash=c28b13524，ommd bin=c28b13524（oh-my-moda-cli 0.7.0-rc.1）
