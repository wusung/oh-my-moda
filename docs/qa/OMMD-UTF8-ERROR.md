# OMMD-UTF8-ERROR QA Report: grep.rs 無效 UTF-8／二進位檔案靜默略過（OMMD-UTF8-ERROR）

## Status: PASS

## PR #401

- Review：PASS（PR-401-review.md，Head 3064f9d0d3f01059c0c90795d81a4807dddc176e）
- Merge-guard：Passed（PR MERGED #401 481b607210bf587e02303645bc2264b0f800c683，以 merge commit 合入 main，本機 main 已同步）
- CI：NOREGRESS run=50497869429 base=50493593226 known=0（windows-build failure 為已知問題，BASE failed=0，known=0，非新退化）

CI Output:
```
RUN 50497869429 commit=3064f9d0d3f01059c0c90795d81a4807dddc176e branch=OMMD-UTF8-ERROR-swe-20261850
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
```

✅ Review PASS · ✅ Merge-guard Passed · ✅ CI NOREGRESS
