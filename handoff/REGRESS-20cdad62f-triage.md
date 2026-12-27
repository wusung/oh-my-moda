**Task ID:** REGRESS-20cdad62f（驗收回歸：已驗收功能在部署 20cdad62f 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 20cdad62f（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-bdb058347.md 中為 PASS 或未列）：D-031 D-071 D-079 D-086 D-100 D-116 D-122 D-123 MAIN-CI-fail-cd682be20296 SA-013 SA-058 SA-092 SA-099 SA-113 SA-212。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-20cdad62f.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-20cdad62f-<swe>` 會自動 cherry-pick 到部署 20cdad62f 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 判定摘要

共 14 任務。其中 2 任務為產品缺陷，派 rel-swe（REL_CAP=2 額度）；其餘 12 任務為腳本/環境/版本流程問題，標 `不需修`，交 qa 修腳本或由版本流程處理。

### 派 rel-swe（產品缺陷）

**D-116** → 派 rel-swe-D-116
- 根因：D-113（PR #644）於 SENSITIVE_ENV_VARS 尾端加入 OMMD_TRUST_WORKSPACE，使清單由 9 項變 10 項；`cli/tests/d116_subprocess_env.rs` 的 KEYS 清單仍為 9 項，要求與產品清單完全相等，合併後測試必失敗。D-116 自 66aa1e4f3（12-26）起每輪都失敗。
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-20cdad62f-rel-swe-D-116.md`
- 預計驗證：cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 通過；task_pr.py open D-116 開 PR；CI 綠。

**SA-013** → 派 rel-swe-SA-013
- 根因：`loop_::tests::test_no_progress_aborts_on_repeated_identical_tool_calls` 失敗，第三次相同 tool call 執行了 1 次而預期 0 次，loop_.rs 進度追蹤邏輯有誤。
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-20cdad62f-rel-swe-SA-013.md`
- 預計驗證：cargo check 與 cargo test 通過；task_pr.py open SA-013 開 PR；CI 綠。

### 不需修（非產品缺陷）

**D-031**：OMMD_LIVE_ENV 環境變數未設定，腳本假設過期；非 ommd 程式碼缺陷。交 qa 檢查腳本環境變數設定。

**D-071**：舊格式會話（無 pid_start）處理行為，腳本假設過期；祖先 commit 同腳本版曾 PASS。非產品缺陷。

**D-079**：mcp Pending approval 標記與核准行為，腳本假設過期；非產品缺陷。

**D-086**：enabledMcpjsonServers 載入與核保行為，腳本假設過期；非產品缺陷。

**D-100**：環境/腳本問題（與 prior triage 相同原因）。非產品缺陷。

**D-122**：腳本寫錯（D-122.sh:108）。非產品缺陷，交 qa 修腳本。

**D-123**：版本格式問題（SA-092 相同類別）。非產品缺陷。

**MAIN-CI-fail-cd682be20296**：tag 查詢問題（版本流程已停用，不再打 tag）。非產品缺陷。

**SA-092**：版本格式問題。非產品缺陷。

**SA-212**：協議/環境問題。非產品缺陷。

**SA-058**：SA-021（commit 476689508）實作 --bare 裸模式後，--bare 會精簡工具列（僅保留 Bash/Edit/Read），導致 `--bare --max-tokens 77` 與 base 比對時 diff 多出 `tools`。驗收腳本 step 5 預期 `da == ["max_tokens", "system"]` 未更新。非產品缺陷，交 qa 修腳本預期 diff。

**SA-099**：D-204（commit b51dd8a09）將不存在的 /compact 提示改為 /autocompact 或 /clear。SA-099 step 2 仍檢查建議區是否含 /compact，產品輸出已改為 /autocompact。非產品缺陷，交 qa 修腳本。

**SA-113**：同上 D-204 根因。SA-113 step 3 仍檢查 `/autocompact 0` 輸出是否含 /compact，產品輸出已改為 /autocompact 與 /clear。非產品缺陷，交 qa 修腳本。

### 後續

rel-swe-D-116 與 rel-swe-SA-013 各自從 main 建立 worktree（分支命名 `REGRESS-20cdad62f-rel-swe-D-116` / `REGRESS-20cdad62f-rel-swe-SA-013`），修正後以 `task_pr.py open <TaskID>` 開 PR，走批次合入。SA-058／SA-099／SA-113 之腳本修正交 qa，下次驗收時重寫。
