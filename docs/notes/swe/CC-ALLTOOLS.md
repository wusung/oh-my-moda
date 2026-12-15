# CC-ALLTOOLS 筆記

## 2026-12-15 swe-20261413

**結果**：merge-guard FAIL。原因引用 handoff/CC-ALLTOOLS-verify-fail.md：「新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 1 …tests/acceptance/CC-ALLTOOLS.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）」。commit 2c838e2a 新增 tests/acceptance/CC-ALLTOOLS.sh，位於 merge-base(main)..HEAD；bash_lint 逐 commit 檢查 committer date ≥ 生效時間的每個 commit，單一 new-file 違規即 FAIL，歷史違規無法以後續追加刪除 commit 消除。

**根因**：驗收腳本以 .sh 新增，違反 scripts.md「撰寫新腳本：預設 Python」（2026-12-09）；且 merge-guard bash_lint 檢查整段 history 而非僅最終 tree。

**教訓**：新腳本一律寫 Python 放 scripts/py/，shebang `#!/usr/bin/env -S python3 -I`，僅用標準庫；不在 repo 新增 .sh。若 branch 上已有違規 commit，需將 history 壓成不新增 .sh 的單一 commit（reset --soft 到 merge-base 重新 commit），而非僅追加刪除 commit。

## 2026-12-15 swe-20261415

**結果**：PR #169 review agent FAIL（head cb3a4dad）：PR 夾雜大量非 CC-ALLTOOLS 的其他任務異動（引用 handoff/CC-ALLTOOLS-verify-fail.md 原文）；分支頂端 e709c3a 再新增 oh-my-moda/tests/acceptance/CC-ALLTOOLS.sh，致 merge-guard bash_lint new-file FAIL。
**根因**：merge-guard/bash_lint 逐 commit 檢查 merge-base(main)..HEAD，single new-file .sh 即 FAIL，追加刪除 commit 無法消除；推送前未以 `git diff main...HEAD --stat` 確認 tree 淨改動僅含本任務檔。
**教訓**：新腳本一律寫 Python 放 scripts/py/，repo 不新增 .sh；branch 頂端有違規 commit 時以 reset --soft 到 merge-base 重組單一不含 .sh tree 再 commit；PR 推送前以 `git diff main...HEAD --stat` 確認僅含本 Task ID 檔案。

## 2026-12-15 swe-20261418

**結果**：PR #170（head 2bc749e3）review agent FAIL，引用 handoff/CC-ALLTOOLS-verify-fail.md：“PR 夾雜大量非 CC-ALLTOOLS 的其他任務異動：docs/qa/D-020.md、docs/qa/SA-070.md、…，以及 30 多張 handoff／合併單／收尾單”。本分支自 e93b486c 未隨 main 更新，tree 與 main 對比出約 30 張他任務 handoff／docs 刪除，看似 PR 夾雜非本任務異動。
**根因**：merge-base(main, HEAD)=e93b486c，分支 tree 未包含 main 之後新增的 handoff／docs；推送前未以 `git diff main...HEAD --stat` 確認 tree 淨改動僅含 CC-ALLTOOLS 檔，直接重推。
**教訓**：推送前先 `git merge main` 使分支 tree 與 main 對齊，再以 `git diff main...HEAD --stat` 確認僅含本 Task ID 檔案；不在 repo 新增 .sh，新腳本寫 scripts/py/；PR 說明註明「不夾雜其他任務文件」。

## 2026-12-15 swe-20261419

**結果**：PR #170 合入 main 前被擋：merge-guard BASH-LINT FAIL（新增 tests/acceptance/CC-ALLTOOLS.sh new-file 違規），review agent FAIL（PR 夾雜大量非 CC-ALLTOOLS 他任務異動），且分支與 main 衝突（無開啟的 swe tab 負責）。詳 handoff/CC-ALLTOOLS-verify-fail.md。
**根因**：前輪未以 `git merge main` 讓分支 tree 與 main 對齊，tree 對比夾入約 30 張他任務 handoff／docs；commits 2c838e2／e709c3a 曾新增 .sh 腳本，bash_lint 逐 commit 檢查以單一 new-file .sh 即 FAIL。
**教訓**：推送前先 `git merge main` 解衝突，再以 `git diff main..HEAD --stat` 確認僅含本 Task ID 檔；新腳本一律寫 Python 放 scripts/py/，不新增 .sh；歷史違規 commit 需以 reset --soft 重組單一 tree，不可僅追加刪除 commit 消除。

## 2026-12-15 swe-20261420

**結果**：PR #170（head 15318e45）本機驗收全通過，引用 handoff/CC-ALLTOOLS-verify-fail.md：「crates/ 沒有任何改動（程式碼任務沒有程式碼）」、「BASH-LINT FAIL … 新增 .sh 檔（新腳本請寫 Python：scripts/py/）」、「PR 夾雜大量非 CC-ALLTOOLS 的其他任務異動」。本分支 tree 上三項均不再發生：`git diff main..HEAD --stat` 僅剩 6 個 CC-ALLTOOLS 檔；`bash_lint` → BASH-LINT OK 3；`merge-guard` → GUARD PASS（crates/ +65 −0）。
**根因**：前輪未以 `git merge main` 對齊 tree，tree 對比夾入約 30 張他任務 handoff／docs；commits 2c838e2／e709c3a 新增 tests/acceptance/CC-ALLTOOLS.sh，bash_lint 逐 commit 檢查以單一 new-file .sh 即 FAIL，追加刪除 commit 無法消除。
**教訓**：推送前先 `git merge main` 解衝突，再以 `git diff main...HEAD --stat` 確認 tree 淨改動僅含本 Task ID 檔；新腳本一律寫 Python 放 scripts/py/，不新增 .sh；歷史違規 commit 需以 reset --soft 到 merge-base 重組單一 tree。

## 2026-12-15 swe-20261424

**結果**：本地驗收：`cargo check --workspace --tests` Finished（僅預先存在警告）；`cargo test --workspace --no-fail-fast` 全數子套件 0 failed（d018 終端 echo 測試於負載下曾 flaky，與本任務檔無關且該檔未異動）；`bash_lint` → BASH-LINT OK 4；`merge-guard` → GUARD PASS CC-ALLTOOLS-qa-acceptance-sh（crates/ +65 −0）。verify-fail 列舉的三項失敗（crates/ 無程式碼、新增 .sh、夾雜他任務異動）在本分支 tree 上均不再發生。
**根因**：輪次間分支未與 main 對齊，tree 對比夾入約 30 張他任務 handoff／docs；commits 2c838e2／e709c3a 新增 tests/acceptance/CC-ALLTOOLS.sh，bash_lint 逐 commit 檢查以單一 new-file .sh 即 FAIL、無法以追加刪除 commit 消除；pm-accept 輪僅異動文件，crates/ 無程式碼觸發 merge-guard FAIL。
**教訓**：推送前先 `git merge main` 對齊並以 `git diff main...HEAD --stat` 確認僅含本 Task ID 檔案；新腳本一律寫 Python 放 scripts/py/、repo 不新增 .sh；與 main 衝突時以 merge（不 rebase）解決，再重推同一張 PR。
