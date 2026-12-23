# RELEASE-v0.10.0-d137-test QA 紀錄

## PR #669

- ✅ Review：PASS（PR-669-review.md，head fce29da2c9abb764714e823c91c96091b88c0304；靜態審查，未執行測試）
- ✅ Merge-guard：由 pr-merge.sh 在合併前檢查，PR MERGED #669 30cd98c3069d334d981ccf28578a11bc4e9cd5c7
- ✅ CI：`CI NOREGRESS run=51198011803 base=51195588525 known=0`

內容：D-137、SA-043 的測試補強併回 main（只改 3 個測試檔）。

合入前退回紀錄：查無（本分支的 CI run 沒有失敗，審查也沒有退回）。

驗收：只改測試，不需部署驗收；歸 v0.11.0。

使用教學：只改測試，不改 docs/usage.md。

後續注意：分支名會被 v0.10.0 以上各線挑回，因此在出版 hold 期間合入，須由 PM 改歸 v0.11.0。

對應測試報告：docs/test-reports/RELEASE-v0.10.0-d137-test.md
