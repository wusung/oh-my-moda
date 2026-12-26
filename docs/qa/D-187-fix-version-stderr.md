# D-187-fix-version-stderr QA 紀錄

## PR #845

- ✅ Review：PASS（PR-845-review.md，head 33e833c50f8c7df80a8db33bb974e52108281432；靜態審查，未執行測試）
- ✅ Merge-guard：由 pr-merge.sh 在合併前檢查，PR MERGED #845 46185a5349033de0653ee333181616ef91e343d4
- ✅ CI：`CI NOREGRESS run=51880022751 base=51872412562 known=0`

內容：D-187 修正：`--version`／`--help` 不登記工作目錄；無 HOME 不印警告（active_registry、main.rs、proc_privacy.rs 與 d187_version_quiet 測試）。

合入前退回紀錄：本 head 33e833c50f8c review PASS，審查單為 PR-845-review。

驗收：D-187 的修正，驗收由 PM 判定；v0.11.0 未出版。

使用教學：usage.md 本 PR 未改動；使用說明的更新依 PM 規定另行處理。

後續注意：1. CI 基準 34e045bcc 與合併當時 main 的產品碼相同（已核對）。2. 合入後，分支的 commit 全部已在 main 內（rev-list 0 個獨有 commit）。

對應測試報告：docs/test-reports/D-187-fix-version-stderr.md
