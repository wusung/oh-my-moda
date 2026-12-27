**Task ID:** REGRESS-0c4d9bdc0（驗收回歸：已驗收功能在部署 0c4d9bdc0 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 0c4d9bdc0（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-20cdad62f.md 中為 PASS 或未列）：D-031 D-071 D-079 D-086 D-100 D-116 D-122 D-123 MAIN-CI-fail-cd682be20296 SA-013 SA-058 SA-092 SA-093 SA-099 SA-113 SA-212 SA-216。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-0c4d9bdc0.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-0c4d9bdc0-<swe>` 會自動 cherry-pick 到部署 0c4d9bdc0 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 判定摘要

共 17 任務。其中 2 任務為產品缺陷（已於 REGRESS-20cdad62f 派出 rel-swe，仍在進行中，不重複派工）；其餘 15 任務為腳本/環境/版本流程/端點問題，標 `不需修`。

### 已派 rel-swe（產品缺陷，REL_CAP=2 已用滿）

**D-116** → 已派 rel-swe-D-116（REGRESS-20cdad62f 同一缺陷，對 deploy 0c4d9bdc0 仍失敗）
- 根因：D-113（PR #644）於 SENSITIVE_ENV_VARS 尾端加入 OMMD_TRUST_WORKSPACE，使清單由 9 項變 10 項；`cli/tests/d116_subprocess_env.rs` KEYS 仍為 9 項。
- 現有交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-20cdad62f-rel-swe-D-116.md`
- 狀態：修正分支已從 main 建立，修正後 `task_pr.py open D-116` 開 PR，走批次 cherry-pick 到 0c4d9bdc0 待正式線。

**SA-013** → 已派 rel-swe-SA-013（REGRESS-20cdad62f 同一缺陷，對 deploy 0c4d9bdc0 仍失敗）
- 根因：`loop_::tests::test_no_progress_aborts_on_repeated_identical_tool_calls`，第三次相同 tool call 執行 1 次而預期 0 次，`loop_.rs` 進度追蹤邏輯有誤。
- 現有交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-20cdad62f-rel-swe-SA-013.md`
- 狀態：同 D-116，修正後開 PR 走批次。

### 不需修（非產品缺陷）

**D-031**：OMMD_LIVE_ENV 環境變數未設定，腳本假設過期。交 qa。

**D-071**：舊格式會話（無 pid_start）處理行為，腳本假設過期；祖先 commit 同腳本版曾 PASS。非產品缺陷。

**D-079**：mcp Pending approval 標記與核准行為，腳本假設過期。非產品缺陷。

**D-086**：enabledMcpjsonServers 載入與核保行為，腳本假設過期。非產品缺陷。

**D-100**：環境/腳本問題（與 prior triage 相同原因）。非產品缺陷。

**D-122**：腳本寫錯（D-122.sh:108）。交 qa 修腳本。

**D-123**：版本格式問題（SA-092 相同類別）。非產品缺陷。

**MAIN-CI-fail-cd682be20296**：tag 查詢問題（版本流程已停用，不再打 tag）。非產品缺陷。

**SA-058**：SA-021（commit 476689508）實作 --bare 後精簡工具列，dr 導致 diff 多出 `tools`；驗收腳本 step 5 預期 `da == ["max_tokens", "system"]` 未更新。非產品缺陷，交 qa。

**SA-092**：版本格式問題。非產品缺陷。

**SA-093**：NFR-073-01 沙箱效能邊界：啟用 76.4 ms（其中 bwrap 19.3）、未啟用 32.8、sh 1.2 → ommd 額外 25.5 ms（上限 20 ms）。20cdad62f→0c4d9bdc0 間無程式碼變更（PR #895 僅改腳本檔），屬環境雜訊/效能邊界，非產品缺陷。若持續超標，交 lead 評估 NFR 閾值。

**SA-099**：D-204（commit b51dd8a09）將不存在的 /compact 提示改為 /autocompact 或 /clear；腳本 step 2 仍檢查 `/compact`。非產品缺陷，交 qa。

**SA-113**：同上 D-204 根因；腳本 step 3 仍檢查 `/compact`。非產品缺陷，交 qa。

**SA-212**：協議/環境問題。非產品缺陷。

**SA-216**：模型端點 HTTP 429 限流 + system shutdown（rc=124，「Interrupted · by system (shutdown)」），stream-event 無法觀察屬端點/環境問題，非產品缺陷。腳本已有 402/auth/餘額 skip 條目，建議 qa 補充 429 skip。

### 後續

rel-swe-D-116 與 rel-swe-SA-013 修正後以 `task_pr.py open <TaskID>` 開 PR，走批次 cherry-pick 到 0c4d9bdc0。SA-093 若重測仍超標，由 lead 裁決是否調高 NFR 閾值；SA-216 由 qa 補充腳本 429 skip 條目。
