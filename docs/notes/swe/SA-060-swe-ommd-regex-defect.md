# SA-060-swe-ommd-regex-defect swe 筆記

## 2026-12-15 swe-20261442

**結果**：退回項目。merge-guard BASH-LINT FAIL：`oh-my-moda/tests/acceptance/SA-060-swe-ommd-regex-defect.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）`（參考 handoff/SA-060-swe-ommd-regex-defect-verify-fail.md）。條件 3～4 為 skip，條件 1～2 為流程證據條件，均已滿足。

**根因**：前一輪直接以 .sh 新增驗收腳本，違反 2026-12-09 scripts.md「撰寫新腳本：預設 Python」與 bash_lint new-file 規則；bash_lint 逐 commit 檢查，新增 .sh 一律判違規，導致 PR #185 merge-guard 不過。

**教訓**：新增驗收／自動化腳本一律用 Python 3（標準庫，python3 -I）放 scripts/py/；重推前先本機跑 `python3 -I scripts/py/bash_lint.py --brief 5 merge-base main HEAD` 自檢，避免新增 .sh 進 commit。

## 2026-12-15 swe-20261445

**結果**：退回項目。review agent FAIL：`oh-my-moda/docs/acceptance/SA-060-swe-ommd-regex-defect.md` 第 13 行殘留 `<<<<<<< HEAD` 合併衝突標記未清除（參考 handoff/SA-060-swe-ommd-regex-defect-verify-fail.md 原文）；BASH-LINT FAIL 項已於 40070397 改為根目錄 scripts/py Python 腳本，與 main 內容相同，不再新增 .sh。

**根因**：merge main 解決 PR #187 與 main 衝突時，驗收文件留下未清的 `<<<<<<< HEAD` 即 commit，未乾淨即合併。

**教訓**：解決合併衝突後務必以 `grep -REn '^(<<<<<<<|=======|>>>>>>>)'` 掃描受影響檔案，確認無衝突標記殘留後再 commit。
