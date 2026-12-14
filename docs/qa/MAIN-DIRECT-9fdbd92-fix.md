# MAIN-DIRECT-9fdbd92-fix QA Report
## Status: PASS

## PR #126

- Review：PASS（PR-126-review.md，head 82610ff02221d5b464bf6e5b3a55f0189555b452）
- Merge-guard：Passed（PR MERGED #126 0aa8b64e8dbb2c53aea6262ad0288e94e0203175）
- CI：NOREGRESS run=49214052435 base=49212380314 known=1

CI Output:
```
RUN 49214052435 commit=82610ff02221d5b464bf6e5b3a55f0189555b452 branch=MAIN-DIRECT-9fdbd92-fix-swe-20261326
JOB changes success
JOB build-test success
JOB deps success
JOB windows-build success
JOB lint success
JOB scripts-e2e success
JOB fmt success
JOB release-bin skipped
BASE 49212380314 failed=1
BASEFAIL boot3_hooks::a4_real_git_guard_blocks_git_stash
FIXED boot3_hooks::a4_real_git_guard_blocks_git_stash
CI NOREGRESS run=49214052435 base=49212380314 known=1
```
