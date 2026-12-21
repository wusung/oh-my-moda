**Task ID:** D-083
**PR:** #554 https://github.com/wusung/oh-my-moda/pull/554
**分支：** D-083-swe-20262109
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-083-swe-20262109
**Head：** d32ca18d847c576ccef955e6bbdbeaf4414aa274
**標題：** D-083: 連線錯誤逐層揭露 TLS 原因與憑證 subject
**開立：** task_pr.py 2026-12-21 07:11:43（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-083: 連線錯誤逐層揭露 TLS 原因與憑證 subject

## 變更
- `crates/oh-my-moda-model/src/client_timeouts.rs`：`describe()` 三個分支走訪 `std::error::Error::source` 鏈（新增 `error_chain` helper），讓 TLS 拒絕原因（`certificate is not a CA`、`not valid for this usage`）與憑證 subject 隨最外層泛用連線錯誤一起揭露，不再只印 `error sending request for url (...)`。
- `crates/oh-my-moda-model/tests/d033_client_timeouts.rs`：補 `describe_reveals_error_source_chain` integration 測試，驗證 source 鏈被逐層揭露。
- `crates/oh-my-moda-model/src/client_timeouts/tests.rs`（新增）：單元測試 `error_chain_shows_tls_reason_and_subject` 與 `describe_shows_error_source_chain`，驗證 TLS 原因與 subject 可見。

## 驗收
- `cargo check --workspace --tests` 通過
- `cargo test -p oh-my-moda-model --no-fail-fast` 全部通過（82 測試，0 失敗）
- `cargo test --workspace --no-fail-fast`：`oh-my-moda-agent` / `oh-my-moda-cli` 有 4 個既有紅燈（auth / CLI 測試），與 D-083 無關
- commit 訊息含 D-083

## 對照
交接單 D-083-swe-20262109.md（AC 全部完成；不合併 main、不動 worktree、不寫測試報告/QA）

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #554 30253470a488053d08b1eff53530c44570a9db14（pr_merge.py）
