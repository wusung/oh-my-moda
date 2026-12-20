**Task ID:** MAIN-CI-fail-904d240601a1
**PR:** #534 https://github.com/wusung/oh-my-moda/pull/534
**分支：** MAIN-CI-fail-904d240601a1-sa043-sa074
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-904d240601a1-sa043-sa074
**Head：** 09b458dcac16dccb6680e32644c21e0897398f10
**標題：** MAIN-CI-fail-904d240601a1: 修 sa043/sa074_run_loop 新失敗（D-060 Redo GET /v1/models 衝突）
**開立：** task_pr.py 2026-12-20 23:42:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
MAIN-CI-fail-904d240601a1: 修 sa043/sa074_run_loop 新失敗（D-060 Redo GET /v1/models 衝突）

PR #514 (D-060 Redo) 將 resolve_max_tokens 改為 async，於發訊息前先打 GET /v1/models 取模型上限。
sa043 的 mock() 與 sa074 的 start_mock() 未處理此請求，導致連線槽位位移：
- sa043：bodies.get(1) 讀到初始訊息 JSON 而非工具結果，7 項斷言失敗
- sa074：mock hits 從 1 變 2，assert_eq!(hits.load(), 1) 失敗

修：在兩者的 mock 循環中加入 GET /v1_models 偵測，回 404 並 continue（不儲存 body、不計入 hits、不消耗 canned response），參照 common/mod.rs start_echo_mock。

cargo test --test sa043_permission_prompts：11 passed
cargo test --test sa074_run_loop：2 passed

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>

**已合入：** PR #534 96c62d76654c20099c854696652ec15d2738e312（pr_merge.py）
