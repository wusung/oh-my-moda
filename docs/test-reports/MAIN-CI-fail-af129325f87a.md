# MAIN-CI-fail-af129325f87a 測試報告

## PR #889

分支 MAIN-CI-fail-af129325f87a-swe-20262509，head f03a308a69e1dcdc6c1e82b09f2cb06150d53547，由 pr-merge.sh 以 merge commit 合入 main（05c9cc61d8cf503f9c8025a840c00936c06b80a7）。

修正縮放時輸入列草稿遺失，使「dr」+「aft」合併為「draft」。`bottom_bar::give_up` 只把輸入列草稿印到對話區，未將其留入逐行輸出管道；高負載下後續輸入與 pending 中的草稿時序錯置，導致送出 aft 而非 draft。新增 `take_input_draft()` 將輸入列草稿 (content.input) 取出並清空，讓後續輸入能與它合併；將 `BUSY` 改為 `pub` 以供 `bar_input` 讀取；在 `Waiter::run` 中僅於 turn 期間（BUSY==true）將 draft 餵給編輯器。

```
RUN 52035867189 commit=f03a308a69e1dcdc6c1e82b09f2cb06150d53547 branch=MAIN-CI-fail-af129325f87a-swe-20262509
JOB changes success
JOB repeat-d197 skipped
JOB deps success
JOB lint success
JOB scripts-e2e success
JOB fmt success
JOB windows-build success
JOB build-test success
JOB release-bin skipped
BASE 52000055040 failed=0
CI NOREGRESS run=52035867189 base=52000055040 known=0
```

Build PASS / Test PASS（必要 job 全部 success；沒有 FAILED，沒有 BASEFAIL，known=0）。

本機測試（PR 說明所列，收尾時未重跑）：`cargo check --workspace--tests` 通過（僅既有警告，無錯誤）；`d198_queue_edges::shrinking_below_the_threshold_keeps_everything` 本機 15 輪連續通過；`d198_queue` 11/11、`d252_resize` 9/9 無迴歸。
