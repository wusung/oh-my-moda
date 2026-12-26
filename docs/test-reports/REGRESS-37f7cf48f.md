# REGRESS-37f7cf48f 測試報告

## PR #795

分支 REGRESS-37f7cf48f-rel-swe-20262396，head 991d12e1c2aceaa4d80de78ddb5614c80dd2a81f，由 pr-merge.sh 以 merge commit 合入 main（0cc3eb8b5e6d800c10391fb2c89d9e570de3c7b9）。

回歸修正：無法解析的路徑回到一般詢問流程（PM Q2 (b)）。動到權限判定（file_gate、tool_permission、protected、scope 與 symlink 規則）。

```
RUN 51595769260 commit=991d12e1c2aceaa4d80de78ddb5614c80dd2a81f branch=REGRESS-37f7cf48f-rel-swe-20262396
JOB changes success
JOB lint success
JOB deps success
JOB scripts-e2e success
JOB build-test success
JOB fmt success
JOB windows-build success
JOB release-bin skipped
BASE 51579937785 failed=0
CI NOREGRESS run=51595769260 base=51579937785 known=0
```
Build PASS / Test PASS（必要 job 全部 success；沒有 FAILED，沒有 BASEFAIL）。

本機測試（PR 說明所列，收尾時未重跑）：查無（本分支的 CI 沒有失敗，審查也沒有退回）。

## PR #806

分支 REGRESS-37f7cf48f-rel-swe-20262407，head e21f36f21f841474a56a5c5ade2e190add6bb03b，由 pr-merge.sh 以 merge commit 合入 main（a036d9e78643529918fc4fc9a5733344974c7d90）。

回歸修正：auto 模式核准後確實移除 worktree，不需核准的動作不送分類器（權限判定與 worktree 工具，crates 相關檔案）。

```
RUN 51836477805 commit=e21f36f21f841474a56a5c5ade2e190add6bb03b branch=REGRESS-37f7cf48f-rel-swe-20262407
JOB changes success
JOB repeat-d197 skipped
JOB build-test success
JOB fmt success
JOB lint success
JOB scripts-e2e success
JOB windows-build success
JOB deps success
JOB release-bin skipped
BASE 51808031119 failed=0
CI NOREGRESS run=51836477805 base=51808031119 known=0
```
Build PASS / Test PASS（必要 job 全部 success；沒有 FAILED，沒有 BASEFAIL）。

本機測試（PR 說明所列，收尾時未重跑）：查無（最後 head e21f36f21f84 的 CI 沒有失敗）。前幾個 head（b648f4889145 CI FAIL、0d17a7af12e7 review FAIL）的退回已記錄於 handoff/REGRESS-37f7cf48f-verify-fail.md。
