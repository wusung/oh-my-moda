**Task ID:** SA-376
**PR:** #1040 https://github.com/wusung/oh-my-moda/pull/1040
**分支：** SA-376-swe-20262700
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-20262700
**Head：** 54b1c548ebf2fcd17c13864edfdb56ecc111d592
**標題：** 代理選擇與 CA 憑證來源（SA-376 commit 1+2）
**開立：** task_pr.py 2026-12-30 17:34:11（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

**暫緩合併：** 三個 commit 只做了一部分，第 2 個 commit 審查不通過；三個 commit 都通過後由 lead 刪除本行。

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-376
**分支:** SA-376-swe-20262700
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-20262700
**交換單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-376-swe-20262700.md

`git log --oneline main..HEAD`:
```
54b1c548e SA-376: CA 憑證來源與提示（commit 2/3）
4a1d5061f SA-376: 更正代理整合測試的預期（lead 修正）
138424fdf SA-376: 補代理整合測試，修正 NO_PROXY 與啟動提示（commit 1 續）
469e49b10 SA-376: 代理選擇由 ommd 一律做出（commit 1/3）
```

改了哪些檔與原因：

Commit 1（代理選擇）：
- `crates/oh-my-moda-model/src/tls/proxy_guard.rs` — 代理變數一律由 ommd 選擇，不分端點協定；新增 InvalidProxy Reason（Url/Protocol），SCHEMES=["http","https"]，no_proxy 回退 NO_PROXY，Resolver.selected 簡化，skipped_all_proxy
- `crates/oh-my-moda-cli/src/setup/network_notice.rs` — notices(env) 回傳 Vec<String>，印 skipped_all_proxy 與 NODE_TLS_REJECT_UNAUTHORIZED=0 警告
- `crates/oh-my-moda-cli/src/setup/proxy_check.rs` — exit_if_invalid 在檢查通過後呼叫 notices()
- `crates/oh-my-moda-cli/src/setup/mod.rs` — 加入 `pub(crate) mod network_notice;`
- `crates/oh-my-moda-model/src/tls/proxy_guard/tests.rs` — 代理單元測試（choose 表格、no_proxy 重組、blocked_requests 等）
- `crates/oh-my-moda-cli/src/setup/network_notice/tests.rs` — notices() 單元測試（5 測試，無 static SHOWN）
- `crates/oh-my-moda-cli/tests/it/sa376_proxy.rs` — 代理整合測試（14 列，P1/P2/P3/P8/L3/K4/K6/K8/K11/K7/K9 等）
- `crates/oh-my-moda-cli/tests/it/main.rs` — 登記 `mod sa376_proxy;`

Commit 2（CA 憑證）：
- `crates/oh-my-moda-model/Cargo.toml` — 加 webpki-root-certs=1、tracing workspace、webpki=0.103（透過 rustls-webpki lib 名稱）
- `crates/oh-my-moda-model/src/tls.rs` — 匯出 root_settings，client_config() 使用 roots()
- `crates/oh-my-moda-model/src/tls/roots.rs` — 新增 RootSettings：CLAUDE_CODE_CERT_STORE/system/bundled/extra，NODE_EXTRA_CA_CERTS PEM 解析，roots() 按需載入系統憑證庫
- `crates/oh-my-moda-model/src/tls/ca_hint.rs` — 新增 ca_hint() 沿 source() 鏈偵測 UnknownIssuer，io::Error 用 get_ref()
- `crates/oh-my-moda-model/src/tls/roots/tests.rs` — CLAUDE_CODE_CERT_STORE 各種值、NODE_EXTRA_CA_CERTS 四種檔案、去除重複等
- `crates/oh-my-moda-model/src/tls/ca_hint/tests.rs` — ca_hint 對 UnknownIssuer / 其他 rustls 錯誤 / io::Error 包裝的測試
- `crates/oh-my-moda-model/src/client_timeouts.rs` — describe() 三個分支組好 message 後統一加 ca_hint 提示
- `crates/oh-my-moda-model/src/tls/proxy_guard.rs` — describe_error 與 request_error 附加 CA 提示
- `crates/oh-my-moda-cli/src/setup/network_notice.rs` — 加入 root_warnings() 輸出

驗收條件：
- `cargo check -p oh-my-moda-model` 通過（無錯誤，僅 workspace 未使用 dependency 警告）
- `cargo check -p oh-my-moda-cli` 通過
- `oh-my-moda-model --lib`：tls:: 29 測試通過（含 ca_hint、roots、proxy_guard）
- `oh-my-moda-cli sa376_`：14 整合測試 QUICK PASS
- `oh-my-moda-cli d245_`：17 整合測試 QUICK PASS
- `oh-my-moda-cli d145_`：68 整合測試 QUICK PASS
- `oh-my-moda-model sa261_`：TLS CA 政策測試通過

未做（第 3 個 commit，等 lead 審查後）：
- `it/sa376_ca.rs` 整合測試（CA 與 TLS stub）
- `docs/usage.md` 企業網路章節
- `docs/notes/swe/SA-376.md`

**純文件：** 否
