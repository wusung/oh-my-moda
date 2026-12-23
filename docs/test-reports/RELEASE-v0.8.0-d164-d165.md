# RELEASE-v0.8.0-d164-d165 測試報告

## PR #656

分支 RELEASE-v0.8.0-d164-d165，head 476c962cab81999932965be5e4f6c62c560ba90c，由 pr-merge.sh 以 merge commit 合入 main（ca981ca76a32d31b1c2a40a0d24188b5418ba8f1）。

D-164：scratchpad 免詢問改以工具與實際路徑判斷。D-165：`ommd purge` 只移除專案條目，不刪專案目錄內的檔案。

```
RUN 51169475572 commit=476c962cab81999932965be5e4f6c62c560ba90c branch=RELEASE-v0.8.0-d164-d165
JOB changes success
JOB deps success
JOB build-test success
JOB fmt success
JOB windows-build success
JOB scripts-e2e success
JOB lint success
JOB release-bin skipped
BASE 51165799716 failed=0
CI NOREGRESS run=51169475572 base=51165799716 known=0
```
Build PASS / Test PASS（必要 job 全部 success；沒有 FAILED，沒有 BASEFAIL）。

本機測試（PR 說明所列，收尾時未重跑）：相關測試全部通過（scratchpad 單元 14、d164 整合 13、purge 單元 10、purge 整合 14）；`D-164.sh` 41 PASS、`D-165.sh` 36 PASS。沒有在本機跑完整測試，以 CI 為準。
