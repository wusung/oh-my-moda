**Task ID:** SA-261
**PR:** #446 https://github.com/wusung/oh-my-moda/pull/446
**分支：** SA-261-swe-20261906
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-261-swe-20261906
**Head：** cbfaa0469845d202a2bd2efe53b1bc5b83d5eef0
**標題：** SA-261: TLS 拒絕非 CA 憑證（REQ-255，breaking）
**開立：** task_pr.py 2026-12-20 06:49:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-261（REQ-255，P1，breaking）
**分支：** `SA-261-swe-20261906`
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-261-swe-20261906
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-261-swe-20261906.md

## Commits（git log --oneline main..HEAD）
```
cbfaa0469 SA-261: merge main 解 docs/usage.md 衝突（保留 SA-273 段落，SA-261 段落接其後）
843f5add0 SA-261: TLS 拒絕非 CA／限定其他用途的 root 與中繼憑證（REQ-255）
```

## 本次修正（2026-12-20 swe-20261912，退回檔 SA-261-verify-fail.md：與 main 衝突）
- `git merge main`（未 rebase）：唯一衝突 `docs/usage.md` 檔尾，保留 main 的 SA-273 pluginRedirects 段落，SA-261 TLS 段落接在其後；`oh-my-moda/Cargo.toml` 自動合併（main 新增 `oh-my-moda-mcp` member＋本分支 reqwest rustls 設定並存）。
- 檢查 main 新增程式（`oh-my-moda-mcp` crate、`cloud_session`）：`rg 'reqwest::Client|Client::builder|Client::new()'` 查無繞過 `tls::client_builder()` 的新 client。
- 筆記：`docs/notes/swe/SA-261.md`。
- 合併後驗證：`cargo check --workspace --tests` Finished exit 0；`cargo test -p oh-my-moda-model --test sa261_tls_ca_policy` → `test result: ok. 8 passed; 0 failed`；`cargo test --workspace --no-fail-fast` → 1387 passed／2 failed：`tool::todo::tests::create_then_list_returns_pending_item`（並行時 session store 競態，`--test-threads=1` 為 `ok. 6 passed`）、`sa201_cache_lost_placeholder_removed_and_notified`（pty 負載逾時，`--test-threads=1` 為 `ok. 4 passed`）；兩者檔案本分支未改動，與 TLS 無關。`module_lint.py`：`MODULE-LINT OK 346`。

## 摘要
對標 Claude Code 2.1.347「TLS refuses trusted root and intermediate certificates that aren't marked as a certificate authority, or that are limited to another use」。所有 HTTP client 改走 rustls＋系統憑證庫，並套用 CA 憑證政策；移除 native-tls／OpenSSL。

## 驗證器做法
1. 載入 root（`rustls-native-certs`）時以 x509-parser 檢查：須 `basicConstraints CA:TRUE`；有 keyUsage 須含 keyCertSign；有 EKU 須含 serverAuth／anyEKU。不合格 root 不進 RootCertStore（另存供錯誤說明）。
2. 自訂 `ServerCertVerifier` 包 rustls `WebPkiServerVerifier` 做標準驗證（已拒絕無 CA 旗標、EKU 非 serverAuth 的中繼）。
3. 標準驗證通過後，以 webpki `verify_for_usage` 的 `verify_path` 回呼檢查實際路徑上的中繼（補 keyUsage keyCertSign）。
4. 失敗時若鏈接到被排除的 root 或中繼不合格，錯誤改為含 `certificate is not a CA` 或 `certificate not valid for this usage` 與憑證 subject 的訊息。
- provider：ring（Windows-gnu 交叉建置不需 cmake／nasm）；ALPN 不設，維持 HTTP/1.1（與原 native-tls 相同）。

## 改動檔與原因
| 檔案 | 原因 |
|---|---|
| `oh-my-moda/crates/oh-my-moda-model/src/tls.rs`、`tls/policy.rs`、`tls/verifier.rs`（新） | TLS 入口、單張憑證政策、ServerCertVerifier |
| `oh-my-moda/crates/oh-my-moda-model/src/lib.rs` | `pub mod tls;` 一行 |
| `model/src/moda.rs`、`model/src/client_timeouts.rs`、`agent/src/plugin.rs`、`agent/src/tool/webfetch.rs`、`cli/src/startup.rs`（2 處）、`cli/src/commands/{install.rs（2）,update.rs（2）,mcp/login.rs,mcp/add.rs,mcp/health.rs}` | 13 處 `Client::builder()`／`Client::new()` 改走 `tls::client_builder()`／`tls::client()`（各一行）；移除 3 個不再使用的 `use reqwest::Client;` |
| `oh-my-moda/Cargo.toml` | reqwest `default-features = false`＋`json, stream, charset, http2, system-proxy, rustls-tls-native-roots` |
| `oh-my-moda/crates/oh-my-moda-cli/Cargo.toml` | 移除 `rustls-tls`（webpki-roots） |
| `oh-my-moda/crates/oh-my-moda-model/Cargo.toml` | rustls（ring）、rustls-native-certs、rustls-webpki、x509-parser；dev：rcgen、tokio-rustls |
| `oh-my-moda/crates/oh-my-moda-model/tests/sa261_tls_ca_policy.rs`（新） | AC 測試 |
| `docs/usage.md` | NFR-255-01 breaking change 說明（受影響情形、重新簽發、移除舊副本） |

## AC 對應測試（rcgen 憑證鏈＋本機 tokio-rustls server）
- 對照組：`sa261_ca_root_and_ca_intermediate_connect`
- AC-255-01：`sa261_ac01_root_without_ca_flag_refused`
- AC-255-02：`sa261_ac02_intermediate_without_ca_flag_refused`
- AC-255-03：`sa261_ac03_root_key_usage_without_cert_sign_refused`、`sa261_ac03_intermediate_key_usage_without_cert_sign_refused`、`sa261_ac03_root_limited_to_client_auth_refused`、`sa261_ac03_intermediate_limited_to_client_auth_refused`
- `sa261_system_roots_client_builds`

## 測試前後證據
- 修改前：`error[E0432]: unresolved import oh_my_moda_model::tls`
- 政策停用突變（policy::check 恆 Ok）：`test result: FAILED. 2 passed; 6 failed`（root 無 CA／root KU／root EKU／中繼 KU 皆「實際連線成功」）
- 修改後：`test result: ok. 8 passed; 0 failed`
- `cargo check --workspace --tests`：Finished，exit 0
- `cargo test --workspace --no-fail-fast`：1336 passed／3 failed；3 項（`install_command_exit_zero_no_stderr_both_false`、`sa201_paste_collapse` 2 項）與 TLS 無關，單獨重跑皆 ok（負載下 flaky）
- `cargo tree -i openssl-sys`：`did not match any packages`（OpenSSL 已移除）
- `cargo check --workspace --target x86_64-pc-windows-gnu`：7 行 error，全在未改動的 `agent/src/auth/store.rs`（`std::os::unix`，既有問題）；oh-my-moda-model（rustls／ring）通過
- `module_lint.py`：`MODULE-LINT OK 339`

## 已知未涵蓋
`jsonschema 0.66` 預設 `resolve-http` 以自帶 reqwest 0.13 抓遠端 `$ref`，不經本政策（已記於交接單交 lead 裁決）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #446 cd682be202968dd16e0c3ab5eaa95864017a39c8（pr_merge.py）
