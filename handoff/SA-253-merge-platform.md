**Task ID:** SA-253
**PR:** #392 https://github.com/wusung/oh-my-moda/pull/392
**分支：** SA-253-swe-20261832
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-253-swe-20261832
**Head：** 20c27ce37333cf8d5f9de46cb559fef332bf43e4
**標題：** 實作 REQ-243 Git PR flow 系統提示區塊
**開立：** task_pr.py 2026-12-19 20:01:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-253
分支：SA-253-swe-20261832
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-253-swe-20261832/oh-my-moda
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-253-swe-20261836.md
PR 紀錄：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-253-merge-platform.md

本次修正與原因：
- CI lint（run 50482110650, job=lint）因 agent.rs 801 行 > 800 行上限（新違規，未列於 scripts/module-baseline.json）擋下 SA-253；SA-253 在 system_prompt_parts 新增 git_pr_flow() 一行造成。
- 修正：在 agent.rs 內將 run() doc comment 精簡為一行（行為不變），文件回到 799 行；module_lint 現在 MODULE-LINT OK 310。
- 新增 docs/notes/swe/SA-253.md 2026-12-19 swe-20261836 節（結果／根因／教訓）。
- 驗收：cargo check --workspace --tests EXIT 0；cargo test --workspace --no-fail-fast EXIT 0；git_pr_flow 單元測試 6/6 通過。
  （d018_input_echo 在本機曾出現抖動失敗，與本改動無關，同程式碼重跑皆通過；CI 仍為最終判定。）

git log --oneline main..HEAD：
20c27ce37 SA-253: 修正 CI lint：agent.rs 超過 800 行上限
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

**已合入：** PR #392 de71c9f8dc1b09c82866233a042f1d3793208446（pr_merge.py）
