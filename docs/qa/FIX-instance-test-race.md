# FIX-instance-test-race QA Report
## Status: PASS

## PR #354

- Review：PASS（PR-354-review.md，Head d6023a433a48a1080a155de7f03dc410321cd717）
- Merge-guard：Passed（PR MERGED #354 a45adac96ddfdb00a04f4a9d9b5adb3c617052f2，以 merge commit 合入 main，本機 main 已同步）
- CI：NOREGRESS run=50370986132 base=50362162299 known=0

CI Output:
```
RUN 50370986132 commit=d6023a433a48a1080a155de7f03dc410321cd717 branch=FIX-instance-test-race
JOB changes success
JOB scripts-e2e success
JOB lint success
JOB build-test success
JOB deps success
JOB windows-build failure
JOB fmt success
JOB release-bin skipped
BASE 50362162299 failed=0
CI NOREGRESS run=50370986132 base=50362162299 known=0
```

✅ Review PASS · ✅ Merge-guard Passed · ✅ CI NOREGRESS
