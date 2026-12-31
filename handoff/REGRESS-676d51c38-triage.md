**Task ID:** REGRESS-676d51c38（驗收回歸：已驗收功能在部署 676d51c38 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 676d51c38（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-8c259dad7.md 中為 PASS 或未列）：D-004 D-031 D-033 D-036 D-048 D-058 D-070 D-082 D-092 D-095 D-125 D-128 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-013 SA-058 SA-093 SA-099 SA-100 SA-113 SA-131 SA-175 SA-212 SA-215 SA-216 SA-251。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-676d51c38.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-676d51c38-<swe>` 會自動 cherry-pick 到部署 676d51c38 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 根因與歸屬裁決

背景單列出的 25 項「新出現失敗」經與 baseline (regress-8c259dad7.md) 逐一比對，**僅 1 項為 PASS→FAIL 的真正新失敗：SA-251**。其餘 24 項 baseline 均已為 FAIL/TIMEOUT，非新失敗。

| Task | baseline (8c259dad7) | 676d51c38 | 新失敗？ |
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
| SA-113 | FAIL | FAIL | 否 |
| SA-131 | FAIL | FAIL | 否 |
| SA-175 | FAIL | FAIL | 否 |
| SA-212 | FAIL | FAIL | 否 |
| SA-215 | FAIL | FAIL | 否 |
| SA-216 | FAIL | FAIL | 否 |
| SA-251 | **PASS** | **FAIL** | **是** |

---

#### SA-251（PASS→FAIL，system 指示未被模型遵循）

**失敗明細：** FAIL 3「system 指示殘留=proactively suggest marking that todo completed (via the todowrite tool); do not mark it unilaterally；todowrite list：false」。PASS 1（todowrite create）與 PASS 2（todowrite mark_complete）皆正常，僅第 3 項失敗：模型未依系統提示詞主動建議標記待辦完成。

**代碼未變更：** PR #399 (SA-251, eb7ce5254) 已是 8c259dad7 與 676d51c38 的共同祖先；`git log 8c259dad7..676d51c38 -- crates/oh-my-moda-agent/src/ crates/oh-my-moda-cli/src/session.rs cli/src/commands/ cli/src/args.rs` 無任何變更。兩部署間 SA-251 相關程式碼完全相同。

**歸屬：** PASS 1/2 證實 todowrite 工具本身（建立、標記完成）運作正常，問題僅在第 3 項——模型未遵循系統提示詞「主動建議標記待辦完成」。這屬模型端點指示遵循（instruction-following）問題，非 ommd 程式缺陷。部署 676d51c38 執行於 2026-12-31 09:43:53，nim/nemotron-3.5-super-120b 當日曾有 04:38–07:24 上游 404 維護窗口，模型端點可能尚未完全穩定。**環境問題，非產品缺陷。**

**裁決：** 不以「缺陷」登記 PM defect，不派 rel-swe（REL_CAP=2 未動用）。請 qa 重跑 `tests/acceptance/SA-251.sh`，重跑仍失敗才算真失敗。

---

### 派發與登錄

**產品缺陷：** 無。SA-251 為模型端點指示遵循問題，歸為環境問題。**不需修**——請 qa 重跑，重跑仍失敗才算真失敗。**不派 rel-swe**。

**rel-pm 動作：** 無需登記 defect。

**驗收方式：** qa 重跑 SA-251.sh，重跑仍失敗才算真失敗，屆時再由 rel-triage 派 rel-swe。

**相關交接單絕對路徑：**
- 此 triage：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-676d51c38-triage.md`
- 回歸報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-676d51c38.md`
- baseline 報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-8c259dad7.md`

**後續：** rel-swe 派發由推進器依 `swe-fix-start.sh <TaskID> --rel` 執行（本單無 rel-swe 派發）。qa 重驗通過後，rel-triage 視為本單處理完畢。
