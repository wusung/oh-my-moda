**Task ID:** SA-332
**PR:** #993 https://github.com/wusung/oh-my-moda/pull/993
**分支：** SA-332-swe-20262639
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-332-swe-20262639
**Head：** 1613b143385f74c798936650440eedb12d34e26f
**標題：** 模型請求可加上自訂標頭
**開立：** task_pr.py 2026-12-30 02:13:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-332 第 1 批，REQ-303 A 節）

經過公司代理或閘道時，可用環境變數替模型請求加上標頭。

- 讀取 `OMMD_CUSTOM_HEADERS`，未設定時用 `ANTHROPIC_CUSTOM_HEADERS`。每行一個，格式為 `名稱: 值`。
- 適用於所有模型請求、模型清單與 `--file` 下載。MCP、WebFetch、更新檢查等其他連線不加。
- 可取代 `x-api-key`、`Host`、`anthropic-version` 等標頭。ommd 已用 `Authorization` 送出憑證時保留原值。`Content-Length`、`Transfer-Encoding`、`Connection` 忽略。
- 標頭無效時不送出請求、不重試，結束碼 1。訊息只寫第幾個標頭，不顯示名稱與值。
- 使用說明更新在 `docs/usage.md`。

驗收條件：AC-303-01～04、06、07。

## 尚未包含

- `API_TIMEOUT_MS`（第 2 批）。
- 專案層 `env` 的憑證標頭規則（FR-303-06、AC-303-08）：等 SA-320。專案層 `env` 目前整段不生效，所以這條路徑不存在。

## 測試（GitHub Actions）

- cli：`sa332_` 6、`d242_` 36（1 ignored）、`d258_` 20、`d151_` 24、`d145_` 68 passed
- model：`custom_headers` 3、`model_limits` 6 passed
- config：`env` 54 passed

`custom_headers` 第一次執行有 1 項失敗，原因是測試用值 `ab` 剛好出現在訊息的「variable」中；改用不會重複的值後通過，產品程式沒有變更。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #993 8341e9c01b4f4b54a3fdc7ba0490ef80a95dd8f3（pr_merge.py）
