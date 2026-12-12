**Task ID:** SA-206
**PR:** #89 https://github.com/wusung/oh-my-moda/pull/89
**分支：** SA-206-swe-1197
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-1197
**Head：** 36ef3c8d5fb2acbe7839fd72e5e6234a53e9af4d
**標題：** SA-206: agent loop 達最大迭代上限時直接回錯，不再注入收斂提示重新生成
**開立：** task_pr.py 2026-12-13 06:01:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-206
**分支：** SA-206-swe-1197
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-1197/oh-my-moda
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-swe-1197.md
**改動（git log --oneline main..HEAD）：**
36ef3c8d SA-206: agent loop 達最大迭代上限時直接回錯，不再注入收斂提示重新生成

**改了哪些檔與原因：**
- crates/oh-my-moda-agent/src/loop_.rs：達最大迭代上限時，不再向模型注入 convergence prompt 並再次 generate，改為立即回傳 anyhow 錯誤（含最大迭代次數、迄今 tool calls 進度、progress_summary），讓呼叫端依進度摘要決定重試；移除 FR-196-05 的收斂生成邏輯（-49/+8 行）。

**驗收條件：**
- commit 訊息含 SA-206（已完成：36ef3c8d）；
- 不在本機編譯，build／test 由 GitHub Actions CI 判定；
- 不跑 cargo test、不寫測試報告／QA、不合併、不移除 worktree。
