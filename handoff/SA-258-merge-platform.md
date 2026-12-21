**Task ID:** SA-258
**PR:** #565 https://github.com/wusung/oh-my-moda/pull/565
**分支：** SA-258-swe-20262135
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-258-swe-20262135
**Head：** db508f3bd54e12504c2407722ca431c9f557526f
**標題：** Redo 實作 inferenceIdpOidc 設定鍵與真實 IdP 裝置碼登入
**開立：** task_pr.py 2026-12-21 10:39:28（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-258
分支: SA-258-swe-20262135
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-258-swe-20262135
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-258-swe-20262135.md

git log --oneline main..HEAD:
db508f3bd SA-258: Redo 實作 inferenceIdpOidc 設定鍵與真實 IdP 裝置碼登入

改動與原因:
- oh-my-moda/crates/oh-my-moda-config/src/settings.rs: 新增 inference_idp_oidc 欄位（serde rename inferenceIdpOidc），from_obj 解析，merge_and_validate 僅由 managed settings 承載（OQ-1：managed settings 可承載 inferenceIdpOidc）
- oh-my-moda/crates/oh-my-moda-agent/src/device_code_flow.rs: 依 inferenceIdpOidc 分支，設定後走真實 IdP 裝置碼流程（POST /device/code 取 code、POST /device/token 轉換、儲存 CredentialMethod::Device）；未設定則保留模擬路徑（相容 REQ-101/SA-205）
- oh-my-moda/crates/oh-my-moda-agent/src/device_code_flow/tests.rs: 新增 mock IdP TCP Server 測試（pending-then-token 成功、過期錯誤、無 IdP 退回模擬）
- oh-my-moda/crates/oh-my-moda-cli/src/commands/auth/login.rs: run() 改為 async，--method device 路由至 DeviceCodeFlowHandler，移除「未實作」提早退出
- oh-my-moda/crates/oh-my-moda-cli/src/commands/auth/mod.rs: login::run 呼叫處加 .await
- docs/notes/swe/SA-258.md: 2026-12-21 swe-20262135 Redo 筆記（結果／根因／教訓）

驗收條件:
- AC-252-01：設定 inferenceIdpOidc 與 ANTHROPIC_BASE_URL 後，應能透過 IdP 進行公司登入（現已有設定鍵與真實裝置碼流程，可透過 IdP 黑箱驗證）
- AC-252-02：公司登入不得要求 apiKeyHelper 指令碼（實作不涉 apiKeyHelper）

cargo test --workspace --no-fail-fast：device_code_flow 3/3、settings 137/137、ommd --bin 316/316 通過；僅餘 resolve_auth_source×3、auth_status×3 為 main 上 pre-existing failure（於基準 commit 75a25c66e 同樣失敗，與本次改動無關）。
