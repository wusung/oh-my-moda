**Task ID:** SA-376
**PR:** #1092 https://github.com/wusung/oh-my-moda/pull/1092
**分支：** SA-376-swe-20262759
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-20262759
**Head：** 090be4c21a1c457fe4cf6896b7eaeb742dddb841
**標題：** 支援用戶端憑證（mTLS）與憑證輪替
**開立：** task_pr.py 2026-12-31 17:45:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-376
分支: SA-376-swe-20262759
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-20262759
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-376-swe-20262759.md

## Commit 清單（main..HEAD）
090be4c21 Merge branch 'main' into SA-376-swe-20262759
9680808cc SA-376: d116 預期清單補上 CLAUDE_CODE_CLIENT_KEY_PASSPHRASE
c80198764 Merge branch 'main' into SA-376-swe-20262759
a54c2575d SA-376: 重整用戶端憑證模組、提示與測試，補文件筆記
f5d17598a SA-376: 支援用戶端憑證（mTLS）與憑證輪替

## 改了哪些檔與原因
- oh-my-moda/crates/oh-my-moda-model/src/tls/client_identity.rs（新）：讀取 PEM 憑證與私鑰，支援 PKCS#8 加密私鑰解密（CLAUDE_CODE_CLIENT_KEY_PASSPHRASE），實作 rustls ResolvesClientCert 與憑證重新讀取（問題文字逐字符合 handoff 表，不含密碼與私鑰內容）。
- oh-my-moda/crates/oh-my-moda-model/src/tls/client_identity/tests.rs（新）：單元測試（無 env/空白/憑證+鑰/加密正確密碼/Bag Attributes/各類問題文字/reload 四情境/Debug+summary 不漏密/resolve 回 current）。
- oh-my-moda/crates/oh-my-moda-model/src/tls.rs：加 mod client_identity；config_with_roots 加 identity 參數（Some → with_client_cert_resolver + Resumption::disabled；None → with_no_client_auth）；新增 connection_hint。
- oh-my-moda/crates/oh-my-moda-model/src/tls/ca_hint.rs：把錯誤鏈走訪（io::Error 用 get_ref() 轉為 &dyn StdError）抽成共用函式。
- oh-my-moda/crates/oh-my-moda-model/src/tls/proxy_guard.rs：describe_error/request_error 改用 connection_hint；CA 提示輸出一字不變。
- oh-my-moda/crates/oh-my-moda-model/src/client_timeouts.rs：describe 改用 connection_hint。
- oh-my-moda/crates/oh-my-moda-model/src/retry.rs：Retrier::run 在 budget.take 成功後、on_retry 前，FailureKind::Connection 時呼叫 reload_client_identity()；重試規則、次數、等待時間不變。
- oh-my-moda/crates/oh-my-moda-model/Cargo.toml：加 pkcs8 = { version = "0.10", default-features = false, features = ["std", "pem", "encryption"] }；dev-dependency 加 pkcs5。
- oh-my-moda/crates/oh-my-moda-cli/Cargo.toml：cli dev-dependency 加 pkcs5 = { workspace = true }。
- oh-my-moda/Cargo.toml：workspace.dependencies 加 pkcs5 = { version = "0.7", default-features = false, features = ["pbes2"] }。
- oh-my-moda/crates/oh-my-moda-config/src/env.rs：SENSITIVE_ENV_VARS 加 CLAUDE_CODE_CLIENT_KEY_PASSPHRASE（不加兩個路徑變數）。
- oh-my-moda/crates/oh-my-moda-cli/src/setup/network_notice.rs：debug log 加 client_identity_summary() 行，並登記 set_client_identity_logger 記錄函式。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs：依字母序登記 mod sa376_mtls；mod sa376_mtls_reload。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/sa376_support.rs：端點模組加 ClientCertEndpoint stop()、set_client_ca()、issue_client_cert() 與 original_ca()，支援伺服器 CA 執行中輪替測試；require_client_cert 記錄 peer_certificates 第一張憑證 DER。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/sa376_mtls.rs（新）：整合測試 t1～t7、t11（無憑證拒絕/憑證+私鑰成功/加密私鑰正確密碼/只設一個+錯密碼/端點不要求憑證/bash env 傳兩個路徑變數不傳密碼/使用者設定檔 env）。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/sa376_mtls_reload.rs（新）：整合測試 t8～t10（同一行程 stream-json 多輪：輪替成功/DISABLE=1 失敗/只換憑證不相符後切回舊 CA 舊憑證成功）。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/sa376_mtls_support.rs（新，腳本補）：端點模組補助檔。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/d116_subprocess_env.rs：d116 預期清單補上 CLAUDE_CODE_CLIENT_KEY_PASSPHRASE（敏感變數自動檢查）。
- docs/usage.md：mTLS 一節加四個變數說明、輪替規則、密碼不外洩；最後「尚未支援」改為只剩 /status。
- docs/notes/swe/SA-376.md：補實際測試結果與 run 編號。

## 驗收條件
- FR-327-05 mTLS：兩個路徑變數都設且可用時，端點要求用戶端憑證就送出；兩個都沒設時行為與現在完全相同。
- FR-327-06 憑證輪替：模型請求因連線層錯誤失敗、且既有規則允許重試時，重新讀取兩個檔；內容改變而且可用就換成新憑證再重試；新檔不能用時保留原憑證；CLAUDE_CODE_DISABLE_MTLS_RELOAD_ON_STALE_CONNECTION=1 或 true 時不重新讀。
- NFR-327-01、02：密碼不傳給子程序；兩個路徑變數照常傳遞；任何輸出與 log 都不含私鑰內容與密碼。
- AC-327-04、05、06、11：設定有問題時照常啟動、寫 debug log；連線失敗時錯誤訊息附上原因與變數名稱；私鑰沒加密時忽略密碼；PKCS#8 加密以密碼解密。

本機 cargo check（oh-my-moda-model --tests、oh-my-moda-config、oh-my-moda-cli --tests）與 module_lint 已通過（MODULE-LINT OK）；整合測試 sa376_ 已在 GitHub quick-test 跑過。
