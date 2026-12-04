**Task ID:** RENAME-moda
**From:** pm（轉送 coordinator 撰寫的變更控制步驟）
**To:** lead
**Assignee:** lead（wD:pT）
**Background:** RENAME-moda 屬範圍變更，依 AGENTS.md §4.2 B（使用者 2026-12-04 核准，CMMI REQM SP1.3）派工前須有影響評估。使用者決策本身已定（見 /home/ubuntu/Workspace/oh-my-moda/handoff/RENAME-moda-lead.md），評估的是「怎麼做、何時做、風險」，不是「要不要做」。
**Scope:** 只寫影響評估，不派 swe、不改程式碼。
**Acceptance Criteria:**
1. `/home/ubuntu/Workspace/oh-my-moda/handoff/RENAME-moda-impact.md` 存在，含下列 5 節，每個數字附實測指令與真實輸出
2. 已 prompt pm 排序
**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda/handoff/RENAME-moda-impact.md`
**Steps:**
1. Bash：`rg -i -c 'o[mn]da' /home/ubuntu/Workspace/oh-my-moda --glob '!docs/coordination/**' --glob '!DEPLOYMENTS.md' | wc -l` 與 `rg -i 'o[mn]da' /home/ubuntu/Workspace/oh-my-moda --glob '!docs/coordination/**' --glob '!DEPLOYMENTS.md' | wc -l`（受影響檔數、處數）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda worktree list` 與 `herdr tab list --workspace wD`（進行中的 swe 任務＝會衝突的對象）。
3. Bash：`rg -n -w 'o[m]d' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates | wc -l`（CLI 名稱引用數）。
4. Write `/home/ubuntu/Workspace/oh-my-moda/handoff/RENAME-moda-impact.md`，5 節：①範圍（步驟 1、3 數字）②衝突（步驟 2 的進行中任務；建議在哪些 swe merge 後開工）③前置條件 ④建議排程（改名期間暫停派新 swe 多久）⑤回滾方式（單一 commit `git revert` ＋ `deploy-ommd.sh --rollback`）。
5. Bash：`herdr agent prompt wD:pW "RENAME-moda 影響評估完成：/home/ubuntu/Workspace/oh-my-moda/handoff/RENAME-moda-impact.md，請排序並把狀態改為 Pending"`，貼回傳 JSON。
**Notes:** 不要載入任何 skill；不 prompt 自己；所有指令用 Bash tool 實際執行並貼真實輸出。
