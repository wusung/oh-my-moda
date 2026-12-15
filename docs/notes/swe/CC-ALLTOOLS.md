# CC-ALLTOOLS 筆記

## 2026-12-15 swe-20261413

**結果**：merge-guard FAIL。原因引用 handoff/CC-ALLTOOLS-verify-fail.md：「新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 1 …tests/acceptance/CC-ALLTOOLS.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）」。commit 2c838e2a 新增 tests/acceptance/CC-ALLTOOLS.sh，位於 merge-base(main)..HEAD；bash_lint 逐 commit 檢查 committer date ≥ 生效時間的每個 commit，單一 new-file 違規即 FAIL，歷史違規無法以後續追加刪除 commit 消除。

**根因**：驗收腳本以 .sh 新增，違反 scripts.md「撰寫新腳本：預設 Python」（2026-12-09）；且 merge-guard bash_lint 檢查整段 history 而非僅最終 tree。

**教訓**：新腳本一律寫 Python 放 scripts/py/，shebang `#!/usr/bin/env -S python3 -I`，僅用標準庫；不在 repo 新增 .sh。若 branch 上已有違規 commit，需將 history 壓成不新增 .sh 的單一 commit（reset --soft 到 merge-base 重新 commit），而非僅追加刪除 commit。
