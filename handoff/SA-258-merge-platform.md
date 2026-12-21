**Task ID:** SA-258
**PR:** #565 https://github.com/wusung/oh-my-moda/pull/565
**分支：** SA-258-swe-20262135
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-258-swe-20262135
**Head：** 2d7eecce1239d4361356be9c57d6661e521f59e2
**標題：** Redo 實作 inferenceIdpOidc 設定鍵與真實 IdP 裝置碼登入
**開立：** task_pr.py 2026-12-21 11:09:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-258
分支: SA-258-swe-20262135
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-258-swe-20262135
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-258-swe-20262140.md

git log --oneline main..HEAD:
2d7eecce1 SA-258: 修正 CI lint，merge_and_validate 成長超基準，拆 inferenceIdpOidc 裁決至 idp 模組
db508f3bd SA-258: Redo 實作 inferenceIdpOidc 設定鍵與真實 IdP 裝置碼登入

改動與原因:
- CI lint job=lint 失敗（SA-258-verify-fail.md）：module_lint 回報 oh-my-moda/crates/oh-my-moda-config/src/settings.rs::merge_and_validate 103 行 > 基準 102 行。SA-258 將 inferenceIdpOidc 的「僅 managed 生效」警告與賦值內嵌於 merge_and_validate；baseline 僅能下修，新違規阻擋 PR 合入。
- 新增 crates/oh-my-moda-config/src/idp.rs：resolve_inference_idp_oidc 獨立模組（lib.rs 註冊），settings.rs 呼叫之；merge_and_validate 101 行、settings.rs 1350 行，皆低於基準；以 --write-baseline 下修基準（檔案 1353→1350、函式 102→101）。
- docs/notes/swe/SA-258.md：補 2026-12-21 swe-20262140 筆記（結果／根因／教訓，引用 SA-258-verify-fail.md）。
- 本機驗證：cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast device_code_flow 3/3、oh-my-moda-config 344+/10+全通過；僅 auth_status 與 sa201_paste_collapse 為 main 上 pre-existing failure（於基準 commit 75a25c66e 同樣失敗，與本改動無關，見 SA-258-merge-platform.md）。

驗收條件:
- AC-252-01：設定 inferenceIdpOidc 與 ANTHROPIC_BASE_URL 後，應能透過 IdP 進行公司登入（現已有設定鍵與真實裝置碼流程，可透過 IdP 黑箱驗證）
- AC-252-02：公司登入不得要求 apiKeyHelper 指令碼（實作不涉 apiKeyHelper）
