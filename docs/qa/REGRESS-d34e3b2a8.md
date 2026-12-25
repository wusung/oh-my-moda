# REGRESS-d34e3b2a8 QA 紀錄

## PR #819

- ✅ Review：PASS（PR-819-review.md，head 83faaa5c7d9ef16b9da3e07c9292635660030be0；靜態審查，未執行測試）
- ✅ Merge-guard：由 pr-merge.sh 在合併前檢查，PR MERGED #819 a72de298b1b9d443056c277410530cadb94aca79
- ✅ CI：`CI NOREGRESS run=51778408464 base=51767014661 known=0`

內容：accept-program 受理時間改毫秒精度，同秒受理的排序確定（回歸修正）。修改 accept_program.rs 與其測試。

合入前退回紀錄：查無（本 head 審查 PASS，沒有退回）。

驗收：回歸修正，驗收由 PM 判定；v0.11.0 未出版。

使用教學：本 PR 無使用者入口的新增，不需教學。

後續注意：1. CI 基準 9af533343 與合併當時 main 的產品碼相同（已核對）。2. 合入後，分支的 commit 全部已在 main 內（rev-list 0 個獨有 commit）。3. 另有 REGRESS-d34e3b2a8-rel-swe-20262442 的 worktree，屬於不同分支，本收尾未動。

對應測試報告：docs/test-reports/REGRESS-d34e3b2a8.md
