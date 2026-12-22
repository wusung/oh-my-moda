# MAIN-CI-fail-78fb153c319f QA Report: 修正 autocompact 設定寫入驗證測試的鍵名不一致

## Status: PASS

## PR #368

- Review：PASS（PR-368-review.md，Head e490eacd1100f3c7609fdb9abe4af8fe100b1114）
- Merge-guard：Passed（PR MERGED #368 7476e7acc4c3d90505cfc8b7375d3ce1a34e8d6e，以 merge commit 合入 main，本機 main 已同步）
- CI：NOREGRESS run=50436964130 base=50433951854 known=0

CI Output:
```
RUN 50436964130 commit=e490eacd1100f3c7609fdb9abe4af8fe100b1114 branch=MAIN-CI-fail-78fb153c319f-swe-20261797
JOB changes success
JOB deps success
JOB lint success
JOB fmt success
JOB scripts-e2e success
JOB windows-build failure
JOB build-test success
JOB release-bin skipped
BASE 50433951854 failed=0
CI NOREGRESS run=50436964130 base=50433951854 known=0
```

✅ Review PASS · ✅ Merge-guard Passed · ✅ CI NOREGRESS
