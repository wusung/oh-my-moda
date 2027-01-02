**Task ID:** D-438
**PR:** #1246 https://github.com/wusung/oh-my-moda/pull/1246
**分支：** D-438-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-438-swe-20262792
**Head：** 05244c3cf37ab03c7e33d533110f80a1e5cb9932
**標題：** D-438: 供應商回應加上大小上限
**開立：** task_pr.py 2027-01-02 18:44:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-438
**分支：** D-438-swe-20262792
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-438-swe-20262792
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-438-lead.md

改了什麼：供應商回應加大小上限（`bounded.rs`：SSE 單行 8 MiB、單次串流 256 MiB、整份 JSON 32 MiB、錯誤本文 1 MiB）。超限以錯誤結束、不重試、訊息不附回應內容。

併 main：`client_timeouts.rs` 衝突保留 main 的 `ResponseError` 與本分支的有界緩衝。

驗證：module_lint OK；quick_test `oh-my-moda-model d438_` 3 passed（run 53286097008）、`--lib` 231 passed（run 53285856305）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
