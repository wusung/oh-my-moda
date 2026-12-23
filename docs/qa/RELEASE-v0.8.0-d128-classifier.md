# RELEASE-v0.8.0-d128-classifier QA 紀錄

## PR #617

- ✅ Review：PASS（PR-617-review.md，head ed86d4e416b0c420b3dce83f842c81138d44fd7f；靜態審查，未執行測試）
- ✅ Merge-guard：由 pr-merge.sh 在合併前檢查，PR MERGED #617 7a3e6ead950802cf55fc5882ba937bfabe0aab6e
- ✅ CI：`CI PASS 51083317701`；帶基準查詢為無基準，說明見測試報告

內容：D-128：權限分類器的回覆去掉頭尾空白、標點與 Markdown 符號後恰為 `allow` 才放行。

合入前退回紀錄：查無（合併紀錄單與本分支的 CI run 都沒有失敗）。

驗收：D-128 PASS（PM 判定）：v0.8.0-rc.17、v0.9.0-rc.7、v0.10.0-rc.2，v0.10.0-rc.3 重驗亦 PASS；見 docs/acceptance/D-128.md。

使用教學：docs/usage.md「auto mode 分類器必須明確回覆 allow 才放行（D-128）」已有，本次不改。

後續注意：review 指出本 PR 之後空白回覆仍會放行（D-125）；已由 PR #611（c597a61b9dd7）合入 main 修正。

對應測試報告：docs/test-reports/RELEASE-v0.8.0-d128-classifier.md
