# MAIN-CI-fail-791cf033a2a2 測試報告

## PR #815

分支 MAIN-CI-fail-791cf033a2a2-swe-20262429，head 6a5e70dd650b328bdb42e519c190227eded75ff3，由 pr-merge.sh 以 merge commit 合入 main（c307e67e67a8362bf3554fce611c89b5239b3b3d）。

修正 main CI 失敗：`settings_env` 的 blocked 規則（d145_env_blocked.rs、settings_env/blocked.rs）。修正基準中的 sa050_restricted::ac050_05 失敗（本 PR 的 run 已 FIXED）。

```
RUN 51690590055 commit=6a5e70dd650b328bdb42e519c190227eded75ff3 branch=MAIN-CI-fail-791cf033a2a2-swe-20262429
JOB changes success
JOB repeat-d197 skipped
JOB scripts-e2e success
JOB deps success
JOB windows-build success
JOB lint success
JOB build-test success
JOB fmt success
JOB release-bin skipped
BASE 51681504631 failed=1
BASEFAIL sa050_restricted::ac050_05_settings_env_does_not_enable_restricted
FIXED sa050_restricted::ac050_05_settings_env_does_not_enable_restricted
CI NOREGRESS run=51690590055 base=51681504631 known=1
```
Build PASS / Test PASS（必要 job 全部 success）。BASEFAIL 1 項是基準的既有失敗，本 PR 的 run 為 FIXED。

本機測試（PR 說明所列，收尾時未重跑）：Build PASS / Test PASS（必要 job 全部 success）。BASEFAIL 1 項是基準的既有失敗（sa050_restricted::ac050_05_settings_env_does_not_enable_restricted），本 PR 的 run 為 FIXED。
