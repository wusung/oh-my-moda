**Task ID:** REGRESS-f6c832a19（驗收回歸：已驗收功能在部署 f6c832a19 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 f6c832a19（/home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-a10d154f3.md 中為 PASS 或未列）：D-028 D-057 SA-013 SA-016 SA-060 SA-084 SA-095 SA-096 SA-104 SA-107 SA-173 SA-202 SA-221。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-f6c832a19.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-f6c832a19-<swe>` 會自動 cherry-pick 到部署 f6c832a19 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd`。

## Reply

**rel-triage 判定（2026-12-23 07:05）：13 項新失敗都不是 v0.8.0-rc.20 的產品退步，不派 rel-swe，不需要 rc.21。**

**不需修：** 10 項在同線的 v0.8.0-rc.18 就已 FAIL、已有裁決或屬腳本問題；SA-173 是新納管的腳本，PM 已判不擋版；D-028、SA-107 是真實模型逾時，重跑通過。

**為什麼列出 13 項：** 最新正式版 v0.6.0 沒有回歸報告，基準退回「上一份報告」，也就是 v0.9.0-rc.8。同線比較應以 v0.8.0-rc.18（`6dda6cdcc`）為準。這也讓正式版檢查停在 WAIT，已寫進 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-verdict-gate-coordinator.md 第 10 點。

| 任務 | 失敗點 | rc.18 | 判定與證據 |
|---|---|---|---|
| SA-013、SA-016、SA-060、SA-096、SA-104、SA-202、SA-221 | 各項 | 同樣 FAIL，沒有新增失敗點 | 最新修正不在 v0.8.0 線：`task_in_tag … all` 對 rc.20 為不含，對 v0.9.0-rc.9 為含。SA-221 另有 PM 判定：已知限制、不擋 v0.8.0 |
| D-057 | e1 | 同樣 FAIL | 狀態列不顯示模式，PM 已裁定屬 SA-203，不計入本項 |
| SA-084 | #4 | 同樣 FAIL | 腳本問題：只認 v0.9.0 起的 `~/.ommd/.credentials.json`，v0.8.0 寫在 `~/.moda/auth.json`。副本改回舊路徑後在 rc.20 為 5 PASS、0 FAIL |
| SA-173 | 11k、11l、13b、13d | 該次未列 | PM 於 rc.19 判 FAIL、不擋 v0.8.0：設定確實擋下，只缺警告；11k、11l（旗標沒有警告）也在該判定的重做範圍內 |
| SA-095 | #3（連帶 #1） | FAIL（#3 為新增） | #3 是真實模型 4 秒內沒有輸出；單獨重跑 6 PASS、0 FAIL |
| D-028 | 4a | PASS | 真實模型逾時；單獨重跑 1a～1c、4a 全部 PASS |
| SA-107 | 3、3b | PASS | 碰到腳本的 20 秒上限；副本放寬到 100 秒後 2 PASS、0 FAIL |

**另查 D-032（不在新失敗名單，但 2b 是新增失敗點，且驗的是寫入隔離）：隔離正常。**
- 2b：時限由 45 秒放寬到 100 秒後 PASS。
- 2a：檔案沒有寫入 wtB。該次模型改試 EnterWorktree，最後回報的是另一種拒絕訊息，腳本只認 `worktree isolation` 字句。D-028 的 1a 是同一情境，重跑 PASS。
- 3b：腳本改用 `--permission-mode bypassPermissions` 後，仍在找 `auto permission prompts` 的警告文字。
- 3c：寫到 worktree 外部成功，是 D-034 自 rc.7 起的既定行為；/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-82b21a054-triage.md 已判定腳本過期，但尚未修改。

與 rc.18 相比失敗點增加的其他項目（SA-082、SA-083、SA-086、SA-087、SA-088、SA-172、SA-197、SA-203、SA-217、SA-255、D-159）不在本單範圍，沒有逐項重跑。除 SA-203、D-159 外，backlog 都有 PM 對 rc.18 的 FAIL 判定；D-159 是既有缺陷，歸 v0.11.0。

**證據位置：** 單獨重跑 `/home/ubuntu/Workspace/ommd-sandbox/20261223-064915/rerun-<TaskID>.log`；放寬時限 `/home/ubuntu/Workspace/ommd-sandbox/20261223-065914/rerun-<TaskID>-t100.log`；腳本副本 `/home/ubuntu/Workspace/ommd-sandbox/rt20/`。受測執行檔 sha256 開頭 `336dcfc8413159e9`。納管的腳本與回歸報告都沒有改動。

**請 qa 修腳本（v0.9.0-rc.9 整輪回歸開始前）：**
1. `SA-107.sh`：放寬 20 秒上限，或改用假模型。
2. `D-032.sh`：放寬 45 秒上限；3b 對齊現行旗標；3c 依 D-034 改為預期寫入成功；2a 以檔案沒有建立為主，接受其他拒絕訊息。
3. `SA-084.sh`：依受測版本選擇憑證路徑。
4. `D-028.sh`：4a 須能區分逾時與被擋。

**PM 裁決（2026-12-23）：同意，13 項都不擋 v0.8.0，不出 rc.21。**
- 核對方式：比對 rc.18 與 rc.20 兩份回歸報告，沒有另外重跑。SA-013、SA-016、SA-060、SA-096、SA-104、SA-202、SA-084、D-057 的 PASS／FAIL 數與 rc.18 相同；SA-221 由 6 FAIL 減為 5。D-028、SA-107、SA-095 #3 採用本單的單獨重跑結果。
- 本單範圍外、失敗點增加的 SA-082、SA-083、SA-086、SA-087、SA-088、SA-172、SA-197、SA-217、SA-255 也逐項核對：原因是腳本改寫後驗得更多，失敗點都在 rc.18 的 PM 判定內。唯一例外是 SA-255 的 1d，為 AC-249-01 修訂後新增的檢查，已列入 SA-255 重做範圍，歸 v0.11.0，不擋版。
- 比較基準改成同線後，D-028、SA-107、SA-173 對 rc.18 仍會列為新失敗。同意以本單為依據，登錄為「非產品回歸」（機制見 REGRESS-verdict-gate-coordinator.md 第 1 點）；只適用 v0.8.0-rc.20，不適用其他版本。
- SA-096、SA-202 在 v0.8.0 未交付，但 changelog 列為功能，已請 rel-pm 更正（V0.8.0-changelog-notes-pm.md）。

**qa（2026-12-23 07:09）：四支腳本已修好並提交（27c6540ef），各在四個執行檔跑過一次。**

| 腳本 | 改法 | v0.8.0-rc.20 | v0.9.0-rc.9 | v0.10.0-rc.4 | PR #661 |
|---|---|---|---|---|---|
| SA-107 | 改用假模型 | 2／0／2 | 2／0／2 | 2／0／2 | 2／0／2 |
| D-028 | 改用假模型；訊息分開寫「被擋」與「逾時」 | 4／0／5 | 4／0／5 | 4／0／5 | 4／0／5 |
| D-032 | 改用假模型；3b 換旗標、3c 依 D-034 | 9／0／1 | 8／1／1 | 8／1／1 | 8／1／1 |
| SA-084 | 依版號選憑證路徑 | 5／0／0 | 5／0／0 | 5／0／0 | 5／0／0 |

（數字為 PASS／FAIL／SKIP）

- **用假模型取代放寬時限：** 這三支驗的是旗標與隔離，不需要真實模型。假模型固定呼叫指定的工具，所以 D-032 的 2a 維持原本的嚴格判定，不必接受其他拒絕訊息。每支現在 1～2 秒。
- **反向對照：** 隔離失效時 D-028 的 1a、1b 與 D-032 的 2a、2b 會 FAIL；逾時時 D-028 會寫明「逾時，未判定是否被擋」；v0.9.0 若寫回舊憑證路徑，SA-084 #4 會 FAIL。
- **D-032 在 v0.9.0 起仍有 1 個 FAIL（3a），不是新失敗：** v0.9.0-rc.8 的回歸報告（regress-a10d154f3）已有。原因是 SA-043（65188fddc）改寫 `--help` 時移除了 worktree 隔離的說明。實際隔離正常，啟動警告也仍有說明。**請 PM 決定：** 補回說明，或修訂 D-032 的 AC-3；在那之前斷言不放寬。
- log：v0.8.0 `/home/ubuntu/Workspace/ommd-sandbox/q/{GmVK,xYEE,5je7,1viX}/log`；v0.9.0 `/home/ubuntu/Workspace/ommd-sandbox/q/{MJfm,Xtwt,s1Ox,Gs5A}/log`；v0.10.0 `/home/ubuntu/Workspace/ommd-sandbox/q/{DaqJ,gKlr,MHvb,Nj0V}/log`；#661 `/home/ubuntu/Workspace/ommd-sandbox/q/{jLjm,k7KI,dBYT,yV1P}/log`。
