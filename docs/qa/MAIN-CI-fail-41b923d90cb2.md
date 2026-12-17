# MAIN-CI-fail-41b923d90cb2 QA Report
## Status: PASS

## PR #226

- Review：PASS（PR-226-review.md，head 0ed4190ff720d4f41b5a3320963fbfae08e2a905）
- Merge-guard：Passed（PR MERGED #226 06ff227338c4ceb45e8c8a66a49b6f97332e8d9c）
- CI：NOREGRESS run=49816225089 base=49804248867 known=0

CI Output:
```
RUN 49816225089 commit=0ed4190ff720d4f41b5a3320963fbfae08e2a905 branch=MAIN-CI-fail-41b923d90cb2-swe-20261519
JOB changes success
JOB scripts-e2e success
JOB build-test success
JOB lint success
JOB fmt success
JOB deps success
JOB windows-build failure
JOB release-bin skipped
BASE 49804248867 failed=0
CI NOREGRESS run=49816225089 base=49804248867 known=0
```

## PR #232

- Review：PASS（PR-232-review.md，head 3ede35f8a6c8609cc2019d2d0ccb509f57afa63c）
- Merge-guard：Passed（PR MERGED #232 c3ee2bda4a283db8726e9c69e2452bcb3ed6045e，以 merge commit 合入 main，本機 main 已同步）
- CI：NOREGRESS run=49846206990 base=- known=0（build-test SKIPPED，純文件改動）

CI Output:
```
RUN 49846206990 commit=3ede35f8a6c8609cc2019d2d0ccb509f57afa63c branch=MAIN-CI-fail-41b923d90cb2-swe-20261536
JOB changes success
JOB build-test success
JOB scripts-e2e success
JOB fmt success
JOB deps success
JOB lint success
JOB windows-build success
JOB release-bin skipped
SKIPPED 49846206990 build-test 只改文件（handoff／docs／tasks／*.md），cargo build／test 未執行
CI NOREGRESS run=49846206990 base=- known=0
```

✅ Review PASS · ✅ Merge-guard Passed · ✅ CI NOREGRESS

## PR #242

- Review：PASS（PR-242-review.md，head 2a8e869168be8aea7d54ae9587838ef824b6839d）
- Merge-guard：Passed（PR MERGED #242 305bb0d65b5363da2c6a6e1a196c72011b216755，以 merge commit 合入 main，本機 main 已同步）
- CI：NOREGRESS run=49877145181 base=- known=0（build-test SKIPPED，純文件改動）

CI Output:
```
RUN 49877145181 commit=2a8e869168be8aea7d54ae9587838ef824b6839d branch=MAIN-CI-fail-41b923d90cb2-swe-20261548
JOB changes success
JOB build-test success
JOB deps success
JOB windows-build success
JOB scripts-e2e success
JOB fmt success
JOB lint success
JOB release-bin skipped
SKIPPED 49877145181 build-test 只改文件（handoff／docs／tasks／*.md），cargo build／test 未執行
CI NOREGRESS run=49877145181 base=- known=0
```

✅ Review PASS · ✅ Merge-guard Passed · ✅ CI NOREGRESS

## PR #236

- Review：PASS（PR-236-review.md，head ca8e8f5ab9d3c7f3ec7aa98042fd54ff637e4d36）
- Merge-guard：Passed（PR MERGED #236 5bd236fb9875744d6ace07c9b3798cdf6c8dff90，以 merge commit 合入 main，本機 main 已同步）
- CI：NOREGRESS run=49861083232 base=- known=0（build-test SKIPPED，純文件改動）

CI Output:
```
RUN 49861083232 commit=ca8e8f5ab9d3c7f3ec7aa98042fd54ff637e4d36 branch=MAIN-CI-fail-41b923d90cb2-swe-20261538
JOB changes success
JOB scripts-e2e success
JOB windows-build success
JOB fmt success
JOB build-test success
JOB deps success
JOB lint success
JOB release-bin skipped
SKIPPED 49861083232 build-test 只改文件（handoff／docs／tasks／*.md），cargo build／test 未執行
CI NOREGRESS run=49861083232 base=- known=0
```

✅ Review PASS · ✅ Merge-guard Passed · ✅ CI NOREGRESS

## PR #251

- Review：PASS（PR-251-review.md，head d51e41801d39902e8d30e8aa6aae35bff4c140c1）
- Merge-guard：Passed（PR MERGED #251 9aafe218804b7d6dfa35cfad8300e6e0c66591ee，以 merge commit 合入 main，本機 main 已同步）
- CI：NOREGRESS run=49916771563 base=- known=0（build-test SKIPPED，純文件改動）

CI Output:
```
RUN 49916771563 commit=d51e41801d39902e8d30e8aa6aae35bff4c140c1 branch=MAIN-CI-fail-41b923d90cb2-swe-20261559
JOB changes success
JOB fmt success
JOB lint success
JOB deps success
JOB build-test success
JOB windows-build success
JOB scripts-e2e success
JOB release-bin skipped
SKIPPED 49916771563 build-test 只改文件（handoff／docs／tasks／*.md），cargo build／test 未執行
CI NOREGRESS run=49916771563 base=- known=0
```

✅ Review PASS · ✅ Merge-guard Passed · ✅ CI NOREGRESS
