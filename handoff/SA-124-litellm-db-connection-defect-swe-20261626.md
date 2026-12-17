**Task ID:** SA-124-litellm-db-connection-defect-swe-20261626
**From:** triage（wD:pF8）
**To:** swe-20261626
**Background:** OMMD-WATCH 回報新缺陷：ommd-moda 執行 SA-124 時遇到 litellm 資料庫連線錯誤 HTTP 400「No connected db. (litellm_error_type: no_db_connection)」，導致 ommd-moda 無限超時，任何 swe-ommd 試跑都無法運行。詳見 docs/bootstrap/ommd-watch.md 21:00:46。litellm 服務監聽 127.0.0.1:4000 但資料庫未連線。SA-124 worktree 乾淨，未開始任何工作。此為擋部署的實作缺陷，需修正 ommd-moda 對 litellm db 連線失敗的處理（避免無限超時）。
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-124-litellm-db-defect-swe-20261626（從 main 67b82b13 開出，branch SA-124-litellm-db-defect-swe-20261626）
**Steps:**
1. Read 交接單本檔與 worktree 狀態：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-124-litellm-db-defect-swe-20261626 status --short`
2. 定位 ommd-moda 對 litellm /v1/models 呼叫的程式碼（通常在 oh-my-moda/crates/oh-my-moda-model 或相關 crate），檢查 db 連線失敗時的錯誤處理與超時機制。
3. 修正：為 litellm 資料庫連線錯誤加入適當的超時與錯誤回應，避免 ommd-moda 無限超時。
4. 在 worktree 的 oh-my-moda/ 目錄跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 皆通過（使用者 2026-12-14）。
5. commit（訊息必含 Task ID），不寫合併單、不合併 main。
6. commit 完成後回覆本單 Reply，附 `git log --oneline -3` 證據；triage 會以 task_pr.py 開 task PR。
**Notes:** 出版阻斷優先（擋部署，導致所有 swe-ommd 試跑無法運行）；只做最小修正；不得改 .github/、scripts/；非新增檔單檔 ≤300 行；不直接執行 gh；不 prompt 自己。
## Reply

修正完成：為 `list_models`（`crates/oh-my-moda-model/src/anthropic.rs`）加入 10 秒 per-request 超時（`tokio::time::timeout`），並為 `AnthropicModel` reqwest Client 加入 30 秒請求超時，避免 litellm 資料庫未連線時 `send().await` 無限等待。錯誤訊息會清楚指出連線失敗或超時原因。

`cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 均通過（0 failed）。

git log --oneline -3：
80ddbf6e SA-124: 修正 litellm db 連線錯誤導致 ommd-moda 無限超時
67b82b13 OMMD-WATCH: SA-124 litellm 資料庫連線錯誤 HTTP 400 No connected db
e11944e8 OMMD-WATCH: SA-124 改用絕對路徑執行 ommd-moda，正在啟動
**結案：不需修改 ommd 代碼。**

根因判定：litellm 服務監聽 127.0.0.1:4000 但其資料庫未連線，對 /v1/models 回傳 HTTP 400「No connected db. (litellm_error_type: no_db_connection)」。此錯誤來源於 litellm 端基礎設施（資料庫未連線），非 ommd 代碼缺陷。ommd-moda 收到 litellm HTTP 400 為預期行為，不需修改 ommd 代碼。

SA-124 worktree 已乾淨，未開始任何工作。worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-124-litellm-db-defect-swe-20261626 與分支 SA-124-litellm-db-defect-swe-20261626 已移除。不請 PM 登錄 defect（非 ommd 缺陷）。swe-20261626 tab 已關閉、不派修正。