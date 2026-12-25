**Task ID:** REGRESS-e2786c91f（驗收回歸：已驗收功能在部署 e2786c91f 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 e2786c91f（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-96faae3ba.md 中為 PASS 或未列）：D-079 D-086 D-096 D-122 D-123 D-125 D-137 D-144 D-160 D-180 MAIN-CI-fail-cd682be20296 SA-013 SA-065 SA-092 SA-133 SA-153 SA-180 SA-197 SA-212 SA-242。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-e2786c91f.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-e2786c91f-<swe>` 會自動 cherry-pick 到部署 e2786c91f 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 裁決（rel-triage）

**派工：** 產品回歸（與 96faae3ba 相比轉為 FAIL：D-125、D-144、D-160、D-180、SA-133、SA-153、SA-180、SA-197）→ 派 `rel-swe-20262455`。交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e2786c91f-rel-swe-20262455.md`；worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-e2786c91f-rel-swe-20262455`（分支 `REGRESS-e2786c91f-rel-swe-20262455`，由 main 0f4bab32c 開）；tab `rel-swe-20262455`（`wD:t3A6`）已派。

### 證據

- 96faae3ba→e2786c91f 產品變更（`oh-my-moda/crates`，23 檔）：PR #806（`b648f4889`、`e21f36f21`，D-180 auto 模式 7e／7f 詢問）、D-283（`7f7edef09`，互動答案只取可見字元）、D-286（`cb5f61443`）、測試（`0d17a7af1`）。
- 互動詢問類失敗（D-125 的 `詢問=False`、D-144 H1／I／J、D-160 的 Bash 未詢問、SA-153 的 `提示 0 次`、SA-197 的 cwd 外路徑未詢問、D-180 TIMEOUT）指向詢問路徑。
- 可疑點（未驗證，由 swe 確認）：
  - `oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate/prompt.rs` `ask_line` 回傳值由 `text.len()` 改為 `line.len()`，答案先經 `strip_sequences`。
  - `oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate/answer.rs` 把 `ESC`＋可列印位元組整段刪除，可能吞掉單獨 Esc 後的答案字元。
  - PR #806 的 `AutoAsk` 分支與 `is_switch_tool` 略過分類器（`tool_permission.rs`、`tool_call.rs`）。
- 報告 header 記錄執行檔中途由 ge2786c91f 換為 gf47912d12；本輪使用開始時固定副本。

### 歸屬分類

| 類別 | 任務 | 結論 |
|---|---|---|
| 產品回歸 | D-125 D-144 D-160 D-180 SA-153 SA-197 | 派 rel-swe-20262455 |
| 待確認（未驗證） | SA-133（分類器回應「無法解析」）、SA-180（報告無 FAIL 行，只有 3 FAIL 計數） | 列入同一張交接單的範圍，由 swe 判定是否同根因；不同根因則另開 |
| 腳本（版本閘／格式／協議，a72 與 d34e3b2a8 已裁決） | D-079 D-086 D-096 D-122 D-123 D-137 SA-013 SA-092 SA-212 SA-242 | 腳本問題，交 qa（清單見 `REGRESS-d34e3b2a8-triage.md`、`REGRESS-a72de298b-triage.md`） |
| 腳本（依 tag 查 CI） | MAIN-CI-fail-cd682be20296 | 腳本問題，交 qa |
| 偶發 | SA-065 | 96faae3ba 裁決時重跑全 PASS（見 `REGRESS-96faae3ba-triage.md`）；本輪 FAIL 仍無對應 FAIL 行。交 qa 確認 |

### 阻擋

- qa 分頁仍無法接單（`wD:p3AS` blocked on D-124）。腳本修正清單待 qa 可接單時再派。
- 本輪 swe 結果待回寫：根因 commit、PR 號、cargo test 輸出摘要。
