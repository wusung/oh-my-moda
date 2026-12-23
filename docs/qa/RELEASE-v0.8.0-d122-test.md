# RELEASE-v0.8.0-d122-test QA 紀錄

## PR #618

- ✅ Review：PASS（PR-618-review.md，head 1a5985684cefe2afbd10dc8a5196aafc619f0a6a；靜態審查，未執行測試）
- ✅ Merge-guard：由 pr-merge.sh 在合併前檢查，PR MERGED #618 6f45ab891c41339bcb417cd91828743f941686c5
- ✅ CI：`CI PASS 51083464101`；帶基準查詢為無基準，說明見測試報告

內容：D-122：只新增回歸測試 `d122_lost_line_after_recap.rs`（355 行、5 個情境），產品碼不變。

合入前退回紀錄：查無（合併紀錄單與本分支的 CI run 都沒有失敗）。

驗收：D-122 PASS（PM 判定，v0.8.0-rc.17）；見 docs/acceptance/D-122.md。

使用教學：docs/usage.md「互動模式連續輸入多行不再遺失（D-122）」已有，本次不改。

後續注意：無。

對應測試報告：docs/test-reports/RELEASE-v0.8.0-d122-test.md
