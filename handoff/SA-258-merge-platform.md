**Task ID:** SA-258
**PR:** #565 https://github.com/wusung/oh-my-moda/pull/565
**分支：** SA-258-swe-20262135
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-258-swe-20262135
**Head：** d279317d5cc0a549977eba64249bef62783ca7b3
**標題：** 修正 /device/token 權杖交換 body 與補 request body 斷言（review agent FAIL）
**開立：** task_pr.py 2026-12-21 13:04:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-258
分支: SA-258-swe-20262135
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-258-swe-20262135
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-258-swe-20262140.md

git log --oneline main..HEAD:
2d7eecce1 SA-258: 修正 CI lint，merge_and_validate 成長超基準，拆 inferenceIdpOidc 裁決至 idp 模組
db508f3bd SA-258: Redo 實作 inferenceIdpOidc 設定鍵與真實 IdP 裝置碼登入
d279317d5 SA-258: 修正 /device/token 權杖交換 body 與補 request body 斷言（review agent FAIL）

本次修正與原因:
PR #565 review agent FAIL（SA-258-verify-fail.md §重驗）：`/device/token` 權杖交換請求 body 與同檔 IdP 端點契約互相矛盾，註解約定 `{"device_code","clientId":"ommd"}`，實作發送 `{"deviceCode": ..., "clientId":"ommd"}`，並且缺 RFC 8628 必要的 `grant_type`；mock IdP 單元測試不斷 request body，未覆蓋此缺陷，AC-252-01 無法通過黑箱驗證。

修正點：
- crates/oh-my-moda-agent/src/device_code_flow.rs：token 端點請求改為 `{"device_code", "clientId":"ommd", "grant_type":"urn:ietf:params:oauth:grant-type:device_code"}`，與端點契約及註解一致；新增 GRANT_TYPE 常數。
- crates/oh-my-moda-agent/src/device_code_flow/tests.rs：mock IdP 擷取 `/device/token` 請求 body；end-to-end 測試斷言 device_code=dc-1、grant_type 符合 RFC 8628、不得出現 deviceCode，並要求所有 body 可解析為 JSON。
- docs/notes/swe/SA-258.md：補 2026-12-21 swe-20262142 筆記（結果／根因／教訓，引用 SA-258-verify-fail.md）。

驗收條件:
- AC-252-01：設定 inferenceIdpOidc 與 ANTHROPIC_BASE_URL 後，應能透過 IdP 進行公司登入（現已有設定鍵與真實裝置碼流程，可透過 IdP 黑箱驗證）。
- AC-252-02：公司登入不得要求 apiKeyHelper 指令碼（實作不涉 apiKeyHelper）。

本機驗證：cargo check --workspace --tests 通過；device_code_flow 3/3、oh-my-moda-config 全通過；auth::tests 3 與 oh-my-moda-cli auth_status 為 main 上 pre-existing failure（與本改動無關，見基準 commit 75a25c66e）。

**已合入：** PR #565 34538a77f4594a3f9eff7b5f2916e5604744772b（pr_merge.py）
