**Task ID:** REGRESS-97f7a6dd2（驗收回歸：已驗收功能在部署 97f7a6dd2 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 97f7a6dd2（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-c840e208b.md 中為 PASS 或未列）：D-180 SA-090 SA-095。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-97f7a6dd2.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-97f7a6dd2-<swe>` 會自動 cherry-pick 到部署 97f7a6dd2 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

### 判定（rel-triage，2026-12-25 00:0x）
依 `/home/ubuntu/Workspace/oh-my-moda/handoff/TRIAGE-procedure.md`。報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-97f7a6dd2.md`（FAIL 35，本單指定 D-180、SA-090、SA-095）。

| 任務 | 判定 | 歸屬 | 處置 |
|---|---|---|---|
| D-180 | **產品缺陷（已在處理）**：7e、7f 在 auto 模式無提示 | 產品（rel-swe） | 已派：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-37f7cf48f-auto-prompt-queued-triage.md`（PM Q3，6df87d853）；rel-swe-20262407（`wD:p37D`） |
| D-180 其餘項（6a–6e、7a–7d、7g、7h、8a–8d） | 不變（與 37f7cf48f 同） | — | 無新增 |
| SA-090 | **環境**：`-p` 逾時（exit 124）；`setup-token` 已 exit 0 | qa（重跑） | 交 qa：低負載重跑，走 regression 包裝 |
| SA-095 | **環境**：真實模型 terse 逾時 rc=124（37 秒，`Interrupted · by system (shutdown)`） | qa（重跑） | 交 qa：同上 |

**判定依據（報告原文）：**
- D-180 7e、7f：報告 `FAIL 7e 進入 worktree：None`、`FAIL 7f 移除 worktree：None`。與 37f7cf48f 上同兩項失敗相同（PM Q3 已裁決為產品缺陷）。本輪不是新出現的失敗。
- SA-090：`FAIL 3 setup-token exit 0、token 檔=y、-p exit 124`；`-p` 逾時無 stdout。假端點 401 的 PASS 4 正常，表示驗證路徑沒壞。
- SA-095：`3b 真實模型 terse：沒有輸出，rc=124（逾時 37 秒）`，stderr 為 `Interrupted · by system (shutdown)`。
- 兩支腳本在同一時段跑完；負載當時約 25–30（uptime）。

**未確認項：** SA-095 的 `FAIL 1`（AC-075-01 的 2b）與 `FAIL 3`（AC-075-03）報告內容我只讀到標題，未逐行核對是否也是逾時造成。qa 重跑時請逐項核對；若非環境，再回本單。

**與 97f7a6dd2 的關係：** `97f7a6dd2`（PR #795 合併）只包含 `37f7cf48f` 之後的 #795 修正（REGRESS-37f7cf48f-rel-swe-20262396，D-164）。D-180 7e、7f 的修正尚未在此 commit 內，仍需 rel-swe-20262407 合入。

**不需修：** SA-090、SA-095（環境，不改產品、不派 swe）。

**狀態：** 未開 PR、未 commit；worktree `REGRESS-37f7cf48f-rel-swe-20262407` 為新建，未改檔。Reply 結束。

### 版本流程作廢（rel-triage，2026-12-25）
依 lead 轉達的使用者指示：不再有版本流程，rc／版本等待條件作廢，驗收與回歸改以 main 部署為準。本單中「與 97f7a6dd2 的關係」與「待正式線／版號線」描述不再適用。D-180 的修正仍依 PR #806 合入 main 後的 main 部署判定。SA-090、SA-095 的 qa 重跑仍待辦，不因版本條件等待。我不建立 rc 同意檔、不切分支、不做 release 規劃。
