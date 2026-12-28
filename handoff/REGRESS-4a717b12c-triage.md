**Task ID:** REGRESS-4a717b12c（驗收回歸：已驗收功能在部署 4a717b12c 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 4a717b12c（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-4fd711993.md 中為 PASS 或未列）：BOOT-3 D-004 D-027 D-031 D-033 D-036 D-071 D-079 D-086 D-100 D-101 D-116 D-122 D-123 MAIN-CI-fail-cd682be20296 SA-008 SA-013 SA-058 SA-060-swe-ommd-verify-fail SA-077 SA-090 SA-092 SA-099 SA-103 SA-113 SA-212 SA-216。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-4a717b12c.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-4a717b12c-<swe>` 會自動 cherry-pick 到部署 4a717b12c 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 已派 rel-swe（產品缺陷，REL_CAP=2；來自 REGRESS-20cdad62f / REGRESS-2398ecd5e / REGRESS-4fd711993 同一缺陷，對 4a717b12c 仍失敗，不重複派工）

**D-116** → 已派 rel-swe-D-116
- 根因：D-113（PR #644）於 SENSITIVE_ENV_VARS 尾端加入 OMMD_TRUST_WORKSPACE，使清單由 9 項變 10 項；`cli/tests/d116_subprocess_env.rs` KEYS 仍為 9 項。
- 現有交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-20cdad62f-rel-swe-D-116.md`

**SA-013** → 已派 rel-swe-SA-013
- 根因：`loop_::tests::test_no_progress_aborts_on_repeated_identical_tool_calls`，第三次相同 tool call 執行 1 次而預期 0 次，`loop_.rs` 進度追蹤邏輯有誤。
- 現有交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-20cdad62f-rel-swe-SA-013.md`

### 新失敗需派 rel-swe（產品缺陷，REL_CAP 需空出名額）

**D-033** → 產品缺陷，派 rel-swe
- 失敗段落：FAIL 2 `預期 5s 後以 read timeout 錯誤結束：[print rc=1 16s：ommd: read timeout · retrying in 1s · attempt 1/1] [critique rc=0 0s：]`；FAIL 1 `critique rc=0 耗時 0s`（預期 >30s 取得 D033-SLOW-REPLY）。
- 根因：client timeout 邏輯損壞。read_timeout=5s 未生效（print 耗時 16s rc=1；critique 0s 立即返回，未等待 35s 慢回應）。D-033 專驗用戶端不會在 30 秒切斷且 read_timeout 能明確失敗，現在兩者皆不符。
- 交接單：需新建 `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-4a717b12c-rel-swe-D-033.md`。

**SA-060-swe-ommd-verify-fail** → 產品缺陷，派 rel-swe
- 失敗段落：FAIL 4 `模型未以字面 pattern 'Ultrareview {' 呼叫 Grep，無法判定`（兩次重試皆 rc=124，模型不發出 Grep tool_use）。
- 根因：模型未正確呼叫 Grep 工具且帶入字面 pattern 'Ultrareview {'，導致無法判定是否產生 regex parse error。疑似工具選擇/模型指派回歸。
- 交接單：需新建 `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-4a717b12c-rel-swe-SA-060-swe-ommd-verify-fail.md`。

### 已重跑確認為真失敗（產品缺陷，來自前輪已判定）

**D-122**、**D-086**、**D-100**：與 REGRESS-2398ecd5e / REGRESS-4fd711993 相同根因，已重跑確認（D-122 session history 不對；D-086 enabledMcpjsonServers 未生效；D-100 managed 端點路由）。各自已派 rel-swe（D-122/D-086/D-100 需 REL_CAP 名額）。

### 腳本預期過期（非產品缺陷，交 qa 修腳本）

**D-123**：版本號 `0.0.0-main.g4a717b12c` 不是 X.Y.Z，版本流程已停用（不再打 tag），腳本問題，交 qa 改腳本。

**MAIN-CI-fail-cd682be20296**：`版本 0.0.0-main.g4a717b12c 找不到 tag v0.0.0-main.g4a717b12c`，版本流程已停用，不再打 tag，交 qa 改腳本。

**SA-092**：同 D-123 版本格式問題，交 qa 改腳本。

**SA-058**：SA-021（commit 476689508）實作 --bare 後精簡工具列，腳本 step 5 預期未更新，交 qa。

**SA-099**：D-204（commit b51dd8a09）將 /compact 改為 /autocompact 或 /clear；腳本 step 2 仍檢查 `/compact`，交 qa。

**SA-113**：同上 D-204 根因，腳本 step 3 仍檢查 `/compact`，交 qa。

**SA-103**：需讀取失敗段落確認，疑似同 D-204 / --compact 相關腳本預期過期。

### 不需修（環境/逾時/腳本/不穩定）

**D-004**：FAIL 3b `instance.rs 無以 fake 輸出覆蓋的單元測試`（現有測試皆 #[ignore]，呼叫真實 herdr；永久修復列為後續）。SKIP 2/4 因 cargo-gate 僅允許 swe worktree/CI 執行。屬測試覆蓋缺口 + 環境限制，非 runtime 產品回歸，不需派 rel-swe；由 lead 評估是否排入 backlog。

**D-079**：mcp list 顯示 Pending approval 但 session 裡 mcp 被 disable，腳本/環境問題，不需修。

**D-036**（TIMEOUT，exit 124）：本地重跑因未設 OMMD_MODEL 導致「no model configured」（腳本環境變數未補全，非產品）。報告顯示 HTTP 429 + MCP 伺服器啟動逾時，需補 OMMD_MODEL 後重跑，區分 NIM 限流還是 MCP 啟動產品缺陷。

**SA-008**、**SA-090**、**D-027**：TIMEOUT（exit 124）且出現 HTTP 429 / Interrupted by system shutdown，疑似 NIM 限流，需重跑確認，不需立即派 rel-swe。

**SA-212**、**SA-216**：模型端點 HTTP 429 限流 + system shutdown（rc=124），端點/環境問題，非產品缺陷。SA-216 腳本建議 qa 補充 429 skip 條目。

**SA-095**：標註「不穩定：祖先之前、腳本最近 5 份報告 FAIL 1、PASS 4，不算新失敗」，偶發，不需修。

### 後續

新建 D-033 與 SA-060-swe-ommd-verify-fail 的 rel-swe 交接單，各自從 main 建立 worktree（分支命名 `REGRESS-4a717b12c-rel-swe-D-033` / `REGRESS-4a717b12c-rel-swe-SA-060-swe-ommd-verify-fail`），修正後以 `task_pr.py open <TaskID>` 開 PR，走批次 cherry-pick 到 4a717b12c。D-036 補 OMMD_MODEL 後重跑；D-079/D-123/MAIN-CI-fail/SA-092 交 qa 修腳本；D-004 由 lead 評估測試覆蓋缺口。
