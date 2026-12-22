**Task ID:** MAIN-CI-fail-49551a9ebf13
**PR:** #537 https://github.com/wusung/oh-my-moda/pull/537
**分支：** MAIN-CI-fail-49551a9ebf13-swe-20262068
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-49551a9ebf13-swe-20262068
**Head：** 09f72654614fab992860a4f3f059c50e7d5e11f3
**標題：** 修正 sa043/sa074 mock 未處理 D-060 GET /v1_models 導致連線槽位位移（併入 main 解衝突）
**開立：** task_pr.py 2026-12-21 02:08:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：MAIN-CI-fail-49551a9ebf13
分支：MAIN-CI-fail-49551a9ebf13-swe-20262068
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-49551a9ebf13-swe-20262068
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-49551a9ebf13.md
驗收條件：cargo test --test sa043_permission_prompts 11 passed、cargo test --test sa074_run_loop 2 passed

git log --oneline main..HEAD：
d7666c923 MAIN-CI-fail-49551a9ebf13: 併入 main 並解決 sa074 mock 合併衝突；補寫 swe-20262077 筆記
041f7fa1d MAIN-CI-fail-49551a9ebf13: 修正 sa043/sa074 mock 未處理 D-060 GET /v1_models 導致的連線槽位位移

改了哪些檔與原因：
- 併入 main（git merge main，不 rebase）：使 PR #537 與 main 可合併。main 已合入 PR #534 的同一 D-060 GET /v1_models mock 修正（commit 09b458dca 開發），故 sa043/sa074 與 main 一致，不另行改動程式邏輯。
- oh-my-moda/crates/oh-my-moda-cli/tests/sa074_run_loop.rs：合併衝突取 main 版（收到 GET /v1_models 預檢時回 404 並 continue，不佔腳本回覆）；sa043_permission_prompts.rs 自動合併，兩檔皆含 D-060 預檢處理。
- docs/notes/swe/MAIN-CI-fail-49551a9ebf13.md：補寫 2026-12-21 swe-20262077 筆記（結果／根因／教訓）。

原因：D-060 Redo 將 resolve_max_tokens 改為 async，ommd 於發訊息前先打 GET /v1_models；sa043::mock() 與 sa074::start_mock() 未處理此請求，導致連線槽位位移、8 測試失敗（sa043×7、sa074×1）。本次輪次為 PR #537 與 main 衝突退回（head 041f7fa1d），於原 worktree 併 main 解衝突後，重推同一張 PR。

本次未做的項目：cargo test --workspace --no-fail-fast 的 auth_status 與 oh-my-moda-agent --lib 失敗與本任務無關（auth_status 檢驗 OMMD_API_KEY，程式碼現讀 OMMD_AUTH_TOKEN 的命名 drift；loop_ 測試呼叫即時分類器），均未碰過本任務檔案，歸其他任務／CI 環境處理；CI 為最終判定。

驗收證據：
- cargo test --test sa043_permission_prompts：11 passed，0 failed
- cargo test --test sa074_run_loop：2 passed，0 failed
- cargo check --workspace --tests：通過

**已合入：** PR #537 96ecf3733b26782c4b6d8aecf6c9c906dedc397b（pr_merge.py）
