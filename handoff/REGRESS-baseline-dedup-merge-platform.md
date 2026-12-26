**Task ID:** REGRESS-baseline-dedup
**PR:** #862 https://github.com/wusung/oh-my-moda/pull/862
**分支：** REGRESS-baseline-dedup
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-baseline-dedup
**Head：** 74d7c443c063a2b8983c5e82aff2207b0330fe33
**標題：** REGRESS dedup：prev 報告已列失敗不重判
**開立：** task_pr.py 2026-12-26 23:13:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: REGRESS-baseline-dedup
分支: REGRESS-baseline-dedup
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-baseline-dedup
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-baseline-dedup-qa.md
改動: scripts/regress-acceptance.sh（第 116-121 行：前一輪 regress 報告中已列為 FAIL/TIMEOUT 的同一失敗，不再重判為新失敗；prev 納入最近一份 regress 報告基線）
原因: coordinator REGRESS-baseline-dedup 判讀去重要求，避免每輪部署都重開 REGRESS-<hash>-triage 判讀單
驗收條件: regress-acceptance.sh 在新沙盒執行，prev 報告的已列失敗不被重判為新失敗；不改 cargo-gate；不自行合併 PR（pr-merge.sh 執行）
