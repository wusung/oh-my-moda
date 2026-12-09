**失敗項目：** CI scripts-e2e 失敗（unexecuted-cmd-guard 10 項失敗）
**真實輸出：**
RUN 48196982179 commit=df2d4ec21ddea4de888bad3566e06aec41a29936 branch=batch-20261209-0829
JOB runner-check success
JOB windows-build failure
JOB build-test success
JOB lint success
JOB deps success
JOB scripts-e2e failure
BIN OK /home/ubuntu/.cache/oh-my-moda/ci-bin/batch-20261209-0829/ommd
CI FAIL 48196982179 job=scripts-e2e
**建議修正點：** 檢查 render.rs 中助手回應前綴的變更（由「= 」改為「● 」）是否影響未執行指令偵測邏輯，或檢查 ci.yml 中的 jq 安裝是否正確。
## 重驗：批次 20261209-0829 合併（batch-merge.sh，2026-12-09 08:29:??）
**分類：** 實作缺陷
- 分支：FIX-LOOP-TEST-FAILURES-001-coord
- 失敗：scripts-e2e job 失敗，unexecuted-cmd-guard 10 項失敗
