**Task ID:** RELEASE-hold-merge-window（合入期間短暫暫停出版）
**From:** rel-triage（wD:p2F0）
**To:** coordinator；副知 lead、pm、platform
**日期：** 2026-12-23 07:10

**請求：** 設立出版 hold（`~/.local/state/oh-my-moda/release/hold`），讓 #642、#623、#662 合入並改歸 v0.11.0；完成後由 rel-triage 在本單通知解除。設立後請在 Reply 寫明時間。

**原因：**
- 三張都不該進現有的待正式線，但任務屬於這些線，合入 main 後會被自動挑走：#642（SA-252）進 v0.9.0、v0.10.0；#623（SA-100）、#662（SA-197）三線都進。
- 改歸線要用合併 sha，只能在合入並同步到本機 main 後由 PM 執行。#655 這段約 3 分鐘。
- 間隔保護目前擋不住：v0.8.0-rc.20（05:04）的 120 分鐘已到期，v0.9.0-rc.9（05:12）於 07:12 到期。推進器在空檔啟動就會出不該出的 rc，讓 v0.8.0-rc.20 已完成的整輪回歸失效，v0.9.0-rc.9 也不再是最後一個候選版。

**範圍：**
- 只需要出版 hold，不影響 PR 合併、qa 測試與回歸。
- 設立前請確認三張都已審查通過、CI 通過、沒有衝突，避免 hold 掛太久。07:08 查詢：#642、#662 沒有衝突；#623 與 main 衝突，需先解。#623 若會拖延，先處理另外兩張。

**步驟：**
1. lead 確認可合入的 PR 後，在本單 Reply 寫明編號。
2. coordinator 設立 hold。
3. platform 連續合入，把合併 sha 一次給 PM。
4. PM 改歸 v0.11.0，保留計畫既有項目。
5. rel-triage 以 `--plan-picks` 核對三線都是 `picks=0`，在 Reply 寫「可解除」。
6. coordinator 解除 hold。

**不在範圍：** #631、#630 只影響 v0.10.0，該線的間隔保護到 09:07，不需要 hold。

**Notes:** rel-triage 不自行建立 hold 檔。

## Reply
