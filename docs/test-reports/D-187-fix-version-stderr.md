# D-187-fix-version-stderr 測試報告

## PR #845

分支 D-187-fix-version-stderr-swe-20262463，head 33e833c50f8c7df80a8db33bb974e52108281432，由 pr-merge.sh 以 merge commit 合入 main（46185a5349033de0653ee333181616ef91e343d4）。

D-187 修正：`--version`／`--help` 不登記工作目錄；無 HOME 不印警告（active_registry、main.rs、proc_privacy.rs 與 d187_version_quiet 測試）。

```
RUN 51880022751 commit=33e833c50f8c7df80a8db33bb974e52108281432 branch=D-187-fix-version-stderr-swe-20262463
JOB changes success
JOB repeat-d197 skipped
JOB scripts-e2e success
JOB lint success
JOB fmt success
JOB windows-build success
JOB deps success
JOB build-test success
JOB release-bin skipped
BASE 51872412562 failed=0
CI NOREGRESS run=51880022751 base=51872412562 known=0
```
Build PASS / Test PASS（必要 job 全部 success；沒有 FAILED，沒有 BASEFAIL）。

本機測試（PR 說明所列，收尾時未重跑）：查無（本 PR 的 CI 沒有失敗）。
