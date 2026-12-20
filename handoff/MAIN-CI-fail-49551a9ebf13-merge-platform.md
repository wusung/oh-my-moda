**Task ID:** MAIN-CI-fail-49551a9ebf13
**PR:** #537 https://github.com/wusung/oh-my-moda/pull/537
**分支：** MAIN-CI-fail-49551a9ebf13-swe-20262068
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-49551a9ebf13-swe-20262068
**Head：** 041f7fa1d444822113ec38c8e4b4b7b91ad5086b
**標題：** 修正 sa043/sa074 mock 未處理 D-060 GET /v1_models 導致連線槽位位移
**開立：** task_pr.py 2026-12-21 01:07:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：MAIN-CI-fail-49551a9ebf13
分支：MAIN-CI-fail-49551a9ebf13-swe-20262068
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-49551a9ebf13-swe-20262068
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-49551a9ebf13.md
驗收條件：cargo test --test sa043_permission_prompts 11 passed、cargo test --test sa074_run_loop 2 passed

git log --oneline main..HEAD：
041f7fa1d MAIN-CI-fail-49551a9ebf13: 修正 sa043/sa074 mock 未處理 D-060 GET /v1_models 導致的連線槽位位移

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-cli/tests/sa043_permission_prompts.rs：mock() 在收到 D-060 的 GET /v1_models 預檢請求時回 404 並 continue，不佔腳本回覆槽位。
- oh-my-moda/crates/oh-my-moda-cli/tests/sa074_run_loop.rs：start_mock() 同上。
- docs/notes/swe/MAIN-CI-fail-49551a9ebf13.md：補寫本輪筆記（結果／根因／教訓）。

原因：D-060 Redo 將 resolve_max_tokens 改為 async，ommd 於發訊息前先打 GET /v1_models；兩 mock 未處理此請求，導致連線槽位位移、8 測試失敗（sa043×7、sa074×1）。
