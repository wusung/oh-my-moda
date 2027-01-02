**Task ID:** D-245
**PR:** #1204 https://github.com/wusung/oh-my-moda/pull/1204
**分支：** D-245-swe-20262895
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-245-swe-20262895
**Head：** 5abb916d09bd3dde4ca69239f0c823065b7142bc
**標題：** Redo 讓 ALL_PROXY DNS 失敗時錯誤訊息含變數名與正確格式且不重試
**開立：** task_pr.py 2027-01-01 12:42:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-245
Branch: D-245-swe-20262895
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-245-swe-20262895
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/D-245-swe-20262895.md
Commits (git log --oneline main..HEAD):
5abb916d09 D-245: Redo ALL_PROXY DNS 失敗時回 InvalidProxy，訊息含變數名與正確格式且不重試

退回原因（驗收檔 docs/acceptance/D-245.md）：
- #K5 ❌：ALL_PROXY 無法解析（http 端點）時，錯誤訊息不含 `ALL_PROXY` 變數名與正確格式提示，不符 REQ-327 AC-327-09 K5；期望 exit 1、代理 0 筆、訊息含 `ALL_PROXY` 與 `use the form http://proxy.example.com:8080`、不直接連線、不重試。

修正（逐條對應退回原因）：
- K5：`crates/oh-my-moda-model/src/tls/proxy_guard.rs::invalid_proxy` 先檢查 `reqwest::Error` 本身（`Kind::Custom` 置放的 `InvalidProxy`），再走 `source()` 鏈。代理主機 DNS 失敗時回 `InvalidProxy`（不重試），`describe_error` 訊息含變數名 `ALL_PROXY` 與正確格式 `use the form http://proxy.example.com:8080`，不含主機與帳密；立即 exit 1，代理 0 筆，不直接連線。
- K5b（NO_PROXY 涵蓋端點）：未變更，保持直接連線成功（`choose` 優先 NO_PROXY 繞過，不送代理）。
- K5c（另設可用 HTTP_PROXY）：未變更，保持 `choose` 優先 HTTP_PROXY，忽略 ALL_PROXY。
- P5/P6/P6n/V：未變更，四個 http(s)_proxy 變數啟動時檢查不變。

驗收條件（AC-327-09：P5、P6、K5、K5b、K5c；K5-https 因 moda_env.py 強制 http 端點 SKIP）：
- P5 ✅、P6 ✅、P6n ✅、V ✅、K5b ✅、K5c ✅（前述）；K5 經本修正預期 PASS。

測試：
- 新增 `tls::proxy_guard::tests::dns_unresolvable_all_proxy_reports_variable_without_retry`（client_builder() 路徑：ALL_PROXY 指向無法解析主機 -> invalid_proxy 下cast、describe_error 含變數名與格式、非 TransportError、不含帳密）。
- `cargo test -p oh-my-moda-model --lib proxy_guard`：11 passed。

不實作（退回檔註明屬其他任務/阻塞於其他 REQ）：無。
K5-https：環境限制（moda_env.py 強制 http 端點），不影響 #K5 判定；若 PM 要求 https 半邊需另行授權直接執行 ommd。

**已合入：** PR #1204 dc3a5b790e67bd338444e95dd8ca71bfd6d98e72（pr_merge.py）
