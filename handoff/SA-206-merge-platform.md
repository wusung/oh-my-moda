**Task ID:** SA-206
**PR:** #89 https://github.com/wusung/oh-my-moda/pull/89
**分支：** SA-206-swe-1197
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-1197
**Head：** 7cc5b46c2f778f63bdda83aa4c280a4300596eff
**標題：** SA-206: agent loop 達最大迭代上限時直接回錯，不再注入收斂提示重新生成（併入 main 重推 PR #89）
**開立：** task_pr.py 2026-12-13 06:43:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-206
**分支：** SA-206-swe-1197
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-1197
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-swe-20261278.md
**PR：** #89（保持開著，重推後同一張 PR 更新、重新 review）

**本次修正與原因：**
PR #89 先前因兩項問題退回：
1. 測試失敗（新增失敗）：d018_per_key_echo_visible_before_enter、d018_echo_restored_after_session_exit（`cargo test -p oh-my-moda-cli --test d018_input_echo`：2 passed；2 failed；失敗耗時 20.07s 為 PTY 逾時放棄，符合 docs/test-reports/D-018.md 已記錄的 CI 全套載荷時序偶發徵狀，隔離重跑綠）。互動模式 `/exit` 流程不會呼叫模型，與 SA-206 變更的 `crates/oh-my-moda-agent/src/loop_.rs` 無因果關係；經代碼覆核，無程式碼缺陷可修，故未對 d018 測試或程式碼做變更。
2. PR #89 與 main 衝突（head 36ef3c8d，main 已前進至 924160c3，GitHub 無法合併）。

本輪在 worktree 內執行 `git merge main`（不 rebase、不 force）：僅 `crates/oh-my-moda-agent/src/loop_.rs` 產生內容衝突，已用 Edit 工具解決；其餘檔以 main 端平台狀態為準。`loop_.rs` 解衝突後保留 SA-206 語義：`AgenticLoop::run()` 達最大迭代上限時直接回傳 anyhow 錯誤（含最大迭代次數、迄今 tool calls 進度與 progress_summary），不再向模型注入收斂提示並重新生成（移除 FR-196-05 收斂生成邏輯）。已 commit 7cc5b46c。

**git log --oneline main..HEAD：**
7cc5b46c SA-206: 併入 main，保留迭代上限直接回錯，不再注入收斂提示重新生成
36ef3c8d SA-206: agent loop 達最大迭代上限時直接回錯，不再注入收斂提示重新生成

**驗收條件：**
- commit 訊息含 SA-206（已完成：7cc5b46c）；
- 不在本機編譯，build／test 由 GitHub Actions CI 判定；
- 不跑 cargo test、不寫測試報告／QA、不合併、不移除 worktree。

下一步：推進器規則 10b-pr 開 review tab 審查；merge-guard、CI、review 都通過後由 pr-merge.sh 合併。
