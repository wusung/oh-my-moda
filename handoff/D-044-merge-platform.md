**Task ID:** D-044
**PR:** #902 https://github.com/wusung/oh-my-moda/pull/902
**分支：** D-044-swe-20262532
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-044-swe-20262532
**Head：** acffe0ca08c92c628e770006c8c0cae867350886
**標題：** D-044: 撤回分類器接入 autoMode 規則（專案檔可放寬自動核准）
**開立：** task_pr.py 2026-12-27 16:08:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-044 撤回 PR #901（merge f15533a7，分類器 prompt 接入 autoMode 字串規則），原因：

1. 不可信 repo 的專案 autoMode.allow 會併入生效設定，放寬自動核准。
2. 規則攤平成一串，失去 environment/allow/soft_deny/hard_deny 類別。
3. allow 排在 soft_deny/hard_deny 前面，順序錯誤。
4. $defaults 原樣送出。

接線之後須在 D-191、D-192 合入後完成；逐類別標示；deny 優先於 allow；不送出未展開的 $defaults。

Commit：
- 676e06f0d Revert "Merge pull request #901 ..."（保留 "This reverts commit ..." 內文）
- acffe0ca0 D-044: 撤回 autoMode 接線（PR #901）並補防護測試（docs/notes/swe/D-044.md、tests/d044_project_rules.rs）

新增防護測試 crates/oh-my-moda-cli/tests/d044_project_rules.rs（user/project/custom settings x trusted/untrusted）：驗證分類器請求不攜帶任何 autoMode 規則標記；撤回前 4 失敗、撤回後 4 通過。

module_lint：MODULE-LINT OK 1108，baseline 未調高。

開 PR 時本機整套測試（cargo test --workspace --no-fail-fast）尚未跑完（背景任務 bu10ebehs 進行中），未中止；CI 會跑同一套，結果待補進交接單 Reply。不合併，不直接執行 gh。

TASKPR OPEN

**已合入：** PR #902 ca853f31bd50d7454e6d0af437bd9d5577c24ac1（pr_merge.py）
