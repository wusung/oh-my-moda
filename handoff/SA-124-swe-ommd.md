# SA-124-swe-ommd 交接單（試跑）

## 任務
SA-124 deniedMcpServers 語義修正（名稱型 vs URL 型）— 實作 deniedMcpServers 語義變更

## REQ
docs/requirements/sa/REQ-115-denied-mcp-servers.md

## 驗收條件
- 研究 REQ-115-denied-mcp-servers.md，理解 deniedMcpServers 語義修正範圍（FR-115-01～07、NFR-115-01～03、AC-115-01～05）
- 在 SA-124-swe-ommd worktree 內實作 deniedMcpServers 語義修正相關模組
- 僅改本 worktree；cargo check 通過；commit 到自己的分支
- 不寫合併單、不改 backlog／changelog、不通知 platform

## 試跑規則
- 試跑：做到哪算哪；只改本 worktree
- 閒置 ≥10 分鐘將由監控 pane 記錄並派發下一個 Pending 任務
- 版本：deployed.json hash=78bf1e5c，ommd bin=78bf1e5c（oh-my-moda-cli 0.6.0）
