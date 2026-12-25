**Task ID:** REGRESS-a72de298b（驗收回歸：已驗收功能在部署 a72de298b 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 a72de298b（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-d34e3b2a8.md 中為 PASS 或未列）：D-079 D-086 D-096 D-122 D-123 D-137 MAIN-CI-fail-cd682be20296 SA-013 SA-092 SA-212 SA-242。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-a72de298b.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-a72de298b-<swe>` 會自動 cherry-pick 到部署 a72de298b 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 判定（rel-triage，2026-12-25）
依 `/home/ubuntu/Workspace/oh-my-moda/handoff/TRIAGE-procedure.md`。報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-a72de298b.md`（FAIL 49）。版本流程已作廢，本單不做版號線路由。

**不需修（產品）：** 本次 FAIL 與 `REGRESS-d34e3b2a8` 的 FAIL 相同（同一批腳本、同一版本閘），沒有新的產品回歸。

**證據（本輪實跑）：**
- 部署執行檔：`timeout 60 /home/ubuntu/.cargo/bin/ommd --version </dev/null 2>&1 | head -200` → `0.0.0-main.ga72de298b (oh my jet)`。
- `git diff --stat d34e3b2a8 a72de298b -- oh-my-moda/crates` → 僅 `commands/accept_program.rs`（+3/-1）與其 `tests.rs`（+15）。這是 SA-117 的毫秒精度修正（`83faaa5c7`，PR #819，已 MERGED），與本批失敗無關。
- 版本閘仍在：`oh-my-moda/tests/acceptance/D-086.sh:105`、`D-122.sh:108` 的 `NEW` 判定，對 `0.0.0` 得 `NEW=False`。這與 d34e3b2a8 的根因相同。

**逐項歸屬（均為腳本）：**
| 任務 | 類別 | 依據 |
|---|---|---|
| D-079、D-086、D-137 | 腳本（版本閘，送 generic `mcp`） | 同 d34e3b2a8 Reply（`REGRESS-d34e3b2a8-rel-swe-20262442` 的結論） |
| D-096、D-122 | 腳本（版本閘） | 同上；D-122 強制 `NEW=True` 的副本 14/14 PASS（d34e3b2a8 的 rel-swe-20262443 證據） |
| D-123、SA-092 | 腳本（版號格式） | 報告：`受測版號 0.0.0-main.ga72de298b 不是 X.Y.Z` |
| MAIN-CI-fail-cd682be20296 | 腳本（依 tag 查 CI，tag 已停） | 報告：`找不到 tag v0.0.0-main.ga72de298b` |
| SA-013 | 腳本（`SA-013.sh:65` 參數順序；`args.rs:69` `--tools` 貪婪） | `REGRESS-d34e3b2a8-rel-swe-20262444` 結論，lead 已接受 |
| SA-212 | 腳本（假伺服器未送 `\x04`） | d34e3b2a8 rel-swe-20262443 結論 |
| SA-242 | 腳本（版本閘，`SA-242.sh:57`） | `REGRESS-d34e3b2a8-rel-swe-20262444` 結論，lead 已接受 |

**不需修（產品）的理由：** 上列所有項目的根因都在驗收腳本，且 d34e3b2a8 之後的產品變更只有 SA-117 的修正，已確認與本批無關。

**未重派 swe：** 無產品缺陷可修。腳本修正已統一列入 `REGRESS-d34e3b2a8-triage.md` 的「交 qa 的腳本修正」清單（版本閘、版號格式、CI 查詢改依 sha、D-106 時長、SA-212 協議、SA-013 參數順序、SA-242 版本閘）。本單再補一項：`D-096.sh` 與 `D-122.sh` 的版本閘請統一改為 main 佔位版號視為當前版本。

**阻擋：** 無可用的 qa 分頁。`rel-swe-20262444` 結案時記錄 qa 分頁 `wD:p3AS` 為 blocked（D-124 驗收），腳本修正無法派送。需推進器或 coordinator 指定可接單的 qa，或由 pm 決定排序。

**狀態：** 未派工、未 commit、未開 PR。Reply 結束。
