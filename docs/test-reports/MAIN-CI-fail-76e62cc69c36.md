# MAIN-CI-fail-76e62cc69c36 測試報告

## PR #649

分支 MAIN-CI-fail-76e62cc69c36-swe-20262257，head 031d87e6e5faab5faaf42fffca3e27504677fbe0，由 pr-merge.sh 以 merge commit 合入 main（31c96b9da105e0c5c011b5d0a70cdce88d42a0ab）。

修正 main 的兩個 CI 失敗：權限規則判定純搬移到 `loop_/rule_decision.rs`，並配合 SA-180 的新簽名修正一處測試。

```
RUN 51148143924 commit=031d87e6e5faab5faaf42fffca3e27504677fbe0 branch=MAIN-CI-fail-76e62cc69c36-swe-20262257
JOB changes success
JOB windows-build success
JOB scripts-e2e success
JOB build-test success
JOB fmt success
JOB deps success
JOB lint success
JOB release-bin skipped
BASE 51144881388 failed=0
CI NOREGRESS run=51148143924 base=51144881388 known=0
```
Build PASS / Test PASS（必要 job 全部 success；沒有 FAILED，沒有 BASEFAIL）。

本機測試（PR 說明所列，收尾時未重跑）：`--lib --bins` 1396 passed、0 failed；整合測試有 2 項等不到輸出（d128、sa201），兩個檔各重跑 3 次都通過；CI build-test success。
