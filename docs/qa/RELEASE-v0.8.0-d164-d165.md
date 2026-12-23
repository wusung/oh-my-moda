# RELEASE-v0.8.0-d164-d165 QA 紀錄

## PR #656

- ✅ Review：PASS（PR-656-review.md，head 476c962cab81999932965be5e4f6c62c560ba90c；靜態審查，未執行測試）
- ✅ Merge-guard：由 pr-merge.sh 在合併前檢查，PR MERGED #656 ca981ca76a32d31b1c2a40a0d24188b5418ba8f1
- ✅ CI：`CI NOREGRESS run=51169475572 base=51165799716 known=0`

內容：D-164：scratchpad 免詢問改以工具與實際路徑判斷。D-165：`ommd purge` 只移除專案條目，不刪專案目錄內的檔案。

合入前退回紀錄：查無（本分支的 CI run 沒有失敗，也沒有退回紀錄）。

驗收：D-164、D-165 都是 Done。v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.4 驗收 PASS（PM 判定），見 docs/acceptance/D-164.md、docs/acceptance/D-165.md；main 歸 v0.11.0。

使用教學：docs/usage.md 的 purge 與 scratchpad 兩節已更新，本次不改。

後續注意：依 rel-triage 通知，在三線 rc 部署後才合入。`purge --all -i` 不詢問就移除 `~/.claude.json` 條目，另立 D-170。

對應測試報告：docs/test-reports/RELEASE-v0.8.0-d164-d165.md
