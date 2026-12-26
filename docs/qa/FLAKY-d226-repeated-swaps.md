# FLAKY-d226-repeated-swaps QA 紀錄

## PR #838

- ✅ Review：PASS（PR-838-review.md，head f62b1251aba7a9474bd86cd0a08a91f557a10be1；靜態審查，未執行測試）
- ✅ Merge-guard：由 pr-merge.sh 在合併前檢查，PR MERGED #838 d54fc0a4bb9f4a68382599b1d9817aedff0d470c
- ✅ CI：`CI NOREGRESS run=51840020134 base=51808031119 known=0`

內容：`d226_sandbox_links::repeated_swaps_never_reach_another_session` 偶發失敗修正。變更僅限 `crates/oh-my-moda-cli/tests/d226_sandbox_links.rs`：背景換連結迴圈改為 `while [ ! -e done ]`，以 `finish()` 寫入的 `done` 停止；新增 `hold_waiting`（`hold` 結尾加 `wait`），只供此測試使用；產品碼未改。

合入前退回紀錄：查無（本分支的 CI run 沒有失敗，審查也沒有退回）。

驗收：In Progress，歸 v0.11.0。測試端修正，無新增使用者入口功能，故 docs/usage.md 不新增教學；changelog 不改（只由 PM 寫）。

使用教學：無（本 PR 僅修改測試檔，無使用者入口功能）。

後續注意：審查備註：根因（收尾時迴圈與還原競爭）是推論，PR 說明未附直接證據；若同一斷言再失敗，需重查根因，含產品端還原邏輯。`d114_git_matrix` 兩項單獨重跑仍失敗且未在 base 上對照，本 PR 未改該檔，由 CI 判定，必要時另開任務查證。

對應測試報告：docs/test-reports/FLAKY-d226-repeated-swaps.md
