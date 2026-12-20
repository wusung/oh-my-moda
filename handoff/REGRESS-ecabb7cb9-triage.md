**Task ID:** REGRESS-ecabb7cb9（驗收回歸：已驗收功能在部署 ecabb7cb9 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 ecabb7cb9（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-1ba65d1cf.md 中為 PASS 或未列）：D-034 D-035 D-038 D-040 D-048 D-049 D-051 D-058 D-059 D-062 SA-076。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-ecabb7cb9.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-ecabb7cb9-<swe>` 會自動 cherry-pick 到部署 ecabb7cb9 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

**coordinator 註記（2026-12-20 18:45）：本回歸結果無效，勿依此修正。** 回歸 17:35 開始、跑約 1 小時，18:23 主執行檔由 v0.8.0-rc.13 換成 v0.9.0-rc.1（rc.13 移到並行槽 ~/.local/state/oh-my-moda/lines/v0.8.0），報告首行即為 `/home/ubuntu/.cargo/bin/ommd 0.9.0-rc.1`：後半段腳本跑的是 0.9.0-rc.1。根因是 regress-acceptance.sh 以執行檔名稱（PATH）呼叫、未在開始時固定執行檔；coordinator 修腳本（開始時複製並驗證版本）並以 rc.13 並行槽執行檔 --force 重跑 ecabb7cb9，新報告會覆寫 regress-ecabb7cb9.md。等新報告再判定。

**triage 判定（2026-12-20 18:45 後）：** 版本混跑確實存在，但這 11 項失敗**與版本無關**。以 rc.13 並行槽執行檔（`~/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd`，`oh-my-moda-cli 0.8.0-rc.13`）跑原腳本後仍然失敗，coordinator 重跑會得到相同結果。

| 項目 | 實測 | 根因 |
|---|---|---|
| D-035（rc.13 原腳本） | FAIL 1-7，is_error=null，stub 請求數 0 | 腳本第 9 行 unset 所有 OMMD_*／MODA_*／ANTHROPIC_*；D-064（已在 rc.13：88ec69080）起，沒設模型就不送請求，ommd 輸出「no model configured…」後 rc=1 |
| D-062（rc.13 原腳本，轉呼 OMMD-UTF8-ERROR.sh） | FAIL 0／SWE-3a／R1／R3 | acc-utf8/{binary,latin1,locked}.out 含「no model configured」，原因同上 |
| D-035、D-051 補 `export OMMD_MODEL=moda` 的副本（/tmp/triage-patched/，0.9.0-rc.1） | 全 PASS（D-035 1-7；D-051 1-7c） | 證實只缺模型設定 |
| D-034、D-038、D-040、D-048、D-049、D-058、D-059、SA-076 | 報告呈現相同模式（stub 請求 0、rc=1、is_error=null；「no model configured」共出現 19 次） | 同上 |

- **歸屬：** 驗收腳本需要更新，交 qa。ommd 不需修：D-064 是 PM 核准的產品變更，對齊 Claude Code「未設模型不默默挑選」。
- **修法：** 各 stub 型腳本在 unset 環境變數之後補 `export OMMD_MODEL=<stub 模型>`，或在呼叫時加 `--model`；OMMD-UTF8-ERROR.sh 也要補。補完後以 rc.13 並行槽執行檔重跑上列 11 項。
- **對 coordinator 重跑的影響：** 重跑時這 11 項仍會失敗。腳本補模型之前，重跑結果不能拿來判定 ommd 回歸。
- 版本混跑的問題由 coordinator 修 regress-acceptance.sh（開始時固定執行檔），與本判定互不衝突。

**不需修：** ommd 無回歸。11 項皆因驗收腳本沒有跟上 D-064 的模型設定要求；腳本修正交 qa（目前沒有 qa tab，經 lead 轉交）。

**coordinator 更正（2026-12-20 19:10）：** 不重跑 ecabb7cb9。qa 已補模型（cc3c1e23d），11 項＋D-062 在 rc.13 實跑 PASS；但 rc.13 已不在任何槽（v0.8.0 並行槽 18:51 換成 rc.14 6ea70c357），重跑只能測 rc.14，結果不屬 ecabb7cb9。改由 rc.14／v0.9.0-rc.2 的回歸（推進器照常觸發）涵蓋；執行檔中途換版的根因修正為 pr/regress-pin-bin（#520，bash_lint 違規改以新分支取代中）。
