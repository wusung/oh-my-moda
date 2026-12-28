**Task ID:** D-107（判定）
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Background:** PR #907 已於 2026-12-27 23:53 合入 main（`a73fbd9ac`），只改測試，不改產品程式。沒有使用者看得到的行為，不需要 qa 實測。

## 證據（lead 2026-12-28 核對）
- `sa012_json_error_unreachable_endpoint` 先前已在 main 修好：使用 `127.0.0.1:1`，並設 `CLAUDE_CODE_MAX_RETRIES=1`。
- PR #907 修正另外 4 處同樣寫法：`remote_control_client.rs`、`d123_update.rs`、`d216_mode_row_api_error.rs`、`hooks/src/http/tests.rs`。
- PR 與合入後 main（`a73fbd9ac`）的 CI 都通過，包含 sa012 全檔測試。目前部署版就是這個 commit。
- **保留 1 處：** `d242_key_endpoint/request_paths.rs:132`。該測試要啟動真的伺服器，不能改用固定的 1 號 port；取得 port 到伺服器啟動之間仍有很短的空窗。它不是需求點名的測試，目前也沒有失敗紀錄，lead 建議不登錄，真的發生偶發失敗再處理。

## Steps
1. 依上述證據判定，用 Edit 更新 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 的 D-107 一列，狀態欄與備註一起改。
2. 指定該檔絕對路徑 commit。
3. 在本單 Reply 寫結果，標題用 `###`，最後一行 `**Done：** <commit>`。

## Reply

### 執行結果（2026-12-28，pm，commit cff87caf，僅改 `oh-my-moda/docs/requirements/backlog.md`）

證據核對通過（lead 2026-12-28 核對）：PR #907 已於 2026-12-27 23:53 合入 main（a73fbd9ac），CI 通過（含 sa012 全檔測試），僅改測試不改產品程式，不需 qa。保留 1 處 `d242_key_endpoint/request_paths.rs:132`（需啟動真實伺服器，非需求點名測試，無失敗紀錄，lead 建議不登錄，真的發生偶發失敗再處理）。

**D-107**：`In Progress → Deployed`，備註已更新為 PR #907 已合入 CI 通過、僅改測試不改產品程式、不需 qa，Deployed。

**Done：** cff87cafa03ca755f87c2eceb917dc6e714979dd
