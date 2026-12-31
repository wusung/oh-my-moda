**Task ID:** D-108
**PR:** #1071 https://github.com/wusung/oh-my-moda/pull/1071
**分支：** D-108-swe-20262745
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-108-swe-20262745
**Head：** ff6806637206d5db73cb67e543a0656b2c0896c9
**標題：** 支援 529/overloaded 退避環境變數（CLAUDE_CODE_OVERLOADED_RETRY_BASE/MAX_DELAY_MS）
**開立：** task_pr.py 2026-12-31 12:33:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-108：未啟用 watchdog 的預設重試模式下，CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS（預設 500 ms，500～32000 ms）與 CLAUDE_CODE_OVERLOADED_RETRY_MAX_DELAY_MS（預設 32000 ms，32000～300000 ms）套用到 HTTP 529 與串流 overloaded_error 的退避；無效值視為未設定並於 stderr 警告，不截斷、不影響結束碼。

變更：
- crates/oh-my-moda-model/src/retry/policy.rs：新增 OVERLOADED_*_ENV 常數、RetryPolicy 欄位（overloaded_base_delay/overloaded_max_delay 與提升為欄位的 max_delay）、from_env() 讀取並對無效值印 stderr 警告後採預設值、delay() 新增 overloaded 參數。
- crates/oh-my-moda-model/src/retry.rs：Retrier::run 傳入 is_overloaded（error_status == 529），涵蓋 HTTP 529 與串流 overloaded_error。
- 新增單元測試（retry/policy/tests.rs）與整合測試（tests/it/d108_overloaded_retry_env.rs，註冊於 tests/it/main.rs），驗證 AC-168-32 / AC-168-33。
- docs/usage.md 新增「模型重試環境變數」一節；docs/notes/swe/D-108.md 記錄做法與測試結果。

測試結果（本機 cargo test -p oh-my-moda-model）：retry::policy::tests 7/7、d108 整合測試通過、model crate 完整 124/124 通過；module_lint MODULE-LINT OK 1577，無新違規、未調高基準。

**已合入：** PR #1071 2b7a5843a2f506dbd6ea742e9d3e32b07fed9c46（pr_merge.py）
