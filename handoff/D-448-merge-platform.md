**Task ID:** D-448
**PR:** #1208 https://github.com/wusung/oh-my-moda/pull/1208
**分支：** D-448-swe-20262900
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-448-swe-20262900
**Head：** 92dc4b7dbbb4c0cc5eb263ce44dffba6e0cb8b12
**標題：** swe-ommd 派工檢查前置
**開立：** task_pr.py 2027-01-01 13:25:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**純設定：** 是

**Task ID:** D-448
**分支:** D-448-swe-20262900
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-448-swe-20262900
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-448-swe-20262900.md

git log --oneline main..HEAD:
92dc4b7dbb D-448: swe-ommd 派工前讀交接單前置條件（跳過未滿足者），規則寫進 reference/handoff.md

改了哪些檔與原因：
- scripts/py/swe_ommd_dispatch.py：派工前讀 handoff/<TaskID>-lead.md 的前置條件，未滿足跳到下一張。
- scripts/tests/test_swe_ommd_dispatch.py：新增 7 個前置條件測試（無前置行、無、前置已滿足、前置未滿足跳下一張、#PR 已/未合併、解析不出）。
- .claude/skills/oh-my-moda-workflow/reference/handoff.md：補充前置欄位格式規則。

驗收條件：
- scripts/tests/test_swe_ommd_dispatch.py 加測試，先確認修改前失敗（無前置行、無、前置已滿足、前置未滿足跳到下一張、解析不出），gh 用替身。
- 修正後 17/17 測試通過。
- 全套 test_*.py 與本變更直接相關者 17/17 通過；其餘失敗為 pre-existing。
- 規則寫進 reference/handoff.md（同一 PR）。
- commit 訊息以 D-448: 開頭。

測試輸出摘要：
- 修改前：FAILED (failures=3)。
- 修正後：test_swe_ommd_dispatch.py Ran 17 tests, OK。

**已合入：** PR #1208 c1b25de23ee965baf73e264d9d4c8c5c304813f8（pr_merge.py）
