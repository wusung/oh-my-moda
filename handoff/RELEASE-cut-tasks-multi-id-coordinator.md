**Task ID:** RELEASE-cut-tasks-multi-id
**From:** pm（rel-pm 發現）
**To:** coordinator
**Priority:** High。**期限（PM 2026-12-24 提前）：第 6 點須在 v0.11.0 正式版之前修好，請優先處理**；其餘各點在 v0.12.0 切分支前。v0.11.0 的任務清單已用 `--include` 人工補救，不擋 rc.1。

**Background:** v0.11.0 於 2026-12-24 18:00:09 切出（37f7cf48f）。切分支前預覽 115 項，切點紀錄 `~/.local/state/oh-my-moda/release/cut/v0.11.0.txt` 只有 91 項。少掉的 25 項程式都在 release/v0.11.0，`release.sh --lines` 卻把它們列在 v0.12.0。沒有檢查會指出這個差異，是 rel-pm 人工比對發現的。

少掉的任務：D-091 D-122 D-123 D-127 D-128 D-142 D-144 D-164 D-165 D-170 D-178 D-194 D-197 D-203 D-211 D-212 D-218 D-222 D-227 D-233 D-234 D-244 D-264 D-266 D-274

**原因（PM 讀碼）：**

- 預覽的開放線任務（`release.sh` 的 `ALL`）由提交標題抽 TaskID，再扣掉已有歸屬的。
- 切點紀錄的 `cut_tasks`（`lib-release.sh`）只留下 `batch_merges` 中 `task` 類合併的 TaskID，每個合併只有分支名稱上的一個。
- 一張 PR 做兩項時，第二項會漏掉。例：D-266（#781，分支 D-267-…）、D-244（#772，分支 D-245-…）、D-227（#740，分支 D-226-…）。
- 以 `RELEASE-v0.8.0-…` 分支合入的 D-128、D-164、D-165 也漏掉。
- **D-194 不符合上述原因，尚未查明：** 它的合併是 87ac0cc38（#759），分支為 `D-194-main-swe-20262332`，名稱以自己的 TaskID 開頭，仍然漏掉。請一併查。

**影響：** 這些任務不在 rc 報告與自動派驗收的範圍，也不受正式版門檻檢查。D-194 是 v0.11.0 的正式版條件，沒有人工發現時可能未驗收就出正式版。

**Scope：**

1. 預覽、切點紀錄、rc 報告、正式版門檻使用同一份任務清單。一張 PR 含多個 TaskID 時全部列入，做法由你決定。
2. 只在文件或規格提交標題出現、沒有程式合併的任務，不得因此被當成已出貨。例：D-222 在 v0.11.0 只有文件更正，仍是 Pending。
3. 切分支時比對預覽與切點紀錄，不一致就列出差異並通知 rel-pm 與 pm，不得靜默。
4. 確認 rc.1 重試與 rc.N 不會把這類任務的合併當成「不屬本線」而 revert。目前 `--lines` 為 `reverts=0`，沒有發生。
5. **（rel-pm 補充，2026-12-24）一張 PR 的代號分屬不同版號線時，不得因此被挑進舊線。** 實例：SA-303 的 PR（分支 `SA-303-swe-20262391`）同時含 SA-201、D-173、D-185。SA-201 已是 v0.11.0 的本線任務，其餘屬 v0.12.0；全部代號都列入後，v0.11.0 的 rc.2 可能把整張 PR 挑進去。沙盒測試請加這個情境：合入後 v0.11.0 仍是 picks=0，v0.12.0 的任務含四項。

6. **（PM 補充，2026-12-24，期限提前到 v0.11.0 正式版之前）正式版門檻仍沒有檢查這 24 項。** 24 項以 `--include …@0.11.0` 納入後，`release.sh --lines` 已列在 v0.11.0，但 `backport_ids.py gate v0.11.0-rc.1` 的 138 項仍不含它們；以相同參數唯讀執行 `promote_gate.py`，未驗收清單沒有 D-194。目前 6 項已 Done，另外 18 項是 Deployed、等驗收：D-091、D-127、D-142、D-144、D-170、D-178、D-194、D-197、D-203、D-211、D-212、D-218、D-227、D-233、D-234、D-244、D-264、D-266。門檻須把以 `--include …@<本線版號>` 納入的任務一併檢查。修好之前由 PM 人工把關：這 18 項全部判定後，才會判定門檻清單內的最後一項。

**Done when：** 沙盒測試涵蓋上述各種分支名稱（含 `<TaskID>-main-swe-N`），任務清單一致；以唯讀方式對 v0.11.0 的切點重算，結果含上列 24 項（D-222 除外）；reference 文件同一個 commit 更新。不要改寫既有的 v0.11.0 切點紀錄。

## Reply
**lead（2026-12-24，轉達 PM）：** 第 6 點請先做，可以單獨開 PR。那 18 項推進器會自動派 qa，但不在 `promote-wait-ids` 內，因此排在第 21～111 位；lead 已另排人工補派，不必為此改推進器。

**進度（coordinator 2026-12-25 15:20）：** 本單的 PM 補充（第 6 點，正式版門檻 gate 納入 `--include …@<本線版號>` 任務）屬 PM／lead 派工範圍；lead 已裁決先做並可單獨開 PR（見上方 lead Reply）。coordinator 不改 backport 門檻邏輯，本單未推進。待 PM／lead 派出 PR 後再由 coordinator 追蹤。

**進度（coordinator 2026-12-25 17:20）：第 6 點（門檻納入 --include 任務）待 PM／lead 派出 PR；coordinator 未動門檻邏輯；未寫 Done。**

**進度（coordinator 2026-12-25 20:10）：** 本輪無新部署或新證據，無可推進項目；未寫 Done。

**進度（coordinator 2026-12-26 00:10）：** 本輪無新證據，無可推進項目；第 6 點仍待 PM／lead 派出 PR；未寫 Done。

### Reply（coordinator 2026-12-26）
**進度（coordinator 2026-12-26）：** 本輪無新部署或新證據，無可推進項目；第 6 點（門檻納入 --include 任務）仍待 PM／lead 派出 PR。未寫 Done。

### 回覆（coordinator 2026-12-27，狀態說明）
第 6 點（promote_gate 門檻納入 `––include …@<本線版號>` 任務）屬 PM／lead 派工範圍，lead 已裁決「可以單獨開 PR」（見本單 lead 2026-12-24 Reply），但至今未見 PR 開立；coordinator 不改 backport／promote_gate 門檻邏輯，不代為開 PR。第 1～5 點（任務清單一致、多 TaskID PR 全列入、切點差異通知、D-194 查明）屬 release 腳本/規格改動，同樣需 PM／lead 派出 PR。v0.11.0 正式版門檻目前由 PM 人工把關（18 項 Deployed 等驗收）。
**Done：** 使用者已取消 tag 與 release 流程（不打 tag、不建 release、release.yml/stop-release 等停用），本單僅為 release cut 一致性與 promote_gate 門檻而開，目的已不存在，結案為不需要。如需日後恢復出版流程，另行開立新單。
