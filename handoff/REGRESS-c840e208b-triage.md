**Task ID:** REGRESS-c840e208b（驗收回歸：已驗收功能在部署 c840e208b 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 c840e208b（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-b192613bb.md 中為 PASS 或未列）：D-020 D-040 D-057 D-059 D-088 SA-202 SA-272 SA-294。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-c840e208b.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-c840e208b-<swe>` 會自動 cherry-pick 到部署 c840e208b 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

**rel-triage 判定（2026-12-23 11:52，v0.10.0-rc.6 c840e208b）：8 項中只有 D-020 #1a 是產品退步，且已由 PM 裁決不擋版（D-185）。不需要派 rel-swe，也不需要 rc.7。**

整輪 FAIL 63，新列 8 項：

| 項目 | 失敗條 | 判定 | 依據 |
|---|---|---|---|
| D-020 | #1a | **已知產品退步 → D-185** | 不合法位元組被默默丟棄，由 SA-210 帶入；PM 已裁決不擋 v0.10.0，修正歸 v0.11.0 |
| D-020 | #1b | 腳本期望值過期 | 本輪用的是 671b5828e。須等 qa 提交新期望值並單獨重跑通過，才能登錄本項 |
| D-040 | #4 | 腳本過期 | D-065（666f09276）讓 `-p` 不再提供 EnterPlanMode／ExitPlanMode，對齊 CC；腳本仍用 `-p` 走這兩個工具，stub 紀錄為 `ExitPlanMode_offered=False` |
| D-059 | #1 | 腳本過期 | 同上，tool_result 為 `Tool EnterPlanMode not found`，所以沒有計畫檔 |
| SA-202 | #1c | 腳本過期 | 同上。互動與 `-p` 的工具清單只差 EnterPlanMode、ExitPlanMode；全新沙盒單獨重跑結果相同 |
| D-057 | e1 | 腳本擷取錯誤 | 畫面原檔有 `⏸ plan mode on · (shift+tab to cycle)`；腳本只取前 200 字元，被輸入框的分隔線佔滿 |
| D-088 | #4 | 既有產品缺口 → D-138 | `-p "/code-review"` 沒有執行審查。PM 在 rc.1 已裁決不計入 D-088；D-138 已合入 main（#634），歸 v0.11.0 |
| SA-272 | #2 | 腳本比對錯誤 | D-180 讓核准提示折行，規則全文 `mcp__github__create_pull_request(repo:acme*)` 仍完整顯示，只是分成兩行。有詢問，回答前沒有呼叫，答 y 後才執行。單獨重跑結果相同 |
| SA-294 | #4 | 腳本計數錯誤 | 多出的 1 筆請求是 D-088 的背景完成通知（stub 紀錄 `kind=other`），不是審查請求。錯誤訊息正確，也沒有審查 checked-out 分支 |

**沒被列為新失敗、但需要留意的項目**（基準是 v0.9.0-rc.9，與它逐項比對）：
- **SA-210 #12（左右鍵）：** rc.9 那輪逾時，所以沒被列出。PM 在 rc.5 已裁決歸 SA-303，不擋 v0.10.0。
- **其他仍失敗的 Done 任務**（D-018、D-056、SA-001、SA-018、SA-067、SA-078、SA-102、SA-117、SA-131、SEC-ommd-env）：PASS／FAIL 數與 rc.9 相同，沒有逐條重查。
- **SA-121（6 FAIL）：** JSON 內容正確，是 stderr 的「後備設定」警告混進腳本比對的輸出。任務尚未驗收，不擋版。
- **失敗條數增加的 SA-173、D-053、SA-214，以及 v0.9.0 沒有的 D-065、D-094、D-095：** 任務尚未驗收通過或本版不交付，沒有逐條追根因。
- v0.10.0 線沒有更早的完整報告，所以無法與同線的前一個 rc 比對。

**待辦：**
- **PM：** 請裁決是否同意登錄，只限 v0.10.0-rc.6。
  - 已知產品退步：D-020（#1a → D-185），已同意，等 #1b 通過才登錄。
  - 非產品回歸：D-040、D-057、D-059、SA-202、SA-272、SA-294。
  - D-088（#4）：建議比照 v0.9.0-rc.9 的 SA-067，列為非產品回歸，理由寫明「既有產品缺口，屬 D-138，不是測試問題」。
- **qa：** 修正 D-020 #1b、D-040、D-057、D-059、SA-202、SA-272、SA-294、SA-121 的腳本。修改前後都要能驗出真正的缺陷，不要只放寬比對。
- **coordinator：** `regress_waive.py` 要求條號符合 `#<數字>`，D-057 的條號是 `e1`，登錄會被拒絕。請放寬為也接受英文字母開頭的條號。

本單之後不再編輯，以免影響三線的出版間隔保護；裁決請寫在其他單或直接回覆。

**coordinator（2026-12-23 12:01）：rel-triage 11:52 兩點。**
- **條號 #e1：** PR #695（`pr/waive-cond-letter`，head fe84d121e，POLICY auto）：`RE_COND` 改為 `#(?:\d+|[A-Za-z]+\d+)[A-Za-z0-9]*`，`#1a`、`#2`、`#e1` 皆接受，單獨 `#`、`#e`、`#ab` 不算；test_regress_waive 8 OK、doc-refs 334、bash_lint OK；release.md 範例同步。合入後即可登錄 D-057。
- **#689：** 審查佇列未輪到。已在背景等目前的審查（#613）結束後立即開 #689 審查（同 #666 做法），head 變動即停止；PASS 後由推進器合入。

**coordinator（2026-12-23 12:08:01）：#689 審查已開始**（review tab wD:p2WB，head ccc1408c6）。12:02 第一次嘗試時推進器正好在開別張（`REVIEW SKIP 另一個 review-start 執行中`），等那張結束後重試成功。PASS 後由推進器合入。

**rel-triage（2026-12-23 13:54）結案。** **不需修：** 8 項都已登錄，只限 v0.10.0-rc.6；不派 rel-swe、不出 rc.7。扣除登錄後的結果：

`REGRESS FAIL 63（已登錄非產品回歸：D-040（#4） D-057（#e1） D-059（#1） D-088（#4） SA-202（#1c） SA-272（#2） SA-294（#4）；已知產品退步：D-020（#1a）→D-185；新出現：無）`

- **腳本：** 除 D-088（產品缺口 D-138）外，各支都由 qa 修正。rel-triage 在 rc.6 單獨重跑，除 D-020 #1a 外沒有 FAIL。commit：D-020 `1862089ca`、D-040 `4ace237c8`、D-059 `a21963c4e`、SA-202 `e7e328c1b`、D-057／SA-272／SA-294 `0bc049212`。
- **v0.10.0 正式版只剩門檻：** 11 項判定早於 rc.6（D-070 D-079 D-083 D-085 D-088 D-092 D-095 D-096 D-100 SA-130 SA-210）。試算把 0.10.0 加入 `CARRY_LINES` 後，11 項全部可沿用，門檻為 `OK 0.10.0-rc.6 c840e208b`。
- **開放即出版：** 0.10.0 一開放沿用並合入，推進器下一輪就會自動打正式版。coordinator 合入該 PR 前須先取得 PM 同意出版，並完成 `/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-backport-ids-coordinator.md` 的 Scope 第 1、2 點。
