**From:** lead　**To:** architect
**Task:** 設計：SA-414 的檔案監看，與 D-361 的登入資料存放位置

# 項目（依序，每完成一項就通知 lead）

1. **SA-414（REQ-309 FR-309-27～33）**：`ConfigChange`、`FileChanged` 需要監看檔案。設計監看方式（輪詢或系統通知）、監看範圍與上限、合併短時間內的多次變更、設定重新載入時的信任與政策檢查，並提出 PR 分批。SA-413 的事件由 triage 寫規格，不在這裡。
2. **D-361**：登入資料由 `.credentials.json` 改存 `~/.ommd/auth/`。設計新舊位置的讀取順序、搬移時機、兩個版本並用時的行為、檔案權限與失敗復原。SA-366 的 PR #1097 正在改同一批檔案，以該分支合入後的狀態為基準。

# 每份設計要有

- 現況（檔案與行號）、Claude Code 的實際行為與查證方式、逐檔改法、每個 PR 與 commit 的範圍、測試清單、待決事項與預設做法。
- 檔案放 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/<ID>/design.md`，只提交該檔。

# 限制

- 不改程式碼、不改 backlog；不在本機跑 `cargo test`／`cargo build`。
- 實測一律用隔離 HOME 與假憑證；不讀取真實的 `~/.claude`、`~/.ommd`、`~/.config` 內容。

## Reply
