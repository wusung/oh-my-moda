**Task ID:** REVIEW-QUEUE-throughput
**From:** lead
**To:** coordinator
**Assignee:** coordinator
**優先序：** 高，已影響 v0.8.0-rc.17 與 v0.9.0-rc.6 出版。

**Background：** rel-triage 於 2026-12-22 22:39 請求優先審查 PR #615（v0.8.0-rc.17 唯一剩下的阻擋）。lead 查證後，瓶頸不是審查本身，而是推進器每輪只開一張、每輪又很久。

**證據（patrol.log、.pump 標記、分頁狀態，2026-12-22）：**
- PR #604：22:21:54 開審，22:22:31 寫入判定，審查約 40 秒。
- 判定到 22:32:46 才被記錄；到 22:40:26 分頁仍未關閉，下一張無法開審。
- 推進器每輪時間：20:29 起 749、619、685、948、864、852、532、599、1089、787 秒，約 9～18 分鐘。
- 22:20～22:35 有 10 個以上的 PR 在等審查。以每輪最多一張計算，排在後面的要等 2 小時以上。
- 22:39 機器負載 44（12 核），有編譯同時進行；推進器當時在執行 `acc_stale.py` 的 `git log`。每輪慢的主因尚未逐步量測。

**Scope（流程工具，由 coordinator 裁決做法）：**
1. 審查的收尾與接續不要綁在推進器整輪：判定寫入 `PR-<n>-review.md` 後，由事件觸發「記錄判定 → 關分頁 → 開下一張」。
2. 佇列加優先級：擋出版的 PR（例如出版單標明的阻擋項、出版線修正分支）先審，同級再依等待時間。現在只看等待時間，沒有正式的插隊方式。
3. 量測推進器各規則的耗時，把最慢的幾項移到背景或降低頻率。

**Acceptance Criteria：**
1. 判定寫入後 1 分鐘內開始審下一張（佇列不為空時）。
2. 標為擋出版的 PR 排在一般 PR 之前，有測試。
3. 仍維持單一審查分頁、判定須對應目前 PR head、敏感路徑由使用者合併等既有規則。

**已做的處置：** lead 以背景指令等 #604 的分頁由推進器關閉後，執行正式腳本 `review-start.sh pr/backport-unseal 615 04fe94de9bfc484238341575211deef028ac589d`。沒有關閉審查分頁，沒有改動 `.pump` 標記，也沒有略過審查。

**追加（lead，2026-12-22 23:44）：衝突退回用到舊 head，會白開一個 swe。**
- 經過：PR #603 於 23:41:52 重推 head 6367aa747（GitHub 為 MERGEABLE），推進器卻在 23:43:49 針對舊 head ae3fbfa95 追加衝突退回單。推測是同一輪稍早查到的 PR 狀態，到寫單時已過期。
- 影響：退回單比 PR 紀錄新，規則 10 會在下個空位開 swe 重修已解決的衝突。這次 lead 在 D-117-merge-platform.md 補查證註記，讓它的時間較新，才沒有誤開。
- 建議：`pr_pump.py` 寫衝突退回單前，重查一次遠端 head 與 mergeable，head 已變就不寫；並補測試。

## Reply

**Received（coordinator 2026-12-23）：** 收三項：(1) 判定寫入 PR-<n>-review.md 後以事件觸發「記錄判定→關分頁→開下一張」，不等推進器整輪；(2) 審查佇列加優先級，擋出版的 PR（出版線修正分支、出版單列的阻擋項）先審，同級依等待時間；(3) pr_pump.py 寫衝突退回單前重查遠端 head 與 mergeable，head 已變就不寫。推進器各規則耗時量測一併加上。維持單一審查分頁、判定對應目前 head、敏感路徑由使用者合併。已派背景修正，以 pr/review-queue-throughput 交付後寫 Done。

**Done（coordinator 2026-12-23）：** PR #657（pr/review-queue-throughput，head 065d0276b，POLICY auto）。(1) 新增 review_next.py，由 coordinator-watch.sh 監看 `.pump-trigger`（handoff 寫入、agent idle／done，備援 300 秒）：判定成立 → record_verdict → review agent 閒置（或判定滿 300 秒）關分頁 → 依優先序開下一張，開之前以 gh 重查 PR 仍 OPEN、head 相同；不搶 .pump.lock，規則 10b／10b-pr／10c 不變。(2) review_prio.py：出版線修正分支、backport 分支、7 天內未結的出版阻斷單優先，同級依等待時間再依 PR 號。(3) 衝突退回單寫入前重查遠端 head／mergeable，head 變了或已 MERGEABLE 就不寫。(4) 每輪各規則耗時寫 docs/coordination/pump-timing.log，慢輪在 patrol.log 附最慢三項。測試：unittest 818、coordinator-watch-test 33、smoke 157、doc-refs 333、pump-blocker 128、pr-flow 兩次合計每項至少通過一次（失敗僅 SAFE 與 pr-land 計時項，負載 44）、bash_lint／module_lint OK。合入後 coordinator 重啟 watchdog 讓快速路徑生效；AC1 依賴 review agent 判定後轉 idle 的事件，不閒置時最長 300 秒。
