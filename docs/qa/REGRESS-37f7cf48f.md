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

## PR #806

- ✅ Review：PASS（PR-806-review.md，head e21f36f21f841474a56a5c5ade2e190add6bb03b；靜態審查，未執行測試）
- ✅ Merge-guard：由 pr-merge.sh 在合併前檢查，PR MERGED #806 a036d9e78643529918fc4fc9a5733344974c7d90
- ✅ CI：`CI NOREGRESS run=51836477805 base=51808031119 known=0`

內容：回歸修正：auto 模式核准後確實移除 worktree，不需核准的動作不送分類器（權限判定與 worktree 工具，crates 相關檔案）。

合入前退回紀錄：本 head e21f36f21f84 review PASS，審查單為 PR-806-review。

驗收：回歸修正，驗收由 rel-pm 回歸流程判定；v0.11.0 未出版。

使用教學：本 PR 無使用者入口的新增，不需教學。

後續注意：1. CI 基準 8f095db24 與合併當時 main 的產品碼相同（已核對）。2. 合入後，分支的 commit 全部已在 main 內（rev-list 0 個獨有 commit）。

對應測試報告：docs/test-reports/REGRESS-37f7cf48f.md
