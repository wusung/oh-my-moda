# REFAC-003 QA 紀錄

## PR #753

- ✅ Review：PASS（PR-753-review.md，head 02b6abe5e53d01f58829ddf9296b9fd6804a9665；靜態審查，未執行測試）
- ✅ Merge-guard：由 pr-merge.sh 在合併前檢查，PR MERGED #753 eba9116a6226bedff4ec348d8d76594c25a77b9d
- ✅ CI：`CI NOREGRESS run=51459392608 base=51454815863 known=1`

內容：純搬移，沒有行為改動：`oh-my-moda-config/src/settings.rs` 由 1,285 行降為 305 行，其餘依行號切到 `settings/` 下 11 個新檔（最大 198 行），對外路徑以 `pub use` 維持不變。`scripts/module-baseline.json` 只有下修與刪除。

合入前退回紀錄：查無（本分支的 CI run 沒有失敗，審查也沒有退回）。

驗收：純搬移，沒有產品行為需在 rc 驗收；狀態由 PM 判定。

使用教學：不需要：沒有行為改動。

後續注意：(1) swe 讀碼發現、未實測，待 lead 決定是否開單：`from_file.rs` 的 `parse_tools_value` 切分 `tools` 字串時沒有處理括號，與 `deserialize_tools` 不同；搬移前就有。(2) `fallback.rs` 的 `parse_fallback_model_flag` 有多餘的 `mut`，為既有警告。(3) CI 的基準 run 51454815863 有 1 項既有偶發失敗（D-252），本 PR 的 run 通過，不代表已修正。

對應測試報告：docs/test-reports/REFAC-003.md
