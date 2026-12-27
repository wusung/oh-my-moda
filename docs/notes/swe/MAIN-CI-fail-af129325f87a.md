## 2026-12-27 swe-20262509

結果：CI run 52006853878 失敗，測試 `d198_queue_edges::shrinking_below_the_threshold_keeps_everything`（`crates/oh-my-moda-cli/tests/d198_queue_edges.rs:212`），分類「實作缺陷」。同一測試先前於 run 51454815863 失敗並結案為偶發，這是第 2 次出現，依政策不得以偶發結案，需查根因並修正。本機無負載 15 輪皆 pass，失敗僅於 CI 高負載出現。修正後本機 d198_queue_edges（15/15）、d198_queue（11/11）、d252_resize（9/9）連續通過，`cargo check --workspace --tests` 無錯誤。

根因：`bottom_bar::give_up`（終端縮到放不下底部區時）只把輸入列草稿 `content.input`（`dr`）印到對話區，沒有將其留入逐行輸出管道。`content.input` 是從 `stdin_gate` peek 載入的，內容仍殘留在 pending；但在 `give_up` 後 `fall_back` 顯示 `content.input`，若高負載下 `screen.wait("底部區已移除")` 在 `give_up` 執行前即返回，後續輸入（`aft`）與 pending 中的 `dr` 時序可能錯置，導致實際送出 `aft` 而非 `draft`，`all_user(request(3))` ≠ `["go","q1","draft"]`。

修正：新增 `bottom_bar::take_input_draft()` 取出並清空 `content.input`；在 `bar_input::Waiter::run` 中僅於 turn 期間（`BUSY == true`）將 draft 餵給編輯器，讓後續輸入能與它合併（`dr`+`aft`=`draft`）。若 `typed` 已經以 draft 開頭（來自 pending 的重複），避免重複；idle 時不取用，避免覆蓋編輯器內容（如 ↑ 取回的 `m1, m2, dr`）。

教訓：同一測試第 2 次失敗不可結案為偶發；縮放時須確認輸入列草稿在底部區與逐行模式之間不遺失；跨 crate 訪問 `bottom_bar` 內部狀態需以 `pub` API 暴露，而非 `pub(crate)`。
