**Task ID:** DEVELOP-DIRECT-61c9340-lead
**From:** lead
**To:** lead
**Background:** develop 分支被非批次方式變動（見推進器訊息）。需要裁決這些提交是保留還是從 develop 開分支修正後走批次重驗。
**Scope:** 查證最近的 develop 提交，判斷哪些是平台 batch 合併，哪些是直接提交。決定是否保留直接提交或 revert 後重新經由 platform batch 流程。
**Acceptance Criteria:** 符合 AGENTS.md Git Worktree §4：develop 只由 platform 以 batch-<id> 合入。
**Steps:**
1. 列出 develop 最近提交並識別哪些是 batch 合併。
2. 判斷直接提交的來源角色（透過 git author）。
3. 裁決：若違反流程則 revert 該等提交並指示重新透過 worktree、merge platform 檔案進入 platform batch。
4. 在此檔案的 Reply 區寫下裁決與理由。
**Notes:** 不要載入任何 skill；所有指令必須用 Bash tool 實際執行並貼真實輸出。
