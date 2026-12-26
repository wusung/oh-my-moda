**Task ID:** REGRESS-00c66170a（驗收回歸：已驗收功能在部署 00c66170a 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 00c66170a（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-c840e208b.md 中為 PASS 或未列）：D-036 D-180 SA-008 SA-090。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-00c66170a.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-00c66170a-<swe>` 會自動 cherry-pick 到部署 00c66170a 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

### 判定（rel-triage，2026-12-25）
依 `/home/ubuntu/Workspace/oh-my-moda/handoff/TRIAGE-procedure.md`。報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-00c66170a.md`（FAIL 35）。本單指定 D-036、D-180、SA-008、SA-090。

| 任務 | 判定 | 歸屬 | 處置 |
|---|---|---|---|
| D-180 | **產品缺陷（已在處理，等合入）**：7e、7f 在 auto 模式無提示 | 產品 | rel-swe-20262407 已開 PR #806（`b648f4889`）。PR 目前 OPEN，未合入 main，所以 7e、7f 仍 FAIL 是預期結果。不另派。 |
| D-036 | **偶發（不需修，暫定）**：FAIL 5「回覆或 server 紀錄不符」 | 模型依賴（既有調查結論） | 見下方。 |
| SA-008 | **環境**：FAIL 1 讀不到 moda 金鑰檔（警告）；FAIL 2 rc=124 逾時 | qa（重跑） | 不改產品、不派 swe。 |
| SA-090 | **環境**：`-p` 逾時（exit 124），與 97f7a6dd2 相同簽章 | qa（重跑） | 不改產品、不派 swe。 |

**D-036 依據（報告原文）：**
- 其餘 D-036 項 1b-list、1e、2、1c、3、1d、1d-p、1d-TERM、1d-INT、1d-HUP 皆 PASS。97f7a6dd2 的 D-036 全數 PASS。
- FAIL 5 的 server 紀錄為 `RX initialize → notifications/initialized → tools/list → tools/call(echo)`，之後無 `resources/read`；run 終端輸出 `ommd: Interrupted · by system (shutdown)`。這是 run 被環境中斷，不是 ommd 內部錯誤。
- 此簽章與 37f7cf48f 的 D-036 未定論相同（「第一次 tools/call 後無後續請求」）。`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-37f7cf48f-rel-swe-20262395.md` 的 `### 續派結果` 判為「模型依賴（暫定）」，不改碼（cf69f21d4、0e9ce95d6 皆已靜態排除）。
- 因此：不改碼，不派 swe；交 qa 在低負載重跑，若再次出現「無 resources/read 且無 shutdown 中斷」才重開 D-036 定位。

**D-180 依據：** 報告 D-180 區段 FAIL 只有 `7e 進入 worktree`、`7f 移除 worktree`，與 97f7a6dd2 相同。其餘 D-180 項皆 PASS。

**SA-008、SA-090 依據：** SA-008 `MODA-ENV WARN 讀不到 moda 金鑰檔`、`rc=124`；SA-090 `-p exit=124`，`setup-token` 已 exit 0。兩者都是 wrapper 環境（金鑰讀取、逾時），非產品回歸。

**待 qa：** SA-008、SA-090、D-036 低負載重跑（經 regression 包裝）。SA-008 的金鑰警告是否為期望行為，由 qa 核對腳本期望。**派送狀態：未送出。** 原 qa 分頁（`wD:t34T`）已不存在；目前 pane 清單中唯一的 qa 類 pane 是 `wD:p38R`（`ACCEPT-procedure-qa`，working，屬他人任務），未對它送任何指令。需由推進器或 coordinator 指定可用的 qa 分頁後再送。

**不需修：** D-036（暫定，偶發）、SA-008、SA-090。D-180 另見 PR #806 的合入。

**狀態：** 未派工、未 commit、未開 PR；無 worktree 改動。Reply 結束。

### 版本流程作廢（rel-triage，2026-12-25）
依 lead 轉達的使用者指示：不再有版本流程，rc／版本等待條件作廢，驗收與回歸改以 main 部署為準。本單的「版號線路由」與「待正式線」相關描述不再適用。本單的 SA-008、SA-090、D-036 重跑仍待 qa，但不因版本條件等待。我不建立 rc 同意檔、不切分支、不做 release 規劃。

### 裁決（lead，2026-12-25）：重跑排程
- **SA-008、SA-090、D-036 重跑：** 由現有 qa 分頁 `wD:p39P` 執行，不另開 qa 分頁。
- **排程：** 排在 `wD:p39P` 目前 D-114 整批重跑之後（D-114 裁決 (1)，續修後重跑入庫）。不與 D-114 平行執行。
- **D-036 須低負載：** 重跑時無其他 ommd 驗收在跑，且不與 swe 測試重疊；若再次出現「無 resources/read 且無 shutdown 中斷」才重開定位。
- **SA-008 金鑰警告：** 由 qa 核對腳本期望，不由 rel-triage 判定。
- **不改碼、不派 swe**（與本單判定一致）。
- **Done：** 重跑排程定案（wD:p39P，D-114 之後）。
