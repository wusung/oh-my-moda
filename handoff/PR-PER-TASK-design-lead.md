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

**決策：**
1. platform 角色：僅保留「呼叫合併腳本與收尾」負責調用 gh pr merge 並處理結果通知，不執行任何 git merge、build 或 test。平台工作流簡化為：監控 PR 狀態 → 調用合併腳本 → 處理結果（成功/失敗通知）。

2. 規則遷移：batch-merge.sh 中的合併邏輯移至腳本 scripts/py/pr_merge.py 和 pr_policy.py，在其中加上 task 類別；merge-guard.sh 規則轉為 PR 前檢查的 GitHub Actions workflow（.github/workflows/pr-check.yml），其中：
   - crates/ 外的 .rs 檔案修改觸發失敗
   - 大量刪除（超過 150 行）需要額外說明，格式為 `**大量刪除：** <理由>`
   - 所有檢查失敗時自動加 label "merge-fail" 並留言詳細原因

3. 出版線對應：保持現行的 release.sh 流程不變，多版號線、MINOR 開放線、凍結、rc 120 分鐘間隔均維持。出版切點仍由 release.sh 依 main 分支決定，PR 合入 main 與批次合入 main 在出版流程中視為同一件事。

4. 過渡方式：完成當前進行中的批次（BATCH-20261209-2044）後：
   - 對於已合併的任務：直接記錄為完成
   - 對於衝突任務：退回該 swe 在其自身 worktree 中合併 main 並解決衝突後，再推送更新 PR
   - 未開始任務：若對應的 swe 分支存在則直接按新流程創建 PR；否則請 lead 重新派工
   - 建立 docs/coordination/.pump/hold-batch 旗標暫停新批次創建

5. 時程：pr/pr-auto-merge 合入 main 後即開始實作 PR-PER-TASK 流程，共享其審查基礎設施（pr_policy.py、pr_merge.py）。

**補充（lead 決定）：** 已派出 swe 實作 PR 检查工作流：handoff/PR-PER-TASK-swe-pr-check.md。

**積存合併單轉換流程（依 coordinator 補充 PR-PER-TASK）:**
1. 為每個存在的 handoff/<TaskID>-merge-platform.md 創建對應的 PR
2. PR 標題：[TaskID] <Task Description>
3. PR 描述：包含原始合併單內容及基於該提交的變更摘要
4. 基礎分支：main
5. 頭부분支：對應的 swe 分支（必須存在，否則請 lead 重新派工）
6. 觸發標準 PR 流程（CI + review → 合併）

**新流程上線驗收條件（依 coordinator 補充 PR-PER-TASK）:**
1. PR-PER-TASK 流程運行 24 小時內成功處理至少 3 個任務
2. 所有處理的任務 CI 必須綠色且 review 必須通過
3. 沒有因平台錯誤導致的 PR 失敗（所有失敗必須是實際代碼或政策問題）
4. 上線後觀察：主分支 main 在合併後應無需因衝突回滾（衝突應在 PR 階段由 swe 解決）
5. 平台腳本（如 ommd-watch-monitor.sh）正確反映新流程狀態

**排序資訊：** 高優先，pr/pr-auto-merge 合入 main 後即可開始實作。

**coordinator 裁決（2026-12-10，PR-PER-TASK 審查修正）：**
- merge-guard 改在合併前檢查（不做 .github/workflows/pr-check.yml），理由：①規則與單元測試留在本機 Python（scripts/py/task_guard.py），沒有 runner 也能驗，不必動 user-merge 敏感路徑 .github/workflows（要 actionlint、使用者合併）；②pr_merge.py 在 review／分級／CI 之前執行 task_guard，FAIL 就寫 verify-fail（實作缺陷）、加 label `merge-fail`（與 review／CI 的 `review-fail` 分開），PR 不會被合併，效果等同 PR 前檢查；③PASS 依 head＋PR 說明 crc 快取，說明補上「**大量刪除：**」後自動重驗。決策 2 的 workflow 寫法作廢。
- 積存合併單轉換第 3 點改為：PR 說明只放腳本產生的摘要（Task ID、分支、worktree、原合併單路徑、backlog 描述、commit 清單、diff --stat），不搬舊單全文、不沿用舊單的「**大量刪除：**」「**純文件：**」豁免；標題取 backlog 的任務描述。淨只有刪除或 task_guard FAIL 的單判「待裁決」，彙整到 handoff/MIGRATE-<日期>-lead.md 交 lead；backlog 已 Done 的不轉；有進行中批次時拒絕 --apply。
- task 與出版線修正分支（fix）分級一律白名單：只有 oh-my-moda/crates/**、Cargo.toml、Cargo.lock、oh-my-moda/docs/**（不含 next.md、changelog.md）自動合併，其他 user-merge；fix 另加 merge-guard 規則 4（不改 .github/、scripts/，非新增檔單檔 ≤300 行）。
