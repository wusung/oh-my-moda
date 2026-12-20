**Task ID:** REGRESS-05f4f5c8d（驗收回歸：已驗收功能在部署 05f4f5c8d 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 05f4f5c8d（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-9187d864f.md 中為 PASS 或未列）：D-034。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-05f4f5c8d.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-05f4f5c8d-<swe>` 會自動 cherry-pick 到部署 05f4f5c8d 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

**規範確認：** 已 Read AGENTS.md（`git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h = 9b0e9dd82`，`wc -l AGENTS.md = 45`）與 `reference/roles.md` rel-triage 節。

**根因與歸屬（D-034 第 7 步驟）：**
- `D-034.sh ok 7`（`oh-my-moda/tests/acceptance/D-034.sh:142`）判斷「default -p 寫入被拒」的條件為：檔案不存在 ∧ tool_result 非空 ∧ tool_result 含 `denied`/`deny`。
- 部署版 `05f4f5c8d`（oh-my-moda-cli 0.9.0-rc.4）在 `--print`（headless）＋ default `prompts=User` 且無 `--permission-prompt-tool` 時，確實拒絕了 Write：檔案 `repo/handoff/c7.md` 未建立，tool_result 為 `Write to file: ...c7.md: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was not granted. The action was NOT performed; do not claim it succeeded, and do not retry it.`，符合 D-034 AC「default 模式仍詢問／拒絕」（RC7-accept-qa.md D-034 已判 ACCEPTANCE PASS，對標 Claude Code P1「needs approval」）。
- 該 tool_result **不含 `denied`/`deny`** 關鍵字，導致 `ok 7` 第三個條件（`grep -qi 'denied\|deny'`）不成立，判定為「結果不明」（ng 7）。
- 結論：**非 `05f4f5c8d` 引入的 ommd 程式碼 regression，而是 D-034 驗收腳本 `ok 7` 關鍵字匹配過嚴**（未比對 Claude Code 對標的拒絕措辭 `needs approval`/`not granted`/`NOT performed`），屬「腳本本身寫錯」。

**不需修：** D-034 第 7 步驟失敗歸因於驗收腳本 `oh-my-moda/tests/acceptance/D-034.sh` `ok 7`（line 142）關鍵字匹配過嚴，非 `05f4f5c8d` 引入的 ommd 程式碼 regression。部署版 `05f4f5c8d`（oh-my-moda-cli 0.9.0-rc.4）在 `--print`（headless）＋ default `prompts=User` 且無 `--permission-prompt-tool` 時，確實拒絕了 Write（檔案 `repo/handoff/c7.md` 未建立；tool_result 為 `...Manual mode: per-call approval required ... this call needs approval ... so it was not granted. The action was NOT performed ...`，符合 D-034 AC「default 模式仍詢問／拒絕」），但 tool_result 不含 `denied`/`deny` 關鍵字，導致 `ok 7` 判定「結果不明」。派出的修正單：無（不需派 rel-swe；不登錄 ommd defect）。處置：交 qa 修 `ok 7`，將拒絕關鍵字擴展為 `denied|deny|needs approval|not granted|NOT performed`（或等值表示「未授權、動作未執行、不得重試」），下次驗收時重跑 D-034。

**證據：** `regress-05f4f5c8d.md` D-034 失敗明細（fail=1，第 7 步驟 ng）；`D-034.sh:140-142`；`crates/oh-my-moda-agent/src/loop_/prompt_answer.rs:44-50` (`host_unanswered_message`)；`crates/oh-my-moda-agent/src/loop_/d009_manual_reason.rs:4-30`；`crates/oh-my-moda-config/src/permission.rs:412-413`（Manual mode Prompt reason）。
