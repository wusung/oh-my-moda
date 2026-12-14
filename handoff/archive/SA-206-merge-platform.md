**Task ID:** SA-206
**PR:** #89 https://github.com/wusung/oh-my-moda/pull/89
**分支：** SA-206-swe-1197
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-1197
**Head：** 1ce90a278ab3e1ed0acbe62007a9b4c051d520c1
**標題：** SA-206: agent loop 達最大迭代上限時直接回錯，合入 main 後重推 PR #89
**開立：** task_pr.py 2026-12-13 07:31:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-206
分支：SA-206-swe-1197
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-1197

本次修正與原因：
修正 PR #89 三項退回（SA-206-verify-fail.md）：

1. CI FAIL `oh_my_moda_agent::loop_::tests::test_max_iterations_env_override_and_progress_summary`（run 49035958312）：SA-206 將 run() 達最大迭代上限時的行為改為直接回錯，移除了 FR-196-05 收斂提示與重新生成，錯誤訊息不再包含 wrap-up 文字；測試斷言隨語義同步調整（移除 "Wrap-up:\ncalling 2"，補足 "Progress so far (2 tool calls)" 鎖定正確計數）。
2. review agent FAIL（head 759d5de3）：run() 以 messages.len() - 1 填寫「迄今工具呼叫數」，messages 可能預先包含系統提示詞、歷史紀錄與使用者訊息，導致「Progress so far (N tool calls)」回報錯誤次數；改用 guard.progress.len()，與 run_streaming 一致（crates/oh-my-moda-agent/src/loop_.rs:947）。
3. 與 main 衝突：已執行 `git merge main`（不 rebase、不 force），合併乾淨，HEAD 為 a665449f；本次修正以 1ce90a27 疊在其上。

未做項目（說明，詳見 SA-206-merge-platform.md）：
d018_input_echo 的 d018_per_key_echo_visible_before_enter、d018_echo_restored_after_session_exit 兩項失敗：SA-206 淨異動僅 crates/oh-my-moda-agent/src/loop_.rs（+8/-72），與 CLI PTY 輸入回顯（D-018）及互動模式 /exit 流程不會呼叫模型，無因果關係；屬 docs/test-reports/D-018.md 記錄的 CI 全套載荷時序偶發徵症，隔離重跑綠，故不對 d018 測試或程式碼做變更。

git log --oneline main..HEAD：
1ce90a27 SA-206: 修正 run() 迭代耗盡時「Progress so far」工具呼叫計數，並同步測試斷言
a665449f Merge branch 'main' into SA-206-swe-1197
759d5de3 Merge branch 'main' into SA-206-swe-1197
7cc5b46c SA-206: 併入 main，保留迭代上限直接回錯，不再注入收斂提示重新生成
36ef3c8d SA-206: agent loop 達最大迭代上限時直接回錯，不再注入收斂提示重新生成

驗收條件：
- commit 訊息含 SA-206；
- 分支與 main 無衝突（已 git merge main，可合併）；
- 本機未編譯（cargo 閘門擋 build／check／test），build／test 由 GitHub Actions CI 判定；
- 不跑 cargo test、不寫測試報告／QA、不合併、不移除 worktree；
- PR 保持開著，重推後同一張 PR（#89）更新、重新 review。
