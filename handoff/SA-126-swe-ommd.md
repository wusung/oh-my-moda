# SA-126-swe-ommd 交接單（試跑）

## 任務
SA-126 Folder trust 提示列出將載入的設定檔＋hooks 宣告位置 — 實作 folder trust 語義修正

## REQ
docs/requirements/sa/REQ-117-trust-prompt-settings-provenance.md

## 驗收條件
- 研究 REQ-117-trust-prompt-settings-provenance.md，理解 Folder trust 語義修正範圍（FR-117-01～08、NFR-117-01～04、AC-117-01～06）
- 在 SA-126-swe-ommd worktree 內實作 Folder trust 語義修正相關模組
- 僅改本 worktree；cargo check 通過；commit 到自己的分支
- 不寫合併單、不改 backlog／changelog、不通知 platform

## 試跑規則
- 試跑：做到哪算哪；只改本 worktree
- 閒置 ≥10 分鐘將由監控 pane 記錄並派發下一個 Pending 任務
- 版本：deployed.json hash=78bf1e5c，ommd bin=78bf1e5c（oh-my-moda-cli 0.6.0）
