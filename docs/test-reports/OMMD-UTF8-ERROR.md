# OMMD-UTF8-ERROR Test Report: grep.rs 無效 UTF-8／二進位檔案靜默略過（OMMD-UTF8-ERROR）

## Status: PASS

- Build succeeded, no errors.
- Test suite passes.
- Baseline failures unchanged (failed=0)。

## PR #401

PR #401 (OMMD-UTF8-ERROR-swe-20261850，head 3064f9d0d3f01059c0c90795d81a4807dddc176e) 已由 pr-merge.sh 以 merge commit 合入 main（481b607210bf587e02303645bc2264b0f800c683），本機 main 已同步。

CI RUN: 50497869429 commit=3064f9d0d3f01059c0c90795d81a4807dddc176e branch=OMMD-UTF8-ERROR-swe-20261850
JOB changes success
JOB build-test success
JOB scripts-e2e success
JOB windows-build failure
JOB lint success
JOB fmt success
JOB deps success
JOB release-bin skipped
BASE 50493593226 failed=0
CI NOREGRESS run=50497869429 base=50493593226 known=0
Build PASS / Test PASS

## PR #472（Redo）

- 分支：`OMMD-UTF8-ERROR-swe-20261932`，head 2bda83212f7d0ee9e41b2e5d03abb31b8867555f
- merge：b95407b98b51baebd7112ea925833464d9898c7b（pr_merge.py）

```
RUN 50566813119 commit=2bda83212f7d0ee9e41b2e5d03abb31b8867555f branch=OMMD-UTF8-ERROR-swe-20261932
JOB changes success
JOB windows-build success
JOB lint success
JOB fmt success
JOB build-test success
JOB scripts-e2e success
JOB deps success
JOB release-bin skipped
BASE 50565125846 failed=0
CI NOREGRESS run=50566813119 base=50565125846 known=0
```

- build-test：✅ success（agent tool::grep 14 項，含新增 Latin-1、目錄混合、二進位 note、不可讀檔 4 項）。
- 其餘 job 全部 success。
- Build PASS / Test PASS
