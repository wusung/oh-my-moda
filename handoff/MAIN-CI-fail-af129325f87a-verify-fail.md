**Task ID:** MAIN-CI-fail-af129325f87a
**失敗項目：** CI FAIL（run 52006853878，commit af129325f87a），d198_queue_edges::shrinking_below_the_threshold_keeps_everything
**失敗測試：** crates/oh-my-moda-cli/tests/d198_queue_edges.rs:212 shrinking_below_the_threshold_keeps_everything

**原因（ci-result.sh + git log 分析）：**
> JOB build-test failure
> FAILED d198_queue_edges::shrinking_below_the_threshold_keeps_everything
> CI FAIL 52006853878 tests=1 d198_queue_edges::shrinking_below_the_threshold_keeps_everything

上次綠 40409796c318 → 失敗 af129325f87a 之間無 crates/ 程式碼變動（`git diff --stat` 空白）。D-252 修正（471e97869）同時是兩者的 ancestor。同一測試先前於 run 51454815863（MAIN-CI-fail-d876679b6673）失敗並已結案為偶發，D-252 已合入 main。這是第 2 次出現，依新政策（同一測試第 2 次不得以偶發結案）需查根因。D-252 的縮放重繪修正可能未涵蓋所有路徑，或測試本身仍有時序殘餘。

**建議修正點：** 調查 `crates/oh-my-moda-cli/tests/d198_queue_edges.rs:212` 與 `crates/oh-my-moda-cli/src/bottom_bar/`、`crates/oh-my-moda-cli/src/interactive/queued.rs` 的縮放重繪時序；重現失敗條件、加入可控制同步點，修正後高負載下連續通過。本機先跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 都通過後 commit，CI 仍為最終判定。只修本任務的問題。

**分類：** 實作缺陷
