# RELEASE-v0.8.0-d128-classifier 測試報告

## PR #617

分支 RELEASE-v0.8.0-d128-classifier，head ed86d4e416b0c420b3dce83f842c81138d44fd7f，由 pr-merge.sh 以 merge commit 合入 main（7a3e6ead950802cf55fc5882ba937bfabe0aab6e）。

D-128：權限分類器的回覆去掉頭尾空白、標點與 Markdown 符號後恰為 `allow` 才放行。

```
RUN 51083317701 commit=ed86d4e416b0c420b3dce83f842c81138d44fd7f branch=RELEASE-v0.8.0-d128-classifier
JOB changes success
JOB scripts-e2e success
JOB fmt success
JOB deps success
JOB windows-build success
JOB build-test success
JOB lint success
JOB release-bin skipped
CI ERROR main 最近 100 個 push run 中沒有 aa66f6c6a828 祖先且有 build／test 結果的 run，無基準
```
`CI ERROR` 只表示收尾時已找不到可比對的基準 run，不是測試失敗。不帶基準重查同一個 run：`CI PASS 51083317701`。

Build PASS / Test PASS（build-test、windows-build 等必要 job 全部 success；沒有 FAILED，沒有 BASEFAIL）。

本機測試（PR 說明所列，收尾時未重跑）：2083 passed、0 failed、1 ignored（取自前一個 commit e9eb50cb2，最後一個 commit 只改測試等待字串）。
