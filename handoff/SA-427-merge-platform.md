**Task ID:** SA-427
**PR:** #1220 https://github.com/wusung/oh-my-moda/pull/1220
**分支：** SA-427-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-427-swe-20262796
**Head：** 06ee6ce14ab87814653fad899a5dde25772a0dc5
**標題：** SA-427: 子代理 API 錯誤回報
**開立：** task_pr.py 2027-01-02 00:34:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-427
分支: SA-427-swe-20262796
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-427-swe-20262796
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-427-swe-20263009.md

PR #1220 與 main 衝突（head 03064da7845bb16e56b1560b662cc6809e445eee），GitHub 無法合併；退回原因：衝突。已在 worktree 執行 `git merge main`（不 rebase／force），解決 docs/usage.md 與 oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs 兩處衝突（保留雙方內容；測試模組依字母序註冊 sa427_subagent_api_error 與 sa415_param_rules），提交 06ee6ce14a；docs/notes/swe/SA-427.md 補 2027-01-02 swe-20263009 筆記（結果、根因、教訓）。未實作退回檔未註明的其他任務變更。

main..HEAD:
06ee6ce14a SA-427: 合入 main 並解決 PR #1220 合併衝突
03064da784 SA-427: 修正 a_dropped_connection_ 測試在斷線時找不到 agent 結果 block
a18f7f7395 SA-427: 修正 sa427_ 測試 CLAUDE_CODE_MAX_RETRIES=0 導致全部失敗
9343bbdf1c Merge branch 'main' into SA-427-swe-20262796
d4ac6a68a9 SA-427: 子代理被 API 錯誤中止時交回部分輸出
198fac7e3f SA-427: 子代理遇 API 錯誤時回報可讀的中止原因

驗收條件：
- oh-my-moda-cli sa427_：11 項通過，0 失敗（本地 cargo test；GitHub Actions 單一 run 曾因上述斷線測試 panic 停止，現已修正）
- oh-my-moda-agent --lib：1727 項通過，0 失敗（QUICK PASS，GitHub Actions run 53159707765）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
