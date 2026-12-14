# MAIN-DIRECT-9fdbd92-fix Test Report
## Status: PASS
- Build succeeded, no errors.
- Test suite passes; baseline failure FIXED.
- Baseline: failed=1 (boot3_hooks::a4_real_git_guard_blocks_git_stash)，本次 run 已修復該測試（FIXED），known=1。

## PR #126

PR #126 (MAIN-DIRECT-9fdbd92-fix-swe-20261326，head 82610ff02221d5b464bf6e5b3a55f0189555b452) 已由 pr-merge.sh 以 merge commit 合入 main（0aa8b64e8dbb2c53aea6262ad0288e94e0203175），本機 main 已同步。

CI RUN: 49214052435, commit 82610ff02221d5b464bf6e5b3a55f0189555b452, branch MAIN-DIRECT-9fdbd92-fix-swe-20261326
JOB changes success
JOB build-test success
JOB deps success
JOB windows-build success
JOB lint success
JOB scripts-e2e success
JOB fmt success
JOB release-bin skipped
BASE: 49212380314 failed=1
BASEFAIL boot3_hooks::a4_real_git_guard_blocks_git_stash
FIXED boot3_hooks::a4_real_git_guard_blocks_git_stash
CI NOREGRESS run=49214052435 base=49212380314 known=1
Build PASS / Test PASS
