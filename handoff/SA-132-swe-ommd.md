# SA-132-swe-ommd 交接單（試跑）

## 任務
SA-132：/status Marketplace auto-update 列（REQ-123）

## REQ 路徑
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-123-marketplace-auto-update-status.md

## 驗收條件
- AC-123-01：以測試 managed settings 宣告一個停用自動更新的 marketplace，/status 顯示該 marketplace 名稱與原因字串
- AC-123-02：managed settings 未宣告任何停用自動更新的 marketplace 時，/status 不顯示該列（或顯示明確「無」）
- AC-123-03：重載 managed settings（啟用一個原本停用的 marketplace 自動更新）後，/status 立即不再列出該 marketplace
- AC-123-04：列出的原因文字來自 managed settings 宣告（或其推導），內容與宣告一致

## 依賴
REQ-097-status-command（Status 分頁列位框架）、REQ-063-plugin-command（marketplace 識別與管理）、managed settings 機制（既有組織政策載入路徑）

## 規則（試跑：做到哪算哪）
- 只改本 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/SA-132-swe-ommd/oh-my-moda）
- cargo check 通過
- commit 到自己的分支（SA-132-swe-ommd）
- 不寫合併單、不改 backlog／changelog、不通知 platform
- 與 Claude Code 行為不一致時以 Claude Code 為目標（產品原則）
