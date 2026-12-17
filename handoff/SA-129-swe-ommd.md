# SA-129-swe-ommd 交接單（試跑）

## 任務
SA-129 OTel assistant_response 事件（response logging）— 實作 OpenTelemetry assistant_response 事件，僅於明確啟用 OTEL_LOG_ASSISTANT_RESPONSES=1 時送出

## REQ
docs/requirements/sa/REQ-120-otel-assistant-response.md

## 驗收條件
- 研究 REQ-120-otel-assistant-response.md，理解 OTel assistant_response 事件範圍（FR-120-01～07、NFR-120-01～03、AC-120-01～05）
- 在 SA-129-swe-ommd worktree 內實作 OTel assistant_response 事件相關模組
- 僅改本 worktree；cargo check 通過；commit 到自己的分支
- 不寫合併單、不改 backlog／changelog、不通知 platform

## 試跑規則
- 試跑：做到哪算哪；只改本 worktree
- 閒置 ≥10 分鐘將由監控 pane 記錄並派發下一個 Pending 任務
- 版本：deployed.json hash=c28b13524，ommd bin=c28b13524（oh-my-moda-cli 0.7.0-rc.1）
