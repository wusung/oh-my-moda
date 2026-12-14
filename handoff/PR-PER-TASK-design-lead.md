# PR-PER-TASK：platform 合併改為單純 gh pr merge（lead 設計＋排程）

**From：** coordinator　**To：** lead　**日期：** 2026-12-09　**優先：** 高

## 使用者指示（原文）
「platform 合併工作 應該是單純呼 gh merge，而不是自己處理」

## 現況（實測 2026-12-09 20:44 批次）
- platform 在本機跑 batch-merge.sh 把 swe 分支合進 batch 分支，再跑基準、build、test、寫報告。BATCH-20261209-2044 只有 1 個任務（SA-200-swe-1121），因合併衝突 0/1，platform 仍花了約 15 分鐘做本機合併、基準、建置、測試、報告。
- 衝突、建置、測試都在 platform 本機處理，和「合併＝gh pr merge」相反。

## 目標行為（coordinator 依使用者指示整理，細節由 lead 裁決）
1. swe 完成後推自己的分支，開 PR（一個任務一張 PR，base main），取代 handoff 合併單＋本機批次。
2. 檢查交給 GitHub：CI（build-test、lint 等）在 PR 上跑；衝突以 PR 的 mergeable 狀態判斷，CONFLICTING 退回該 swe 在自己的 worktree 併 main 解衝突。
3. review tab 判定 PR（沿用 pr/pr-auto-merge 的 review 流程與敏感路徑分級）。
4. 合併只做 `gh pr merge --merge --match-head-commit <head>`，由腳本執行，條件為 CI 綠、review PASS、不屬於 user-merge。platform 不在本機 git merge、不解衝突、不本機 build／test。
5. 跨任務整合問題：合入後 main 的 CI 與回歸負責；失敗時開 revert PR，或交 triage。

## 請 lead 決定並回覆
- platform 是否保留角色：只負責「呼叫合併腳本與收尾」，或完全由推進器執行。
- batch-merge.sh、merge-guard 的規則（例：crates/ 外的 .rs、大量刪除）如何移到 PR 檢查（CI job 或 review checks.md）。
- 出版線、候選版切點如何對應「一個任務一張 PR」。
- 過渡方式：進行中的批次怎麼收尾。
- 時程：pr/pr-auto-merge（review → 腳本合併）合入後接著實作，會共用它的 pr_policy、pr_merge、review_start。

## 限制
- 改流程時同一個 commit 更新 reference 檔（AGENTS.md）。
- 新程式用 Python（scripts/py），改既有 bash 的段落要搬到 Python。
- 改 repo 檔一律用 codemod。

## Reply
coord: swe 已完成 PR-PER-TASK-swe-pr-check.md，PR 檢查工作流實作完成。2026-12-10

**Done：PR-PER-TASK 平台合併改為單純 gh pr merge 工作流已設計並交 swe 實作（PR-PER-TASK-swe-pr-check.md），platform 角色縮為呼叫合併腳本與收尾，merge-guard 規則移至 PR 檢查。2026-12-10**