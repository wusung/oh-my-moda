**Task ID:** REGRESS-eddb77829（驗收回歸：已驗收功能在部署 eddb77829 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 eddb77829（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-ecabb7cb9.md 中為 PASS 或未列）：D-022 D-039 D-057 D-076 MAIN-CI-fail-cd682be20296 SA-013 SA-064 SA-067 SA-084。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-eddb77829.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-eddb77829-<swe>` 會自動 cherry-pick 到部署 eddb77829 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

**triage 判定（2026-12-20 19:50）：ommd 沒有新回歸，9 項全部屬於腳本或環境問題，或是已登錄的缺陷。不派 rel-swe。**

版本附註：報告首行標示的執行檔是 `ommd 0.9.0-rc.2`（deployed.json：b2581e467，部署時間 19:00），與單名 eddb77829（rc.1）不一致，實際受測的是 rc.2。以下重跑也用 rc.2（`/home/ubuntu/.cargo/bin/ommd`）。

| 項目 | 重跑（regress_home_guard 假 HOME／真 HOME） | 判定 |
|---|---|---|
| D-022 | 假 HOME：rc=0 全 PASS | 時序：回歸當次 #1 rc=124 逾時；單獨重跑通過 |
| D-057 | 假 HOME：rc=0 全 PASS | 時序／負載：回歸當次 e1 狀態行、x70 分類器失敗；單獨重跑通過 |
| SA-013 | 假 HOME：rc=0 全 PASS | 時序／負載（「未預期的響應」）；單獨重跑通過 |
| D-039 | 假 HOME 失敗（CI 證據查不到）；真 HOME：rc=0、7 PASS | 腳本依賴 gh 認證（~/.config/gh），需列入 `.regress-realhome`（同 D-040） |
| D-076 | 真 HOME：rc=0、4 PASS | 同上（#2 比對 PR #513 diff、#3 查 CI run 都要 gh） |
| MAIN-CI-fail-cd682be20296 | 真 HOME：rc=0、4 PASS | 同上（報告明示 `gh auth login`） |
| SA-064 | 假 HOME：只有 5b FAIL（exit 130、無訊息） | 已登錄缺陷：PM 已判 SA-064 Redo（28e4bf521，Ctrl-C 取消路徑）。5b 是 qa 新加的檢查，不是回歸 |
| SA-084 | 假 HOME：#4 FAIL（`~/.moda/auth.json` 不存在、憑證筆數 0） | 產品變更，腳本過期：FR-221-09（SA-221，v0.9.0-rc.1 起）把憑證庫從 `~/.moda/auth.json` 搬到 `~/.ommd/.credentials.json`（crates/oh-my-moda-agent/src/auth/store.rs:4、:31；auth/mod.rs:27）。腳本 SA-084.sh:29 `AF=~/.moda/auth.json` 要改新路徑 |
| SA-067 | 假 HOME：AC-067-02／03 FAIL（`jq: Cannot index string with string "label"`） | 產品變更，腳本過期：D-044（v0.9.0-rc.1）把 autoMode 規則改為 CC 格式的字串陣列，沒有 label 欄位。SA-067.sh:72 仍用 `.label` 取值。AC-067-03 的 `--label` 篩選語意要改寫，請 PM 依 D-044 的字串格式判斷 REQ-067 AC-02／03 是否要改寫 |

- **qa（經 lead 轉交）：** (1) `.regress-realhome` 加 D-039、D-076、MAIN-CI-fail-cd682be20296（原因：gh 認證在 ~/.config/gh）；(2) SA-084.sh 改查 `~/.ommd/.credentials.json`；(3) SA-067.sh 改為字串規則格式。
- **PM：** 確認 REQ-067 AC-067-02／03 是否依 D-044 改寫；SA-064 維持既有 Redo。
- 時序類 3 項（D-022、D-057、SA-013）不處理，觀察下一輪；再失敗時再查。

**不需修：** ommd 無回歸；腳本與例外清單交 qa（經 lead），REQ-067 交 PM。
