# MAIN-CI-fail-791cf033a2a2 QA 紀錄

## PR #815

- ✅ Review：PASS（PR-815-review.md，head 6a5e70dd650b328bdb42e519c190227eded75ff3；靜態審查，未執行測試）
- ✅ Merge-guard：由 pr-merge.sh 在合併前檢查，PR MERGED #815 c307e67e67a8362bf3554fce611c89b5239b3b3d
- ✅ CI：`CI NOREGRESS run=51690590055 base=51681504631 known=1`

內容：修正 main CI 失敗：`settings_env` 的 blocked 規則（d145_env_blocked.rs、settings_env/blocked.rs）。修正基準中的 sa050_restricted::ac050_05 失敗（本 PR 的 run 已 FIXED）。

合入前退回紀錄：查無（審查 PASS，沒有退回）。

驗收：修正 main CI，不影響 v0.11.0 出版判定；驗收由 PM 判定。

使用教學：本 PR 無使用者入口的新增，不需教學。

後續注意：1. 合入前的 CI 基準 854bc1c2d 與目前 main 的產品碼相同（已核對）。2. 本 PR 合入後，分支的 commit 全部已在 main 內（merge main 的分支，無獨有 commit）。

對應測試報告：docs/test-reports/MAIN-CI-fail-791cf033a2a2.md
