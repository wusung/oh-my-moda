**Task ID:** SA-372（第 1 批）
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** Medium，v0.13.0，排在 SA-371 之後
**前置：D-411 合入 main 後才能派（目前未合入）。** 與 SA-369（PR #1143）、SA-370 不並派。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-372-swe-<n>`（`<wt>`，分支 `SA-372-swe-<n>`，從 main 建）

# 會話識別標頭與金鑰標頭名稱（REQ-398 FR-398-01～07）

## 過期與前置（讀碼，未執行）

- D-411 同改 `anthropic.rs`、`chat_completions/client.rs`、`moda.rs`、`model_access.rs`、`model_access/custom.rs`。
- **本批做不到，延後：**
  - FR-398-03 與 AC-398-02 的 `opencode-go` 預設：型錄未合入。
  - FR-398-02 的 REQ-326 供應商：SA-370 未做，只做 moda。
- triage 原寫的 `models.rs:37` 是 `chat_completions/models.rs`（33 行套用標頭）。

## 裁決

1. moda 的 Anthropic Messages 端點要送（OQ-1）：主回合、子代理、壓縮、標題、分類器都送。
2. 走 `/chat/completions` 的 moda 路徑（`moda_session`：遠端控制、`subagent` 等子命令）：FR-398-02 只寫 Messages 端點，本批不送，Reply 列出呼叫端，由 lead 決定。
3. 會話 id 用 ommd 會話 UUID；不保存時用本次行程的隨機 UUID。子代理與上層 id 一律新的 v4 UUID，不由任何使用者資料衍生。
4. 用戶端只由 `Settings` 建立、拿不到會話 id：在 model crate 開新模組保存目前會話 id，CLI 在開始、resume、`/clear`、fork 時更新。
5. 標頭須在 `custom_headers::apply` **之後**設定（`anthropic/response.rs` 約 34 行），且用取代（`headers_mut().insert`），不可用 `.header()` 追加出兩個值。
6. `sessionHeader`、`apiKeyHeader`、`apiKeyPrefix` 用在對話、清單與輔助請求；違反 FR-398-07 時停用該供應商並警告；值一律遮蔽。
7. `/v1/models` 等非 Messages 請求是否帶會話標頭：CC 未測，不送，問 sa。
8. 跨來源重新導向：`tls/redirect.rs` 已拒絕跟隨，用測試確認，不另寫一套。

## 行數（皆不在 module-baseline）

`anthropic.rs` 605、`response.rs` 87、`client.rs` 405、`definition.rs` 164、`parse.rs` 420、`headers.rs` 133。

## 測試（先寫，確認修正前失敗）

`cli/tests/it/sa372_gateway_headers.rs`（依字母序登記）：AC-398-01、02（不含 `opencode-go`）、03、04、05、06。啟動目錄、使用者名稱、會話名稱含 `CANARY`，所有標頭值不得出現。
NFR-398-01：不設新欄位時自訂供應商請求不變。搜尋未發現斷言「moda 請求沒有額外標頭」的既有測試（未逐一核對），以 CI 為準。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-model -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-372:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa372_`（項數大於 0），另跑 `sa365_`、`d411_`。隔離 HOME、127.0.0.1 stub、假金鑰。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- `<wt>/docs/usage.md` 寫兩個新鍵，並說明會話標頭讓端點能歸併同一會話（NFR-398-03，標「v0.13.0 起，尚未出版」）；做法記在 `<wt>/docs/notes/swe/SA-372.md`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### Lead 裁決（2027-01-01）：規格採用，等 D-411 合入

- moda 的 `/chat/completions` 路徑**不送**會話標頭：FR-398-02 只要求 Messages 端點，Claude Code 也沒有對應的路徑。自訂供應商有設 `sessionHeader` 時，不論走哪種端點都照設定送。
- 裁決 4 要改：「在 model crate 保存目前會話 id」是整個行程共用的狀態。開工時先確認同一個行程會不會同時有多個會話（遠端控制、背景會話、子代理）。會的話不可用全域變數，否則會把甲會話的 id 送進乙會話的請求；改為隨請求或以 task-local 傳遞。先把呼叫端清單與選定做法寫進 Reply，由 lead 確認後再實作。
- 測試加一項：`/clear` 前後的請求標頭值不同，且同一會話內的主回合與子代理相同。

### lead 稽核（2027-01-01）

未派。等 D-411（PR #1176，有衝突）合入。
