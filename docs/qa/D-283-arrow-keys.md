# D-283-arrow-keys QA 紀錄

## PR #800

- ✅ Review：PASS（PR-800-review.md，head a3f4a0b994dce30de3c74dd7389d8aa69d0ad0a8；靜態審查，未執行測試）
- ✅ Merge-guard：由 pr-merge.sh 在合併前檢查，PR MERGED #800 3a5bb9e72f60db2a6c0557cee517978312ca33c8
- ✅ CI：`CI NOREGRESS run=51825242278 base=51808031119 known=0`

內容：方向鍵輸入（stdin_gate 與 prompt、answer 相關）；同時更新 AGENTS.md、roles.md、tasks/coordinator.md 的相關說明。

合入前退回紀錄：本 head a3f4a0b99 review PASS，審查單為 PR-800-review。

驗收：D-283-arrow-keys 歸 v0.12.0 開放線，驗收由 PM 判定；v0.11.0 未出版。

使用教學：usage.md 本 PR 未改動；使用說明的更新依 PM 規定另行處理。

後續注意：1. CI 基準 2546aefd1 與合併當時 main 的產品碼相同（已核對）。2. 合入後，分支的 commit 全部已在 main 內（rev-list 0 個獨有 commit）。

對應測試報告：docs/test-reports/D-283-arrow-keys.md
