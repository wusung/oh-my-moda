**Task ID:** SA-376
**PR:** #1040 https://github.com/wusung/oh-my-moda/pull/1040
**分支：** SA-376-swe-20262700
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-20262700
**Head：** c7927c187f80617ced6156cfd72d006beb795231
**標題：** 代理選擇與自訂 CA 憑證來源（SA-376 commit 1+2+文件）
**開立：** task_pr.py 2026-12-30 18:54:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-376
**分支:** SA-376-swe-20262700
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-20262700
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-376-swe-20262700.md

`git log --oneline main..HEAD`:
```
c7927c187 SA-376: 補代理與自訂 CA 使用文件（docs/usage.md、docs/notes/swe/SA-376.md）
30de32a02 SA-376: 修正 CA 憑證來源，補整合測試（lead 修正，第 2 個 commit 續）
54b1c548e SA-376: CA 憑證來源與提示（commit 2/3）
4a1d5061f SA-376: 更正代理整合測試的預期（lead 修正）
138424fdf SA-376: 補代理整合測試，修正 NO_PROXY 與啟動提示（commit 1 續）
469e49b10 SA-376: 代理選擇由 ommd 一律做出（commit 1/3）
```

改了哪些檔與原因：
- crates/oh-my-moda-model/src/tls/proxy_guard.rs — 代理變數一律由 ommd 選擇，不分端點協定；新增 InvalidProxy Reason（Url/Protocol），SCHEMES=["http","https"]，no_proxy 回退 NO_PROXY，skipped_all_proxy；describe_error/request_error 附加 CA 提示
- crates/oh-my-moda-model/src/tls/roots.rs（新）— RootSettings：CLAUDE_CODE_CERT_STORE/system/bundled/extra，NODE_EXTRA_CA_CERTS PEM 解析，roots()
- crates/oh-my-moda-model/src/tls/ca_hint.rs（新）— ca_hint() 沿 source() 鏈偵測 UnknownIssuer
- crates/oh-my-moda-model/src/tls.rs — 匯出 root_settings，client_config() 使用 roots()
- crates/oh-my-moda-model/src/client_timeouts.rs — describe() 統一加 ca_hint 提示
- crates/oh-my-moda-cli/src/setup/network_notice.rs（新）— notices(env) 回傳 Vec<String>，加入 root_warnings()
- crates/oh-my-moda-cli/src/setup/proxy_check.rs — exit_if_invalid 檢查通過後呼叫 notices()
- crates/oh-my-moda-cli/src/setup/mod.rs — 加入 network_notice 模組
- crates/oh-my-moda-model/Cargo.toml — 加 webpki-root-certs=1、tracing workspace
- 各 tests.rs 單元測試；crates/oh-my-moda-cli/tests/it/sa376_proxy.rs（新）與 tests/it/main.rs 登記 mod sa376_proxy
- docs/usage.md — 新增「企業網路：代理與自訂 CA」章節；將大寫 SOCKS5:// 條目改為 v0.11.0 以前限制
- docs/notes/swe/SA-376.md（新）— swe 筆記（結果／根因／教訓）

驗收條件：
- cargo check -p oh-my-moda-model / -p oh-my-moda-cli 通過（由 CI 判定）
- oh-my-moda-model --lib：153 項（含 ca_hint、roots、proxy_guard）
- oh-my-moda-cli sa376_：22 項 QUICK PASS（run 52729054289）
- oh-my-moda-model sa261_：8 項 QUICK PASS（run 52729613242）
- oh-my-moda-cli d244_：5 項 QUICK PASS（run 52730419008）
- oh-my-moda-cli d245_：17 項 QUICK PASS（run 52730970925）
- oh-my-moda-cli d145_：68 項 QUICK PASS（run 52731785408）
- oh-my-moda-cli d116_：10 項 QUICK PASS（run 52732280319）
- oh-my-moda-cli d267_：27 項 QUICK PASS（run 52732783553）
- module_lint 通過

本次不直接執行 gh，不合併，不移除 worktree；以 task_pr.py 開立／更新同一張 PR，等推進器規則 10b-pr 開 review tab 審查，merge-guard／CI／review 通過後由 pr-merge.sh 合併。

**暫緩合併：** 三個 commit 只做了一部分，第 2 個 commit 審查不通過；三個 commit 都通過後由 lead 刪除本行。
