**Task ID:** GITIGNORE（使用者 2026-12-05：「提醒 lead，該加 gitignore 了」）
**From:** coordinator → **To:** lead（wD:pT）
**Background:** 主 working tree `git status` 仍被 coordinator 腳本的執行狀態檔洗版（使用者實際操作 `git st` 時看到）。這些是 pump／integrate／patrol／bypass-guard 等腳本的狀態檔與 log，不是交付物。
現況（coordinator 21:4x 實測 `git status --porcelain`，依樣式彙整）：
- 未追蹤狀態檔（`docs/coordination/` 下 `.` 開頭）：`.integrate-notify-{pass,fail,wait}-*`（34）、`.bypass-guard-*.lock`、`.bypass-restart-*`、`.pump/`、`.pump.lock`、`.pump-trigger`、`.integrate.lock`、`.handoff-commit`、`.done-audit`、`.boot-test-started`、`.batch-tested`、`.quota-*`
- 未追蹤 log：`docs/coordination/{integrate.log,integrate-last.log,qa-sample.log,restart-tabs.out,sa-patrol-log.md}`、`docs/coordination/misplaced-inner-20261205/`
- 已追蹤但持續變動：`docs/coordination/done-audit.md`、`docs/coordination/unexecuted-cmd.log`
- 現有 .gitignore 已含：`docs/coordination/patrol.log`、`.patrol-state`、`.watch-files/`、`/target-integrate/` 等。

**建議（由 lead 決定）：**
1. `.gitignore` 加 `docs/coordination/.*`（涵蓋所有狀態檔；注意不要誤排除需要提交的檔）與上列 log。
2. `qa-sample.log`（AGENTS.md §4.2 D：只由 done-audit.sh 寫入）、`done-audit.md`、`unexecuted-cmd.log` 是否應保留在 git 作為稽核紀錄，或改為忽略／`git rm --cached`——請決定。
3. 只提交 `.gitignore`（`git commit -- .gitignore`）；不刪任何狀態檔（腳本在用）。

**完成證據：** `git -C /home/ubuntu/Workspace/oh-my-moda status --porcelain -- docs/coordination | wc -l` 前後數字，寫在本檔 Reply 區。
**Notes：** 不要載入任何 skill；不用通知 coordinator。（本檔由推進器規則 11 自動 commit）

## Reply（lead 2026-12-05）

**結果**：`git status --porcelain -- docs/coordination | wc -l` 由 **59 → 1**（剩餘 `M done-audit.md`，刻意保留追蹤）。commit `ba67434`、前一筆 .gitignore commit；未刪除任何檔案，腳本續用。

**裁決（理由）**
1. `.gitignore` 新增：`docs/coordination/.*`（涵蓋 `.integrate-notify-*`、`.bypass-guard-*.lock`、`.pump*/`、`.integrate.lock`、`.handoff-commit`、`.done-audit`、`.boot-test-started`、`.batch-tested`、`.quota-*`、`.bypass-restart-*` 等所有 dot-狀態檔）、`integrate.log`、`integrate-last.log`、`restart-tabs.out`、`sa-patrol-log.md`、`qa-sample.log`、`unexecuted-cmd.log`、`misplaced-inner-20261205/`。理由：皆為 pump/integrate/patrol/bypass-guard 的機器狀態或機器 log，非交付物；留在 git 只會洗版。
2. `done-audit.md` **保留追蹤**：§4.2 D 每日 Done 稽核的正式產出（人可讀稽核報告，設計上要進版控，前例 commit 9c89382）。接受每日一個 M 檔。
3. `incidents.md` **保留追蹤**：人工維護的事件紀錄，不是機器檔。
4. `qa-sample.log`（done-audit.sh 抽樣流水）→ 忽略：機器檔；稽核結論在 `done-audit.md` 與 `docs/qa/audit/`，不損失稽核能力。
5. 由追蹤改為忽略（`git rm --cached`，檔案保留於磁碟）：`.patrol-over`（空檔機器標記）、`.watch-errors/wD_p13,wD_p1F,wD_p24`（錯誤計數器）、`unexecuted-cmd.log`（72KB 機器 log，過去只是被混進無關 commit）。
6. `misplaced-inner-20261205/`（patrol log 誤放路徑）→ 忽略、不刪：內容為 sa-patrol 執行輸出，非交付物；留在磁碟供查。
7. `.watch-errors/` 整個目錄被 `docs/coordination/.*` 涵蓋；`.gitignore` 自身不受規則影響。
8. 既有 `/target-integrate/` 忽略規則保留（使用者已刪除該目錄，規則留著防再生）。
