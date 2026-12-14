# QA-ACCEPTANCE-BATCH swe 筆記

## 2026-12-15 swe-20261364

**結果**：PR #146 merge-guard FAIL（head 13c12ae5），BASH-LINT FAIL：commit 52f20507 新增 8 個 .sh 驗收腳本（oh-my-moda/tests/acceptance/CC-ALLTOOLS.sh、D-019.sh、SA-060-swe-ommd-regex-defect.sh、SA-060.sh、SA-173.sh 等），bash_lint.py 逐 commit 檢查 merge-base..head，後續 commit 刪檔不消除舊 commit 的 new-file 違規。

**根因**：新驗收腳本未依 scripts.md 改寫為 Python 放 scripts/py/，且僅在最新 commit 刪檔而未重建歷史。

**教訓**：新腳本預設用 Python；已推分支若需移除 bash 違規，必須 reset 到基準並重新 commit 再經 task_pr.py 重推，不可只在最新 commit 刪檔。
