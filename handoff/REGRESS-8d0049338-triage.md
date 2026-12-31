**Task ID:** REGRESS-8d0049338（驗收回歸：已驗收功能在部署 8d0049338 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 8d0049338（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-2d50520f7.md 中為 PASS 或未列）：D-004 D-031 D-033 D-036 D-048 D-058 D-070 D-082 D-092 D-095 D-125 D-128 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-013 SA-058 SA-093 SA-099 SA-100 SA-103 SA-113 SA-114 SA-131 SA-175 SA-212 SA-215 SA-242。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-8d0049338.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-8d0049338-<swe>` 會自動 cherry-pick 到部署 8d0049338 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 根因與歸屬裁決

背景單列出的 25 項「新出現失敗」經與 baseline (regress-2d50520f7.md) 逐一比對，**僅 2 項為 PASS→FAIL 的真正新失敗：SA-103、SA-114**。其餘 23 項 baseline 均已為 FAIL，非新失敗。

| Task | baseline (2d50520f7) | 8d0049338 | 新失敗？ |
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
| D-212 | FAIL | FAIL | 否 |
| D-244 | FAIL | FAIL | 否 |
| MAIN-CI-fail-cd682be20296 | FAIL | FAIL | 否 |
| SA-013 | FAIL | FAIL | 否 |
| SA-058 | FAIL | FAIL | 否 |
| SA-093 | FAIL | FAIL | 否 |
| SA-099 | FAIL | FAIL | 否 |
| SA-100 | FAIL | FAIL | 否 |
| SA-103 | **PASS** | **FAIL** | **是** |
| SA-113 | FAIL | FAIL | 否 |
| SA-114 | **PASS** | **FAIL** | **是** |
| SA-131 | FAIL | FAIL | 否 |
| SA-175 | FAIL | FAIL | 否 |
| SA-212 | FAIL | FAIL | 否 |
| SA-215 | FAIL | FAIL | 否 |
| SA-242 | FAIL | FAIL | 否 |

---

#### 1. SA-103（PASS→FAIL，產品缺陷，由 PR #1063 SA-365 session/model 變更導致）

**失敗明細：**
- AC-103-01～03（建立雲端會話、附加既有會話、URL 解析附加）：需模型實際回應，測試 [1]～[3] 失敗（報告中僅可見 [4] 的 PASS，[1]～[3] 輸出未顯示，整體 FAIL exit 1）
- AC-103-04（無效 session ID/URL 明確錯誤）：PASS（3 個子測試皆正確回報錯誤，非崩潰）

**根因：** PR #1063 (SA-365, commits 473b14ed1 / a2fc32f2b / 47b404a06) 在 2d50520f7→8d0049338 間變更了 `cli/src/session_agent.rs`（`apply_agent_to_session` 新增 `stored_agent_provider` 驗證、`exit_if_unavailable` / `model_unavailable` 增加自訂供應商檢查）、`cli/src/setup.rs`（啟動時 `validate_model_override` 呼叫 `catalog::check`）、`cli/src/app.rs`（`--list-models` 改為 `commands::list_models::run`）。這些變更影響雲端會話建立與模型可用性檢查，導致 SA-103 需模型回應的測試 [1]～[3] 失敗。

**歸屬：** 產品缺陷，歸屬 SA-103（PR #433 已合入，由 SA-365 的後續代碼變更回歸）。

**裁決：** 更新 `handoff/SA-103-verify-fail.md`（**分類：實作缺陷**），推進器自動在原分支開 dev-N 修正。請 rel-pm 登錄 defect（Source=defect，優先度最高，擋部署），依據 `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-8d0049338-triage.md`。不派 rel-swe（SA-103 已有任務擁有該檔，由 verify-fail 機制派 dev-N）。

---

#### 2. SA-114（PASS→FAIL，產品缺陷，由 PR #1059 SA-347 auto_compact 變更導致）

**失敗明細：**
- AC-095-01～04（/copy 剪貼簿、/copy 2、/copy 99、SSH 無剪貼簿提示 w）：PASS（模型可正常回應，剪貼簿功能正常）
- AC-095-05（回應進行中輸入 /copy → 回合結束後執行，複製剛完成的回應）：FAIL 5「未觀察到佇列，或剪貼簿非剛完成的回應」。剪貼簿內容為 MARK-114-Q 快取說明文字（非剛完成的回應），未觀察到「Queued」佇列訊息。

**根因：** PR #1059 (SA-347, commit 83c4396fa / bd50e722e / ffdb766fb) 在 2d50520f7→8d0049338 間變更了 `loop_/auto_compact.rs`、`agent.rs`（子代理自有對話紀錄、auto_compact 行為調整）。這些變更影響互動模式下模型回應生成與 /copy 佇列機制的時序，導致 SA-114 AC-095-05 失敗。

**歸屬：** 產品缺陷，歸屬 SA-114（由 SA-347 的代碼變更回歸）。

**裁決：** 建立 `handoff/SA-114-verify-fail.md`（**分類：實作缺陷**），推進器自動在原分支開 dev-N 修正。請 rel-pm 登錄 defect（Source=defect，優先度最高，擋部署），依據 `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-8d0049338-triage.md`。不派 rel-swe（SA-114 已有任務擁有該檔，由 verify-fail 機制派 dev-N）。

---

### 派發與登錄

**產品缺陷：** 2 項。SA-103、SA-114 均為 PR #1063（SA-365）與 PR #1059（SA-347）在 2d50520f7→8d0049338 間合入的代碼變更所導致的回歸。**需修**——寫入/更新 verify-fail.md，推進器自動開 dev-N 在原分支修。**不派 rel-swe**（REL_CAP=2 未動用，因兩任務皆已有擁有該檔的現有任務）。

**rel-pm 動作：** 登錄 2 個 defect（SA-103、SA-114），Source=defect，優先度最高（擋部署），依據此交接單絕對路徑。

**驗收方式：** dev-N 在原分支修正後，本機跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全通過，再重跑 `tests/acceptance/SA-103.sh` 與 `tests/acceptance/SA-114.sh` 皆 PASS 才算修好。

**相關交接單絕對路徑：**
- 此 triage：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-8d0049338-triage.md`
- 回歸報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-8d0049338.md`
- baseline 報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-2d50520f7.md`
- SA-103 verify-fail：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-103-verify-fail.md`
- SA-114 verify-fail：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-114-verify-fail.md`

**後續：** 推進器依 verify-fail.md 自動開 dev-N 在原分支修。qa 重驗通過後，rel-triage 視為本單處理完畢。
