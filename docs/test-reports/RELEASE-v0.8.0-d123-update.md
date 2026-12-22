# RELEASE-v0.8.0-d123-update 測試報告

## PR #628

分支 RELEASE-v0.8.0-d123-update，head a53c7feb5112c856c937aabb0bbdb5211a45257e，由 pr-merge.sh 以 merge commit 合入 main（b52b36ea99774400e1d29a926504bb418d5dd4d8）。

D-123（REQ-072 第一階段）：移除不存在的預設更新主機，新檔保留執行權限，版本依 SemVer 比較，下載不設總時間上限。

```
RUN 51096126962 commit=a53c7feb5112c856c937aabb0bbdb5211a45257e branch=RELEASE-v0.8.0-d123-update
JOB changes success
JOB scripts-e2e success
JOB build-test success
JOB fmt success
JOB lint success
JOB deps success
JOB windows-build success
JOB release-bin skipped
BASE 51087367948 failed=0
CI NOREGRESS run=51096126962 base=51087367948 known=0
```
Build PASS / Test PASS（build-test、windows-build 等必要 job 全部 success；沒有 FAILED，沒有 BASEFAIL）。

本機測試（PR 說明所列，收尾時未重跑）：2113 passed、1 failed、1 ignored（873159652，程式碼與 head 相同）。失敗的是 D-112 的 `second_sigint_ends_process_and_kills_interrupt_hook`，單獨重跑該測試檔 7 passed、0 failed；CI 該項通過。
