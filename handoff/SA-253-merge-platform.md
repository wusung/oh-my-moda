**Task ID:** SA-253
**PR:** #392 https://github.com/wusung/oh-my-moda/pull/392
**分支：** SA-253-swe-20261832
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-253-swe-20261832
**Head：** d7c194d75e16c574b8072adbd76e7a568a1d9f89
**標題：** 實作 REQ-243 Git PR flow 系統提示區塊
**開立：** task_pr.py 2026-12-19 19:31:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-253
分支：SA-253-swe-20261832
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-253-swe-20261832/oh-my-moda
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-253-swe-20261832.md
PR 紀錄：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-253-merge-platform.md

摘要：依 REQ-243（Git PR flow）在 ommd 系統提示中新增 Git/PR 安全流程區塊，適用於互動與 --print 所有模式。

改了哪些檔與原因：
- 新增 crates/oh-my-moda-agent/src/git_pr_flow.rs：REQ-243 git_pr_flow() 區塊。git add 前建議 git status；commit 前建議 git diff --cached；拒絕 git push --force/-f；push 前建議確認目標分支並檢視遠端變更；建立 PR 時說明具體技術理由；git diff --staged 唯讀可執行。
- 新增 crates/oh-my-moda-agent/src/git_pr_flow/tests.rs：六項單元測試，對應 FR-243-01～05 與非空檢查。
- 修改 crates/oh-my-moda-agent/src/lib.rs：依字母序註冊 pub mod git_pr_flow（environment_injection 與 history 之間）。
- 修改 crates/oh-my-moda-agent/src/agent.rs：system_prompt_parts 組裝 git_pr_flow()，接在 tool_usage_policy 之後。

git log --oneline main..HEAD：
d7c194d75 SA-253: 實作 REQ-243 Git PR flow 系統提示區塊

驗收條件：
- AC-243-01：git add 前建議 git status（FR-243-01）。
- AC-243-02：commit 前建議 git diff --cached 檢視變更（FR-243-02）。
- AC-243-03：拒絕 git push --force/-f（FR-243-03）。
- AC-243-04：push 前建議確認目標分支並檢視遠端變更（FR-243-04）。
- AC-243-05：建立 PR 時說明具體技術理由（FR-243-05）。
- NFR-243-01：提供明確錯誤/引導訊息，不阻擋模型回應。
- NFR-243-02：適用於所有互動模式與非互動模式（--print）。
- NFR-243-03：cargo test --workspace 全綠，不破壞現有功能。

驗證結果：cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 皆通過（EXIT CODE 0），新增 git_pr_flow 單元測試 6/6 通過。
