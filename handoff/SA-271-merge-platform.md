**Task ID:** SA-271
**PR:** #298 https://github.com/wusung/oh-my-moda/pull/298
**分支：** SA-271-swe-20261664
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-271-swe-20261664
**Head：** 49af9e6b23ca06f3d99fb9248e6da241899c8b00
**標題：** 實作 /code-review --stack 堆疊分支審查引擎
**開立：** task_pr.py 2026-12-18 03:50:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-271
分支：SA-271-swe-20261664
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-271-swe-20261664
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-271-swe-20261664.md

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/code_review.rs（新增）：/code-review --stack 堆疊分支審查引擎（堆疊分支偵測 find_stacked_branches、審查發現按分支分組 group_findings_by_branch、各分支 PR 評論規劃 plan_comments；不直接執行 gh，平台層負責發布）
- crates/oh-my-moda-agent/src/code_review/tests.rs（新增）：六項單元測試，驗證 AC-265-01/02（堆疊偵測與拓撲順序、分組、評論規劃、邊界錯誤、總發現數）
- crates/oh-my-moda-agent/src/lib.rs（修改，1 行）：註冊 code_review 模組

git log --oneline main..HEAD：
49af9e6b2 SA-271: 實作 /code-review --stack 堆疊分支審查引擎

驗收條件：
- AC-265-01：review_stack/find_stacked_branches 一次處理多個堆疊分支；group_findings_by_branch 將發現按分支分組（BTreeMap，字母序）。
- AC-265-02：plan_comments 為每個分支產出對應的 PR 評論規劃（pr 欄位留給平台層填寫，本模組不直接執行 gh）。
- NFR-265-01：單一分支審查不受影響（僅新增堆疊模組，未動 /code-review 本體）。
- NFR-265-02：cargo test --workspace 全綠。

驗證（本機）：
- cargo check --workspace --tests：通過（exit 0）。
- cargo test --workspace --no-fail-fast：全綠（所有測試 0 failed；新增 code_review 6 項全 pass）。
- 符合模組上限：code_review.rs 200 行、tests.rs 242 行（≤800）；lib.rs 僅增 1 行（≤300）。

不符合直接執行 gh、不改 .github/、不改 scripts/。

**已合入：** PR #298 7277fc8067a4b52d1ceb10469861f13645ae917c（pr_merge.py）
