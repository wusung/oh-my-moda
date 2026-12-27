# MAIN-CI-fail-af129325f87a QA 紀錄

## PR #889

- ✅ Review：PASS（PR-889-review.md，head f03a308a69e1dcdc6c1e82b09f2cb06150d53547；靜態審查，未自行執行 cargo）
- ✅ Merge-guard：由 pr-merge.sh 在合併前檢查，PR MERGED #889 05c9cc61d8cf503f9c8025a840c00936c06b80a7
- ✅ CI：`CI NOREGRESS run=52035867189 base=52000055040 known=0`

內容：修正縮放時輸入列草稿遺失，使「dr」+「aft」合併為「draft」。新增 `bottom_bar::take_input_draft()` 取出並清空 `content.input`，讓縮放時的輸入列草稿留入逐行輸出管道；將 `BUSY` 改為 `pub` 供 `bar_input.rs` 讀取；在 `Waiter::run` 中僅於 turn 期間（`BUSY == true`）將 draft 餵給編輯器；若 typed 已經以 draft 開頭（來自 pending 的重複）避免重複；idle 時不取用，避免覆蓋編輯器內容（如 ↑ 取回的 m1, m2, dr）。

合入前退回紀錄：CI FAIL（run 52019063067 或相關，d198_queue_edges::shrinking_below_the_threshold_keeps_everything 失敗，分類為實作缺陷）。修正後重推，CI 通過。

驗收：已達所有驗收條件。`cargo check --workspace --tests` 通過（僅既有警告，無錯誤）；`d198_queue_edges::shrinking_below_the_threshold_keeps_everything` 本機 15 輪連續通過；`d198_queue` 11/11、`d252_resize` 9/9 無迴歸；CI build-test 以 `cargo nextest --workspace --no-fail-fast` 實際判定為最終標準（CI 已通過）。

使用教學：無（本 PR 僅底部列輸入列草稿處理的內部行為修正，無新增使用者入口，故 docs/usage.md 不新增教學）。

備註：
- `give_up` 若先於 `take_input_draft` 執行，會把草稿印進對話區，之後同一草稿又 prepend 進 pending 並送出為 `draft`；對話區殘留「dr」為既有行為保留，屬高負載時序邊界，非本 PR 回歸，不列為 FAIL，以 CI 最終判定為準（列於 PR-889-review.md 備註）。
- 本任務未引用 REQ 編號，無需對照需求文件。

對應測試報告：docs/test-reports/MAIN-CI-fail-af129325f87a.md
