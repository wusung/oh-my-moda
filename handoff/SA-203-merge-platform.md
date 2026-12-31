**Task ID:** SA-203
**PR:** #1149 https://github.com/wusung/oh-my-moda/pull/1149
**分支：** SA-203-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-20262788
**Head：** b33cff91d45eefc4ff484fb4a396a6acb15c5869
**標題：** plan 模式只放行本會話的計畫檔，專案設定不能把計畫目錄指到專案外
**開立：** task_pr.py 2027-01-01 02:24:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-203
**分支:** SA-203-swe-20262788

plan 模式的計畫檔例外收緊，並修正 D-378、D-379。

- plan 模式只允許寫入本會話的計畫檔。計畫檔是硬連結、計畫目錄在檢查後被換掉、或由子代理寫入時，不再套用例外。
- `ExitPlanMode` 與 plan 模式的檢查使用同一個計畫檔名稱，只建立新檔，不覆寫既有檔案。
- D-378：專案層設定的 `plansDirectory` 不能指到專案以外；使用者層設定不受影響。
- D-379：計畫目錄位於受保護目錄內時，計畫檔不再自動放行。

Commit `b33cff91d`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-config `--lib`：1329 項通過（run 53006973916）
- oh-my-moda-agent `--lib`：1727 項通過（run 53010767002）
- oh-my-moda-cli `d314_`：18 項通過（run 53011179780）
- oh-my-moda-cli `d378_`：3 項通過（run 53011687474）
- oh-my-moda-cli `sa203_`：4 項通過（run 53014429907）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1149 ec22e5b09959186923aebf1995cd5f49607edd27（pr_merge.py）
