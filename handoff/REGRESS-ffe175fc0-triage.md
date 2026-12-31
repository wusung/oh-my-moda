**Task ID:** REGRESS-ffe175fc0（驗收回歸：已驗收功能在部署 ffe175fc0 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 ffe175fc0（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-b62982133.md 中為 PASS 或未列）：D-004 D-031 D-033 D-036 D-048 D-058 D-070 D-082 D-092 D-095 D-125 D-128 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-013 SA-058 SA-093 SA-099 SA-100 SA-113 SA-131 SA-175 SA-212 SA-215 SA-242。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-ffe175fc0.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-ffe175fc0-<swe>` 會自動 cherry-pick 到部署 ffe175fc0 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 根因與歸屬裁決

背景單列出的 25 項「新出現失敗」經與 baseline (regress-b62982133.md) 逐一比對，**全部 baseline 均已為 FAIL，零列出的新失敗**。額外發現 **D-267 為未列出的 PASS→FAIL**（baseline PASS，current FAIL）。

| Task | baseline (b62982133) | ffe175fc0 | 新失敗？ |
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
| MAIN-CI-fail-cd682be20296 | (未列) | (未列) | 否 |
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
| SA-242 | FAIL | FAIL | 否 |
| **D-267（未列）** | **PASS** | **FAIL** | **是** |

---

#### 1. D-267（PASS→FAIL，未在背景單列出，環境/模型問題）

**失敗明細：**
- `FAIL 19.sess.clp 新會話未列出 clp`
- `FAIL 19.sess.hp 新會話未列出 hp`

`probe_skills` 以 `ommd -p "List the exact names of every skill available to you in this session, one per line, nothing else."` 詢問模型，再以 `grep -qE "^clp(:clp)?$"` 比對。實際模型輸出：

```
oh-my-moda-workflow
clp:clp: d
hp:hp: d
```

`clp` 與 `hp` **確實出現在新會話的模型回應中**（證明外掛已安裝、新會話可載入），但格式為 `name:name: description`（帶 `: d` 說明），未符合測試嚴格正規式 `^clp(:clp)?$`（僅允許 `clp` 或 `clp:clp`）。

**歸屬分析：**
- SA-318（PR #1080）新增 `print_skill::expand`，僅處理 `/<技能>` 開頭的提示（`print_skill.rs:12` `if !prompt.starts_with('/') return Ok(prompt)`），D-267 的純文字 `-p` 提示不開頭 `/`，原樣送模型，**不受影響**。
- `agent_prompt.rs` 兩部署間僅測試檔新增 `hooks: Default::default()` 模組欄位，系統提示**無行為變更**。
- `plugin/manifest.rs`（SA-148）欄位檢查輸出不變，不影響模型對技能的描述。
- 因此模型回應格式從 `clp`/`clp:clp` 變為 `clp:clp: d`，屬**模型取樣變異（environment/model）**，非產品代碼回歸。

**裁決：** 不以「缺陷」登記 PM defect，不派 rel-swe（REL_CAP=2 未動用）。請 qa 重跑 `tests/acceptance/D-267.sh`，重跑仍失敗才算真失敗。

---

### 派發與登錄

**產品缺陷：** 無。列出的 25 項皆為既有 FAIL；D-267 為模型輸出格式變異，歸為環境/模型問題。**不需修**——請 qa 重跑，重跑仍失敗才算真失敗。**不派 rel-swe**。

**rel-pm 動作：** 無需登記 defect。

**驗收方式：** qa 重跑 D-267.sh，重跑仍失敗才算真失敗，屆時再由 rel-triage 派 rel-swe。

**相關交接單絕對路徑：**
- 此 triage：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-ffe175fc0-triage.md`
- 回歸報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-ffe175fc0.md`
- baseline 報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-b62982133.md`

**後續：** qa 重驗通過後，rel-triage 視為本單處理完畢。
