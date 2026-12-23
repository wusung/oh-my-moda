# REFAC-003 測試報告

## PR #753

分支 REFAC-003-swe-20262363，head 02b6abe5e53d01f58829ddf9296b9fd6804a9665，由 pr-merge.sh 以 merge commit 合入 main（eba9116a6226bedff4ec348d8d76594c25a77b9d）。

純搬移，沒有行為改動：`oh-my-moda-config/src/settings.rs` 由 1,285 行降為 305 行，其餘依行號切到 `settings/` 下 11 個新檔（最大 198 行），對外路徑以 `pub use` 維持不變。`scripts/module-baseline.json` 只有下修與刪除。

```
RUN 51459392608 commit=02b6abe5e53d01f58829ddf9296b9fd6804a9665 branch=REFAC-003-swe-20262363
JOB changes success
JOB windows-build success
JOB deps success
JOB build-test success
JOB scripts-e2e success
JOB fmt success
JOB lint success
JOB release-bin skipped
BASE 51454815863 failed=1
BASEFAIL d198_queue_edges::shrinking_below_the_threshold_keeps_everything
FIXED d198_queue_edges::shrinking_below_the_threshold_keeps_everything
CI NOREGRESS run=51459392608 base=51454815863 known=1
```
Build PASS / Test PASS（必要 job 全部 success）。BASEFAIL 1 項是基準的既有偶發失敗（D-252），在本 PR 的 run 通過；腳本標為 FIXED，不代表已修正。

本機測試（PR 說明所列，收尾時未重跑）：併入 main 之前的樹：3,867 passed、0 failed、9 ignored，doctest 1 passed；切檔前後測試清單各 3,876 個，沒有差異。逐行核對遺失 0 行，多出 15 行（檔頭說明 11 行、`impl Settings` 外殼 4 行）。併入 main 後只跑 `cargo check --workspace --tests` 與 doctest，都通過；完整測試由 CI 執行。`MODULE-LINT OK 929`。
