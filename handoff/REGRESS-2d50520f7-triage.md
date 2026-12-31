**Task ID:** REGRESS-2d50520f7（驗收回歸：已驗收功能在部署 2d50520f7 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 2d50520f7（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-676d51c38.md 中為 PASS 或未列）：D-004 D-031 D-033 D-036 D-048 D-058 D-070 D-082 D-092 D-095 D-125 D-128 D-137 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-013 SA-058 SA-093 SA-099 SA-100 SA-113 SA-131 SA-175 SA-212 SA-215 SA-242。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-2d50520f7.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-2d50520f7-<swe>` 會自動 cherry-pick 到部署 2d50520f7 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 根因與歸屬裁決

背景單列出的 25 項「新出現失敗」經與 baseline (regress-676d51c38.md) 逐一比對，**僅 2 項為 PASS→FAIL 的真正新失敗：D-137、SA-242**。SA-251 由 FAIL→PASS（已修正，非新失敗）。其餘 22 項 baseline 均已為 FAIL，非新失敗。

| Task | baseline (676d51c38) | 2d50520f7 | 新失敗？ |
|------|---------------------|-----------|----------|
| D-004 | FAIL | FAIL | 否 |
| D-031 | FAIL | FAIL | 否 |
| D-033 | FAIL | FAIL | 否 |
| D-036 | FAIL | FAIL | 否 |
| D-048 | FAIL | FAIL | 否 |
| D-058 | FAIL | FAIL | 否 |
| D-070 | FAIL | FAIL | 否 |
| D-082 | FAIL | FAIL | 否 |
| D-092 | FAIL | FAIL | 否 |
| D-095 | FAIL | FAIL | 否 |
| D-125 | FAIL | FAIL | 否 |
| D-128 | FAIL | FAIL | 否 |
| D-137 | **PASS** | **FAIL** | **是** |
| D-212 | FAIL | FAIL | 否 |
| D-244 | FAIL | FAIL | 否 |
| MAIN-CI-fail-cd682be20296 | FAIL | FAIL | 否 |
| SA-013 | FAIL | FAIL | 否 |
| SA-058 | FAIL | FAIL | 否 |
| SA-093 | FAIL | FAIL | 否 |
| SA-099 | FAIL | FAIL | 否 |
| SA-100 | FAIL | FAIL | 否 |
| SA-113 | FAIL | FAIL | 否 |
| SA-131 | FAIL | FAIL | 否 |
| SA-175 | FAIL | FAIL | 否 |
| SA-212 | FAIL | FAIL | 否 |
| SA-215 | FAIL | FAIL | 否 |
| SA-242 | **PASS** | **FAIL** | **是** |
| SA-251 | FAIL | **PASS** | 否（已修正）|

---

#### 1. D-137（PASS→FAIL，產品缺陷，由 PR #1057 SA-318 MCP 代碼變更導致）

**失敗明細：**
- FAIL 4-ommdyaml：ommd.yaml 拒絕、使用者層與 ~/.ommd.json 核准：已執行=False（無錯誤訊息）
- FAIL 4-ommdjson：ommd.json 拒絕、使用者層與 ~/.ommd.json 核准：已執行=False（無錯誤訊息）
- PASS 4-settings（.claude/settings.json 相同情境，有正確錯誤訊息）正常，僅 ommd.yaml/ommd.json 設定層異常。

**根因：** PR #1057 (SA-318, commit 333c52a6d / 870b748aa) 在 676d51c38→2d50520f7 間變更了 slash_commands/mcp.rs、slash_commands/registry.rs、context_command.rs、default.rs、print_local.rs。這些變更影響了 ommd.yaml/ommd.json 設定層的 MCP 伺服器拒絕與錯誤訊息產出，導致 D-137 的「專案內設定檔不得核准 .mcp.json 伺服器」驗收失敗。

**歸屬：** 產品缺陷，歸屬 D-137（PR #629 已合入，由 SA-318 的後續代碼變更回歸）。

**裁決：** 寫入 `handoff/D-137-verify-fail.md`（**分類：實作缺陷**），推進器自動在原分支開 dev-N 修正。請 rel-pm 登錄 defect（Source=defect，優先度最高，擋部署），依據 `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-2d50520f7-triage.md`。不派 rel-swe（D-137 已有任務擁有該檔，由 verify-fail 機制派 dev-N）。

---

#### 2. SA-242（PASS→FAIL，產品缺陷，由 PR #1053 D-336 系統提示與工具政策變更導致）

**失敗明細：**
- FAIL 240-5 AC-240-05：指示允許 git 操作使用 bash，但 `git init` 在 -p 未給權限時被 manual mode 擋下，錯誤：「per-call approval required，但未設定權限提示處理器」。PASS 240-1～04（read/grep/glob/write 工具政策）皆正常。

**根因：** PR #1053 (D-336, commit 213a7957e) 在 676d51c38→2d50520f7 間變更了 core_system_prompt.rs 與 tool_usage_policy（刪除待辦自動建議點、新增 P-04/P-18/P-22、重組 sections 接線至 agent.rs）。這些變更影響了權限提示與工具政策的呈現，導致 SA-242 的 AC-240-05 驗收失敗。同一輪修正已使 SA-251 由 FAIL→PASS（已修正）。

**歸屬：** 產品缺陷，歸屬 SA-242（由 D-336 的代碼變更回歸）。

**裁決：** 更新 `handoff/SA-242-verify-fail.md`（**分類：實作缺陷**），推進器自動在原分支開 dev-N 修正。請 rel-pm 登錄 defect（Source=defect，優先度最高，擋部署），依據 `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-2d50520f7-triage.md`。不派 rel-swe（SA-242 已有任務擁有該檔，由 verify-fail 機制派 dev-N）。

---

### 派發與登錄

**產品缺陷：** 2 項。D-137、SA-242 均為 PR #1057（SA-318）與 PR #1053（D-336）在 676d51c38→2d50520f7 間合入的代碼變更所導致的回歸。**需修**——寫入 verify-fail.md，推進器自動開 dev-N 在原分支修。**不派 rel-swe**（REL_CAP=2 未動用，因兩任務皆已有擁有該檔的現有任務）。

**rel-pm 動作：** 登錄 2 個 defect（D-137、SA-242），Source=defect，優先度最高（擋部署），依據此交接單絕對路徑。

**驗收方式：** dev-N 在原分支修正後，本機跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全通過，再重跑 `tests/acceptance/D-137.sh` 與 `tests/acceptance/SA-242.sh` 皆 PASS 才算修好。

**相關交接單絕對路徑：**
- 此 triage：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-2d50520f7-triage.md`
- 回歸報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-2d50520f7.md`
- baseline 報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-676d51c38.md`
- D-137 verify-fail：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-137-verify-fail.md`
- SA-242 verify-fail：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-242-verify-fail.md`

**後續：** 推進器依 verify-fail.md 自動開 dev-N 在原分支修。qa 重驗通過後，rel-triage 視為本單處理完畢。
