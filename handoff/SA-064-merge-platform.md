**Task ID:** SA-064
**PR:** #620 https://github.com/wusung/oh-my-moda/pull/620
**分支：** SA-064-swe-20262227
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-064-swe-20262227
**Head：** 4e8802696f4e2b3db646789c9b21db8cc32b0a8d
**標題：** SA-064: 登入時 Ctrl-C 立即取消，不再存下憑證
**開立：** task_pr.py 2026-12-22 22:39:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
TTY 下 `ommd auth login` 讀取金鑰時，按 Ctrl-C 沒有反應且回顯維持關閉；之後輸入金鑰並按 Enter 仍會登入並存下憑證（PR #551 引入的退步，擋 v0.9.0）。

**原因：** `Stdin::read_line` 遇到 EINTR 會自動重試，SIGINT 無法中斷讀取；讀到非空內容時也沒有檢查 SIGINT 旗標。

**修正：**
- 新增 `commands/auth/login/secret_input.rs`：同一執行緒以 `poll` 等待 stdin，每 100 ms 檢查 SIGINT 與逾時，不留下讀取執行緒。
- 回顯與 SIGINT 處置以 guard 還原，涵蓋取消、逾時、錯誤與 panic；還原後再檢查一次旗標才回傳金鑰。
- 取消時丟棄尚未讀取的輸入，避免金鑰流到使用者的 shell。
- 提示改在接管 SIGINT 之後才印。

**行為差異：** TTY 下只含空白的輸入視為取消。取消訊息、結束碼 130 與非 TTY 路徑不變。

**測試：**
- 新增 PTY 測試 `tests/sa064_login_cancel.rs`：修正前 4 項失敗，修正後 5 項通過，連跑 20 次都通過。
- 逾時、panic、SIGINT 優先於已到達的整行金鑰，由 `login/secret_input/tests.rs` 驗證；5 分鐘逾時沒有用執行檔實測。
- `cargo test --workspace --no-fail-fast`：2085 passed、0 failed、1 ignored。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #620 36f1680251d3657df7147549967b20fbda33c4cb（pr_merge.py）
