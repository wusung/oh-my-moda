# RELEASE-v0.8.0-d122-test 測試報告

## PR #618

分支 RELEASE-v0.8.0-d122-test，head 1a5985684cefe2afbd10dc8a5196aafc619f0a6a，由 pr-merge.sh 以 merge commit 合入 main（6f45ab891c41339bcb417cd91828743f941686c5）。

D-122：只新增回歸測試 `d122_lost_line_after_recap.rs`（355 行、5 個情境），產品碼不變。

```
RUN 51083464101 commit=1a5985684cefe2afbd10dc8a5196aafc619f0a6a branch=RELEASE-v0.8.0-d122-test
JOB changes success
JOB windows-build success
JOB fmt success
JOB build-test success
JOB scripts-e2e success
JOB deps success
JOB lint success
JOB release-bin skipped
CI ERROR main 最近 100 個 push run 中沒有 aa66f6c6a828 祖先且有 build／test 結果的 run，無基準
```
`CI ERROR` 只表示收尾時已找不到可比對的基準 run，不是測試失敗。不帶基準重查同一個 run：`CI PASS 51083464101`。

Build PASS / Test PASS（build-test、windows-build 等必要 job 全部 success；沒有 FAILED，沒有 BASEFAIL）。

本機測試（PR 說明所列，收尾時未重跑）：`d122_lost_line_after_recap` 5 passed、0 failed，連跑 3 次（取自前一個 commit 062bb7fc1）；沒有跑完整測試，以 CI 為準。
