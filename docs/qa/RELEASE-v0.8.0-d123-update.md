# RELEASE-v0.8.0-d123-update QA 紀錄

## PR #628

- ✅ Review：PASS（PR-628-review.md，head a53c7feb5112c856c937aabb0bbdb5211a45257e；靜態審查，未執行測試）
- ✅ Merge-guard：由 pr-merge.sh 在合併前檢查，PR MERGED #628 b52b36ea99774400e1d29a926504bb418d5dd4d8
- ✅ CI：`CI NOREGRESS run=51096126962 base=51087367948 known=0`

內容：D-123（REQ-072 第一階段）：移除不存在的預設更新主機，新檔保留執行權限，版本依 SemVer 比較，下載不設總時間上限。

合入前退回紀錄：查無（合併紀錄單與本分支的 CI run 都沒有失敗）。

驗收：D-123 PASS（PM 判定）：v0.8.0-rc.17、v0.9.0-rc.7、v0.10.0-rc.3；見 docs/acceptance/D-123.md。

使用教學：docs/usage.md 的 update／upgrade 章節已有 D-123 說明與舊版警告，本次不改。

後續注意：下載中按 Ctrl+C 會留下暫存檔，PM 已另立 D-143。Windows 替換分支本機未測，CI windows-build success。

對應測試報告：docs/test-reports/RELEASE-v0.8.0-d123-update.md
