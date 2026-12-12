**Task ID:** SA-206
**PR:** #89 https://github.com/wusung/oh-my-moda/pull/89
**分支：** SA-206-swe-1197
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-1197
**Head：** 759d5de3c1e0f1bc529d137c6156b1a072e82c17
**標題：** SA-206: agent loop 達最大迭代上限時直接回錯，合入 main 後重推 PR #89
**開立：** task_pr.py 2026-12-13 07:05:11（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** SA-206
**分支：** SA-206-swe-1197
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-1197
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-swe-20261280.md

**本次修正與原因：**
PR #89 先前兩度退回：(1) 與 main 衝突（main 已前進至 54afea80，遠端 head 仍為 36ef3c8d，GitHub 無法合併）；(2) CI 新增 d018_per_key_echo_visible_before_enter、d018_echo_restored_after_session_exit 兩項失敗（cargo test -p oh-my-moda-cli --test d018_input_echo：2 passed；2 failed，失敗耗時為 PTY 逾時放棄）。

本輪在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-1197 內執行 `git merge main`（不 rebase、不 force）：合併乾淨，未產生內容衝突，HEAD 為 759d5de3。d018 失敗符合 docs/test-reports/D-018.md 記錄的 CI 全套載荷時序偶發徵狀（隔離重跑綠），且互動模式 `/exit` 流程不會呼叫模型，與 SA-206 變更的 crates/oh-my-moda-agent/src/loop_.rs 無因果關係；代碼覆核無程式碼缺陷可修，故未對 d018 測試或程式碼做變更。

SA-206 語義保留：`AgenticLoop::run()` 達最大迭代上限時直接回傳 anyhow 錯誤（含最大迭代次數、迄今 tool calls 進度與 progress_summary），不再向模型注入收斂提示並重新生成（移除 FR-196-05 收斂生成邏輯）。本分支對 main 的淨異動僅 crates/oh-my-moda-agent/src/loop_.rs 一檔（+8/-72）。

**git log --oneline main..HEAD：**
759d5de3 Merge branch 'main' into SA-206-swe-1197
7cc5b46c SA-206: 併入 main，保留迭代上限直接回錯，不再注入收斂提示重新生成
36ef3c8d SA-206: agent loop 達最大迭代上限時直接回錯，不再注入收斂提示重新生成

**驗收條件：**
- commit 訊息含 SA-206（7cc5b46c、36ef3c8d）；
- 分支與 main 無衝突（已 `git merge main`，可合併）；
- 本機未編譯（cargo 閘門擋 build／check／test），build／test 由 GitHub Actions CI 判定；
- 不跑 cargo test、不寫測試報告／QA、不合併、不移除 worktree；
- PR 保持開著，重推後同一張 PR（#89）更新、重新 review。
