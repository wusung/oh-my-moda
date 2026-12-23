# MAIN-CI-fail-9cec8b431ff5 測試報告

## PR #679

分支 MAIN-CI-fail-9cec8b431ff5-swe-20262301，head 7c357ac2d95be400e16d30ec757e9ad21e9e3d12，由 pr-merge.sh 以 merge commit 合入 main（dd3aea5c026675bb1b00c5f668ca14e7d472d14a）。

修正 main 的測試編譯失敗（E0061）：`model_origins/tests.rs` 呼叫 `read_managed` 時補第三個參數（只改測試）。

```
RUN 51219149608 commit=7c357ac2d95be400e16d30ec757e9ad21e9e3d12 branch=MAIN-CI-fail-9cec8b431ff5-swe-20262301
JOB changes success
JOB lint success
JOB fmt success
JOB build-test success
JOB deps success
JOB scripts-e2e success
JOB windows-build success
JOB release-bin skipped
BASE 51217515309 failed=0
CI NOREGRESS run=51219149608 base=51217515309 known=0
```
Build PASS / Test PASS（必要 job 全部 success；沒有 FAILED，沒有 BASEFAIL）。

本機測試（PR 說明所列，收尾時未重跑）：未在本機編譯或執行，由 CI 判定。
