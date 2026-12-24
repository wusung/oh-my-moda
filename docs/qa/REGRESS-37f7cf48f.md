# REGRESS-37f7cf48f QA 紀錄

## PR #795

- ✅ Review：PASS（PR-795-review.md，head 991d12e1c2aceaa4d80de78ddb5614c80dd2a81f；靜態審查，未執行測試）
- ✅ Merge-guard：由 pr-merge.sh 在合併前檢查，PR MERGED #795 0cc3eb8b5e6d800c10391fb2c89d9e570de3c7b9
- ✅ CI：`CI NOREGRESS run=51595769260 base=51579937785 known=0`

內容：回歸修正：無法解析的路徑回到一般詢問流程（PM Q2 (b)）。動到權限判定（file_gate、tool_permission、protected、scope 與 symlink 規則）。

合入前退回紀錄：查無（審查 PASS，沒有退回）。

驗收：PM 已核准 Q2 (b) 的行為；驗收由 rel-pm 回歸流程判定。

使用教學：回歸修正不需要使用教學。

後續注意：1. 本 PR 合入時 v0.11.0-rc.2 的出版已在背景啟動（見收尾單），結果以 release-last.log 為準。2. 合入前核對：CI 基準 0d3c4a613 的產品碼與 main 相同（run 51595769260）。

對應測試報告：docs/test-reports/REGRESS-37f7cf48f.md
