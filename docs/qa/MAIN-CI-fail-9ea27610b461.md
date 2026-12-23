# MAIN-CI-fail-9ea27610b461 QA 紀錄

## PR #672

- ✅ Review：PASS（PR-672-review.md，head 8590022515bd5cbc47200bdbaa86c3f07e26c3c2；靜態審查，未執行測試）
- ✅ Merge-guard：由 pr-merge.sh 在合併前檢查，PR MERGED #672 f06d958c09fceafc5fa6d4412930b33cf23505d2
- ✅ CI：`CI NOREGRESS run=51205160677 base=51201849568 known=5`

內容：`d052_mcp_session_load` 改比對新的「工具不存在」訊息（只改測試）。

合入前退回紀錄：查無（本分支的 CI run 沒有失敗，審查也沒有退回）。

驗收：不需驗收；5 項失敗已在本 PR 的 CI 顯示 FIXED。

使用教學：只改測試，不改 docs/usage.md。

後續注意：`tests/acceptance/D-052.sh` 第 117 行仍比對舊訊息，對含 D-065 的版本會誤判失敗，需另開單更新。

對應測試報告：docs/test-reports/MAIN-CI-fail-9ea27610b461.md
