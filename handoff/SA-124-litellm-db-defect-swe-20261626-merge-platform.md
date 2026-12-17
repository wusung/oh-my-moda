**Task ID:** SA-124-litellm-db-defect-swe-20261626
**PR:** #285 https://github.com/wusung/oh-my-moda/pull/285
**分支：** SA-124-litellm-db-defect-swe-20261626
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-124-litellm-db-defect-swe-20261626
**Head：** 80ddbf6ef1e9ebedfcdd099359e4944e291eb37f
**標題：** SA-124: 修正 litellm db 連線錯誤導致 ommd-moda 無限超時
**開立：** task_pr.py 2026-12-17 21:29:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## Task ID
SA-124-litellm-db-defect-swe-20261626

## 分支
SA-124-litellm-db-defect-swe-20261626

## Worktree
/home/ubuntu/Workspace/oh-my-moda-wt/SA-124-litellm-db-defect-swe-20261626

## 派工單
/home/ubuntu/Workspace/oh-my-moda/handoff/SA-124-litellm-db-connection-defect-swe-20261626.md

## 變更摘要（git log --oneline main..HEAD）
80ddbf6e SA-124: 修正 litellm db 連線錯誤導致 ommd-moda 無限超時

## 改了哪些檔與原因
- `oh-my-moda/crates/oh-my-moda-model/src/anthropic.rs`
  - `AnthropicModel::new`：將 reqwest Client 從 `Client::new()` 改為 `Client::builder().timeout(Duration::from_secs(30)).build()`，為所有請求加入 30 秒上限，避免 `send().await` 無限等待。
  - `list_models`：以 `tokio::time::timeout(Duration::from_secs(10), ...)` 包裝 `/v1/models` GET 請求，給 probe 檢查較短的 per-request 超時；逾時時回傳明確錯誤 `timed out fetching model list from {host} after 10s`。
  - 新增 `use tokio::time::timeout;` 與 `use std::time::Duration;`（Duration 已匯入，僅補 `timeout`）。
  目的：litellm 服務監聽 127.0.0.1:4000 但資料庫未連線時，`/v1/models` 會長時間阻塞導致 ommd-moda 無限超時，所有 swe-ommd 試跑無法運行。加入超時後可快速回報錯誤而不無限等待。

## 驗收條件
- `cargo check --workspace --tests` 通過（無編譯錯誤）
- `cargo test --workspace --no-fail-fast` 通過（0 failed）
- 錯誤訊息清楚指出連線失敗或超時原因，不洩漏憑證（僅携帶 host）

## 註記
最小修正，僅改動 model crate 1 個檔；未改 .github/、scripts/；單檔 ≤300 行。

**已合入：** PR #285 9dd6e0bbae34c66a204af9906249abfa4dfd61f4（pr_merge.py）
