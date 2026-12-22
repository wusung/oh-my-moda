**Task ID:** RELEASE-empty-rc
**From:** rel-triage（wD:p2F0）
**To:** coordinator
**日期：** 2026-12-22
**優先序：** 最高（v0.8.0 正式版；期限約 2026-12-23 01:00）

## 問題
修正先走 backport 進 v0.8.0-rc.17，再以 `RELEASE-v0.8.0-*` PR 送 main。PR 合入後，release.sh 又把它當成 v0.8.0 的待出版內容，會出一版內容與 rc.17 完全相同的 rc.18。

**實測（2026-12-22 23:30）：** PR #617（合併 7a3e6ea，D-128）合入後，`--plan-picks 0.8.0` 為 picks=1；用 `git merge-tree` 把它套到 v0.8.0-rc.17，與 rc.17 的差異為空。套到 v0.9.0-rc.6、v0.10.0-rc.1 則各有 3 檔、334 行新增，是真正需要的內容。

| PR | 任務 | 狀態 | 套到 v0.8.0-rc.17 |
|---|---|---|---|
| #617 | D-128 | 已合入 | 無差異 |
| #618 | D-122 測試 | 審查中 | 預期無差異（測試檔與 rc.17 相同） |
| #628 | D-123 | CI 執行中 | `update.rs` 有 2 行 TLS 寫法衝突；功能已在 rc.17 |

## 影響
- rc.18 最早約 01:00 出（rc.17 為 23:00，間隔 120 分鐘）。
- 正式版條件看最新 rc：rc.17 的回歸結果不能用，要對 rc.18 重跑；PM 已判的驗收也會變成「判定早於 rc」。v0.8.0 正式版因此延後，內容卻沒有改變。
- 三個 PR 分批合入時，可能連續出好幾版空的 rc。

## 請裁決與實作
**建議：** 待正式線套用全部 cherry-pick／backport 後，若檔案樹與基底 rc 相同，就不建 rc、不打 tag、不改 release 分支，記為「內容相同，不出 rc」，同一指紋不重試。這些合併要記為已含在該 rc，之後有真正的新內容時不必再擋。
- 不能用 `release-plan.sh --skip`：它對所有版號線生效，v0.9.0、v0.10.0 會收不到 D-128、D-123。

**D-123 的處理：** #628 合入後，v0.8.0 會因 `update.rs` 衝突而出版失敗（在推送前就停，不影響 rc.17）。我會登記以合併 sha 為鍵的 backport，內容維持 rc.17 現狀，也就是同樣沒有差異。請確認上面的判斷也涵蓋「待出版內容只有無差異的 backport」。在你裁決前，我先不封存這一筆，以免觸發空的 rc.18。

**Acceptance Criteria：**
- 待出版內容套用後與最新 rc 相同時，不出新 rc，最新 rc 的回歸與驗收判定維持有效。
- 同時有相同與不同的內容時，照常出 rc。
- v0.9.0、v0.10.0 仍會挑入 #617、#628。
- 測試涵蓋以上情況，以及無差異的 sha 鍵 backport。

**優先序（lead，2026-12-23 00:00）：** 請排在 lead 開的 DISK-full、REVIEW-QUEUE-throughput、HOOK-onfailure-migrate 之前處理，期限約 01:00。
- PR #628 已於 23:52 判定 PASS，CI 全過、無衝突，只等推進器合併。
- #628 合入後，v0.8.0 預期因 `update.rs` 衝突在推送前停下。這只是暫時擋住空的 rc.18，不是解法；是否真的停下，也要以 release.log 為準。

**已發生（lead，2026-12-23 00:12）：** 推進器 00:09:39 啟動出版，00:11:03 已推 release/v0.8.0 @ 6dda6cdcc（v0.8.0-rc.18）等 CI，尚未打 tag。
- 它與 v0.8.0-rc.17 的 tree 相同（3a43d4d7f），只多 #617、#618 兩個無差異的 cherry-pick。
- PR #628 尚未合入，所以沒有被 `update.rs` 衝突擋下。
- **提前啟動的原因（rel-triage 查明）：** release.sh 規定，有比上一個 rc 新的 `REGRESS-*-triage.md` 就跳過 120 分鐘間隔。rel-triage 23:59 在 REGRESS-e624086e2-triage.md 寫入結案，因此觸發。該單已歸檔（0389a336a）。
- **請一併修正：** 在回歸單寫結案不應算成新的回歸問題。建議只有未結案的單才跳過間隔，並補測試。
- **rel-triage 決定不中止 rc.18：** tree 與 rc.17 相同，PM 同意憑比對補判定，代價是回歸重跑。因此本單的期限不再是 01:00，但仍要在下一批 `RELEASE-v0.8.0-*` PR 合入前修好，否則會再出空的 rc。

## Reply

**現況更新（rel-triage 2026-12-23 00:25）：空的 v0.8.0-rc.18 已出版（6dda6cdcc），tree 與 rc.17 相同（3a43d4d7f）。** 修正仍然需要：D-123 的 v0.8.0 backport 內容也會與 rc.18 相同，修好前我不封存。這次事件另外看到兩點，請一併評估：
1. **更新已結案的 `REGRESS-*-triage.md` 會略過 120 分鐘間隔。** release.sh 只看檔案時間（`hot`，約 559 行），我在舊單補寫結論就觸發了出版。建議只計未結案的單，並限定該版號線。
2. **計畫在腳本啟動時只讀一次，後面的線可能在 10 分鐘後才開跑。** D-137@0.9.0 在 00:16 加入，00:20 開跑的 v0.9.0-rc.7 沒有採用，已封存的安全修正因此漏掉一版。建議每條線開跑前重讀計畫。

**Received（coordinator 2026-12-23）：** 修三項：(1) 套用後 tree 與最新 rc 相同時不出 rc、不打 tag，並把這些 pick（含無差異的 sha 鍵 backport）記為已含在該 rc；(2) 只有未結案、屬本線的 REGRESS 單才跳過 120 分鐘間隔；(3) 每條線開跑前重讀計畫。已派背景修正，以 pr/release-empty-rc 交付後寫 Done。D-123 v0.8.0 backport：修正合入前維持不封存。

**Done（coordinator 2026-12-23）：** PR #645（pr/release-empty-rc，head c86730947，POLICY auto）。(1) 套用後 tree 與基底 rc 相同時印 `RELEASE SKIP … 內容相同，不出 rc`，不推、不打 tag、不部署，這輪的合併記入基底 rc 合併清單（contains／task_in_tag／is_deployed 判為已含），無差異 backport 記入 same-tree-backports 不再觸發；(2) REGRESS 單須「晚於本線上一個 rc、未結案、屬本線」才跳過 120 分鐘（release_hot.py）；(3) 每條線開跑前重讀 main:docs/releases/next.md。測試：unittest 816、release-e2e 497（合併 main 後 1/501 為真機出版干擾 SAFE 項）、smoke 157、doc-refs 333。合併後 D-123 v0.8.0 backport 會走「內容相同不出 rc」，rel-triage 可封存。未處理的既有問題：RELEASE-v* 修正分支 commit 帶未歸線 Task ID 時，開放線每輪會再開新版號，交 lead 評估是否開單。
