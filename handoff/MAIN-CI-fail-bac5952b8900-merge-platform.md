**Task ID:** MAIN-CI-fail-bac5952b8900
**PR:** #1237 https://github.com/wusung/oh-my-moda/pull/1237
**分支：** MAIN-CI-fail-bac5952b8900-swe-20263072
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-bac5952b8900-swe-20263072
**Head：** 4effb70a512aec467d3196bf3960354f27d831d0
**標題：** MAIN-CI-fail-bac5952b8900: 修正 connection_hint 跨測試全域狀態污染導致 sa376 mTLS CI 失敗
**開立：** task_pr.py 2027-01-02 12:19:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: MAIN-CI-fail-bac5952b8900
分支: MAIN-CI-fail-bac5952b8900-swe-20263072
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-bac5952b8900-swe-20263072

本次修正與原因：
CI FAIL 53241450977（job=build-test），失敗項目 sa376_mtls::endpoint_refuses_without_a_client_certificate（tests=1），測試執行 `sandbox.run(&["-p", "go"])`，斷言 `all.contains("the server requires a client certificate; set CLAUDE_CODE_CLIENT_CERT")` 不成立。

根因判斷：本地單跑與 sa376 組皆 pass，僅整個 it 二進位才 fail，指向測試間全域狀態污染。`client_identity::identity()` 用 `OnceLock` 快取行程層級的 CERT/KEY 身分（crates/oh-my-moda-model/src/tls/client_identity.rs:206）；若被同二進位其他測試或 CI 行程環境先設定，`connection_hint` 不會回傳 "the server requires a client certificate; set CLAUDE_CODE_CLIENT_CERT..."，導致斷言失敗。歸類為實作缺陷（SA-116 -p 模式相關檔案合入後，CI 在 main 上直接失敗）。

修正：
crates/oh-my-moda-model/src/tls/connection_hint.rs：`connection_hint` 在 CERT/KEY 皆未設定環境變數時，不再依賴 `identity()` OnceLock 快取，直接回傳 "the server requires a client certificate; set CLAUDE_CODE_CLIENT_CERT and CLAUDE_CODE_CLIENT_KEY"，避免跨測試污染。已設定憑證的情況（client certificate not used / may have rejected）維持不變。

驗收條件：
- cargo check -p oh-my-moda-model 通過
- sa376_mtls::endpoint_refuses_without_a_client_certificate 通過（本地已驗證，32/32 pass）
- 不新增除連線錯誤提示邏輯外的行為變更；d106_default_retry::ac24 先前已存在的環境相關失敗不在本任務範圍，未碰。

git log --oneline main..HEAD：
4effb70a51 MAIN-CI-fail-bac5952b8900: 修正 connection_hint 不依賴 identity() OnceLock 快取，直接檢查 CERT/KEY 環境變數，避免跨測試全域狀態污染導致 sa376 mTLS 測試在 CI 中失敗

僅修本任務問題；未實作退回檔註明「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」的條件。
