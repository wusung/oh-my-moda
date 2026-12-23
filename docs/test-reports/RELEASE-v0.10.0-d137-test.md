# RELEASE-v0.10.0-d137-test 測試報告

## PR #669

分支 RELEASE-v0.10.0-d137-test，head fce29da2c9abb764714e823c91c96091b88c0304，由 pr-merge.sh 以 merge commit 合入 main（30cd98c3069d334d981ccf28578a11bc4e9cd5c7）。

D-137、SA-043 的測試補強併回 main（只改 3 個測試檔）。

```
RUN 51198011803 commit=fce29da2c9abb764714e823c91c96091b88c0304 branch=RELEASE-v0.10.0-d137-test
JOB changes success
JOB scripts-e2e success
JOB deps success
JOB windows-build success
JOB build-test success
JOB fmt success
JOB lint success
JOB release-bin skipped
BASE 51195588525 failed=0
CI NOREGRESS run=51198011803 base=51195588525 known=0
```
Build PASS / Test PASS（必要 job 全部 success；沒有 FAILED，沒有 BASEFAIL）。

本機測試（PR 說明所列，收尾時未重跑）：`auth_status`、agent `auth::`、`d137_mcp_project_approval` 全過；完整測試由 CI 執行。
