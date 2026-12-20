**Task ID:** REGRESS-82b21a054（驗收回歸：已驗收功能在部署 82b21a054 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 82b21a054（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-c01e74c31.md 中為 PASS 或未列）：D-032 SA-110 SA-111 SA-196。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-82b21a054.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-82b21a054-<swe>` 會自動 cherry-pick 到部署 82b21a054 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

**triage（2026-12-20 10:5x）裁決：四項都不是 82b21a054 造成的回歸，不派 swe、不登錄新 defect。** 逐項以部署執行檔 /home/ubuntu/.cargo/bin/ommd 在新沙盒重跑（`moda_env.py bash tests/acceptance/<ID>.sh <沙盒> ommd`）：

| 任務 | 報告失敗 | 重跑 | 根因／歸屬 | 處置 |
|---|---|---|---|---|
| D-032 | 3c：cwd=wtA 寫 repo 外 outside/x.txt 成功 | 未重跑（行為確定） | **規格已變更，腳本過期**：D-034（PR #439，ee9c90192，進 rc.7）刻意改為「worktree 隔離只擋寫入其他 linked worktree」，--help／啟動警告同步改為 "only blocks writes into other linked worktrees"（3a、3b 也已 PASS 新文字）。3c 仍以 rc.6 的舊語意「擋寫 worktree 外」判定。2a／2b（wtA→wtB 被擋）PASS，行為與現行說明一致 | qa 改 D-032.sh 3c：預期 outside 寫入成功、與現行說明一致（跨 worktree 被擋已由 2a 覆蓋），docs/acceptance/D-032.md 同步註記 D-034 |
| SA-110 | exit 1（報告段只截到 #9） | `FAIL 6 resume 後 goal 未還原`；3、7、8、9 PASS | **既有缺陷，非回歸**：前次報告 PASS 是因當時腳本全 SKIP（1s、9 skip）；qa 於 d97f1b870 補黑箱後 #6 FAIL，已在 SA-110 驗收 FAIL 時送 PM（#6 Redo：goal 不存 session） | 依既有 SA-110 Redo 追蹤 |
| SA-111 | 5：`-p "hi"` exit 124 | `PASS 5 … exit 0`；3 PASS | **腳本逾時過緊**：`timeout 20`，當時模型端回應慢（同時段 ommd-watch 回報空回應／延遲，D-048／D-049 範圍）。程式無改動 | qa 把 #5 的 timeout 改 60 |
| SA-196 | G7 PTY 互動 0 請求＋`line 285: I7P: unbound variable` | 最新腳本（dfd394f84）全部 PASS，含 G7 AC-196-01／09b／07 | **腳本錯誤**：回歸跑的是 003a997d4 版腳本（I7P 未定義），qa 已於 dfd394f84 修正 | 無 |

附帶觀察（非本單範圍）：各輸出有 `warning: settings 區段無法解析…/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string`——使用者設定的 autoMode 為 Claude Code 格式（物件內字串陣列），ommd 要求 AutoModeRule 結構，屬已送 PM 的 autoMode 字串陣列 defect；不影響上述判定。

**不需修：** 82b21a054 無程式回歸；D-032.sh 3c、SA-111.sh #5 交 qa 修腳本。
