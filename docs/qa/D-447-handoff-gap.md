# D-447-handoff-gap QA 報告（PR #1241）

## PR 紀錄
- PR: #1241
- 分支: D-447-handoff-gap-swe-20263084
- Head: 2a2f76e33a8e614bb8693b13b82f4c376b8dbca8
- Merge commit: 04d79a0fa10a31ddc1f595004e8375cda6dc787c
- 標題: D-447-handoff-gap: 合併檢查名額與合併觸發

## Review 判定
- 檢閱單: handoff/PR-1241-review.md
- Review: PASS
- 判定摘要: 本 PR（head 2a2f76e33a8e614bb8693b13b82f4c376b8dbca8）僅改動 scripts/py/merge_check.py、scripts/py/pr_merge.py、scripts/tests/test_merge_check.py（67 新增／1 刪除），均屬 D-447-handoff-gap 合併檢查名額與觸發修法範圍；未動 handoff/ 與 crates/，無備份暫存檔、巢狀重複目錄、衝突標記、憑證，亦無與任務無關的改動。三項修法均落實：(1) merge_check.py CI conclusion 為 success 時寫入 rec["passed_at"]，_holder 對 result 為 pass 的紀錄以 passed_at 起算名額期限（缺失則以 at 代替）；(2) 新增 release_slot(ctx, n, head) 移除 merge-check-{n}-*-* 紀錄，--status 僅讀、不呼叫；(3) pr_merge.py 在 user-merge（經 user_merge 入口）、分支衝突、暫緩合併三路徑呼叫 release_slot，立即釋放名額、不等 HOLD。新增 3 測試涵蓋 passed_at 期限與 release_slot；24/24 通過，全套 1688 測試僅 10 個既失敗為沙盒環境條件，非迴歸。

備註：
- 測試結果（24/24、1688 扣除既失敗）出自 PR 紀錄自述；本審查未獨立執行 CI，build／test／lint／merge-guard 由平台腳本另行判定，本判定以 diff 與驗收條件一致性為準。
- release_slot 註釋列出 review／CI FAIL、PR 已關閉等呼叫場景，程式碼僅在 user-merge、衝突、暫緩合併三處呼叫，文件與程式碼有小出入，不影響本修法驗收條件。
- 本任務未關聯 REQ 編號（merge 平台紀錄未載），未執行 REQ 對照。

## Merge-guard
- PR #1241 已由 pr_merge.py 以 merge commit 合入 main（04d79a0fa10a）
- 本地 main 已同步

## CI 結論
- CI run: 53265394749
- CI base: 53188913091
- 結論: `CI NOREGRESS run=53265394749 base=53188913091 known=0`
- BASEFAIL: failed=0

## 逐項 ✅／❌
| 項目 | 結果 | 依據 |
|------|------|------|
| Review 判定 | ✅ | PR-1241-review.md Review: PASS |
| Merge-guard | ✅ | pr_merge.py 合入 main 04d79a0fa10a |
| CI NOREGRESS | ✅ | run=53265394749 base=53188913091 known=0 |
| BASEFAIL | ✅ | failed=0 |
| JOB 全部 success | ✅ | changes/fmt/scripts-e2e/lint/windows-build/build-test/deps 均 success；release-bin skipped |
| 本地 build／test | － | 平台不執行本地 build／test（CI 已判定） |

## 真實輸出
```
RUN 53265394749 commit=2a2f76e33a8e614bb8693b13b82f4c376b8dbca8 branch=D-447-handoff-gap-swe-20263084
JOB changes success
JOB repeat-d197 skipped
JOB scripts-e2e success
JOB lint success
JOB build-test success
JOB fmt success
JOB deps success
JOB windows-build success
JOB release-bin skipped
BASE 53188913091 failed=0
CI NOREGRESS run=53265394749 base=53188913091 known=0
```
