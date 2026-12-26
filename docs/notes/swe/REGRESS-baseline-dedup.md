## 2026-12-26 rel-swe-20262491

結果：merge-guard 退回（REGRESS-baseline-dedup-verify-fail.md）：BASH-LINT FAIL 1，scripts/regress-acceptance.sh:116 `grep -qP` 判 tool 違規；branch 無 crates/ 異動，PR 說明未標「純設定：是」。

根因：prev 報告已列失敗不重判的判斷寫成 `grep -qP "^\| $id \| (FAIL|TIMEOUT) "`（Perl 正規表達式），觸發 scripts.md「新腳本預設 Python」下 bash_lint 的 tool 規則；PR 說明漏補純設定標記。

教訓：新增 bash 邏輯先跑 `scripts/py/bash_lint.py main HEAD`；非 crates/ 異動的任務，PR 說明補「純設定：是」；僅改本任務 regress-acceptance.sh，不碰 .github/ 與格式化。
