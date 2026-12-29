**Task ID:** SA-332
**PR:** #1004 https://github.com/wusung/oh-my-moda/pull/1004
**分支：** SA-332-swe-20262653
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-332-swe-20262653
**Head：** ad207e660911ff73a6e69d7cd5564a079fa119ac
**標題：** 支援 API_TIMEOUT_MS，限制每次嘗試等待回應標頭的時間
**開立：** task_pr.py 2026-12-30 03:45:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-332 第 2 批，REQ-303 B 節）

支援環境變數 `API_TIMEOUT_MS`：每次嘗試等待回應標頭的上限（毫秒）。

- 設定後，等待標頭只看這個值，不受 `OMMD_MODEL_READ_TIMEOUT_SECS` 限制；收到標頭後的串流仍由後者控制。
- 逾時照常重試，每次嘗試重新計時；錯誤訊息指出變數名稱與目前的值。
- `/chat/completions`（非串流）以此值限制整個回應。
- `0` 表示不限制等待標頭的時間，但 `/chat/completions` 仍有 300 秒上限。
- 負數或非數字視為未設，每個程序警告一次。

## 實作

reqwest 的 `read_timeout` 也涵蓋等待標頭，無法分開設定。設定此變數時 client 不設 `read_timeout`，改由 `client_timeouts/api_timeout.rs` 計時；未設時行為不變。

## 與 Claude Code 的差異

未設時等待標頭的上限維持 120 秒，Claude Code 為 600 秒。

## 測試

- model 單元測試：`client_timeouts`、`anthropic`、`retry`
- model 整合測試：`sa332_`、`d033_`、`d048_`、`d049_`、`d106_`、`d109_`、`d115_`、`d244_`
- cli 整合測試（執行檔層級）：`sa332_`、`d110_`、`d049_`

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1004 aeb077f2ed5b01ef9122ab6c82bf09c65cfe5781（pr_merge.py）
