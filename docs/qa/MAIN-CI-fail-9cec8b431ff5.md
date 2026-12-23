# MAIN-CI-fail-9cec8b431ff5 QA 紀錄

## PR #679

- ✅ Review：PASS（PR-679-review.md，head 7c357ac2d95be400e16d30ec757e9ad21e9e3d12；靜態審查，未執行測試）
- ✅ Merge-guard：由 pr-merge.sh 在合併前檢查，PR MERGED #679 dd3aea5c026675bb1b00c5f668ca14e7d472d14a
- ✅ CI：`CI NOREGRESS run=51219149608 base=51217515309 known=0`

內容：修正 main 的測試編譯失敗（E0061）：`model_origins/tests.rs` 呼叫 `read_managed` 時補第三個參數（只改測試）。

合入前退回紀錄：查無（本分支的 CI run 沒有失敗，審查也沒有退回）。

驗收：不需驗收；main 是否恢復以合入後的 main CI（run 51220058492，收尾時執行中）為準，由 lead 追蹤。

使用教學：只改測試，不改 docs/usage.md。

後續注意：根因是 #643（D-141）改了函式參數，而 #644（D-113）新增的測試仍用舊參數；兩張各自通過 CI，先後合入後才編譯失敗，文字衝突檢查看不出來。

對應測試報告：docs/test-reports/MAIN-CI-fail-9cec8b431ff5.md
