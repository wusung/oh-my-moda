# MAIN-CI-fail-bac5952b8900 筆記

## 2027-01-02 swe-20263072

- **結果**：`sa376_mtls::endpoint_refuses_without_a_client_certificate` 失敗（`/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-bac5952b8900-verify-fail.md`：CI FAIL 53241450977，測試執行 `sandbox.run(&["-p", "go"])`，斷言 `all.contains("the server requires a client certificate; set CLAUDE_CODE_CLIENT_CERT")` 不成立，判定為 SA-116 引入的 -p 模式回歸）。
- **根因**：本地單跑與 sa376 組皆 pass，僅整個 `it` 二進位才 fail，指向測試間全域狀態污染。`client_identity::identity()` 用 `OnceLock` 快取行程層級的 CERT/KEY 身分；若被同二進位其他測試（或 CI 行程環境）先設定，`connection_hint` 就不會回傳 "the server requires a client certificate; set CLAUDE_CODE_CLIENT_CERT..."，導致斷言失敗（尚未完全確認 CI 具體污染來源）。
- **教訓**：不依賴 `identity()` OnceLock 快取來決定「未設定憑證」的提示；`connection_hint` 應直接檢查環境變數是否設定，避免跨測試污染。修正前先確認 `cargo check` 與相關測試通過。
