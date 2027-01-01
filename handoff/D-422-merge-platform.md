**Task ID:** D-422
**PR:** #1162 https://github.com/wusung/oh-my-moda/pull/1162
**分支：** D-422-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-422-swe-20262792
**Head：** 3528ef5f7c64d4c6582552ec4e43afe6437deeb3
**標題：** 查詢 git 狀態時可立即中斷，並加上逾時
**開立：** task_pr.py 2027-01-01 19:42:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-422
**分支:** D-422-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-422-swe-20262792

## 本次修正與原因

PR #1162 CI FAIL（run 53118016539）：sa376_mtls::endpoint_refuses_without_a_client_certificate 失敗，錯誤為「connection was not ready」導致 `connection_hint` 回傳 `None`，預期的「server requires a client certificate」提示缺失，CI 無法合入。

在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-422-swe-20262792 內修正，同一張 PR 重推，重新 review 新 head。

- `oh-my-moda/crates/oh-my-moda-model/src/tls/connection_hint.rs`：當錯誤鏈無 TLS 警告（`tls = None`）且未載入用戶端憑證（`is_loaded = false`）時，回傳「the server requires a client certificate; set CLAUDE_CODE_CLIENT_CERT and CLAUDE_CODE_CLIENT_KEY」提示，避免 sa376_mtls 測試因提示缺失而失敗。
- `docs/notes/swe/D-422.md`：補 `## 2027-01-01 swe-20262971` 節，記錄退回項目（引用 D-422-verify-fail.md）、根因與教訓。

本次僅修正 CI 失敗阻塞項目，不修本任務以外的問題。

## git log --oneline main..HEAD

3528ef5f7c D-422: 修正 connection_hint 在未載入用戶端憑證且連線失敗時補發憑證提示，讓 sa376_mtls CI 通過
0a9785f7e3 D-422: merge main 並解 tests/it/main.rs 衝突，PR #1162 重新可合併
ef750e2df6 D-422: merge main 並解 tests/it/main.rs 衝突，PR #1162 重新可合併
cfde0bbb95 D-422: 解與 main 的合併衝突，PR #1162 重新可合併
d5c5c1adb8 D-422: 組系統提示的 git 改非同步，可中斷並有逾時
0a96c71908 D-422: 慢 git 擋住中斷的重現測試

## 驗收條件（來自 handoff/D-422-merge-platform.md）

- 查詢 git 狀態時，不再擋住中斷。
- 修正前：大型 repo 或 git 回應很慢時，`-p` 收到 SIGINT、SIGTERM，或互動模式按 `Esc`，都要等 git 結束才有反應，而且沒有逾時。
- 現在：立刻中斷，git 與它啟動的子行程一起停止。
- 分支與工作區狀態合計超過 10 秒沒有結果時，請求照常送出，系統提示寫明 git 狀態無法取得。
- git 正常時，系統提示的內容不變。

本機已執行 `quick_test.py test oh-my-moda-cli sa376_mtls`：QUICK PASS，10 項測試通過（run 53133239611）。全套測試由 CI 判定。
