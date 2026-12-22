# MAIN-CI-fail-76e62cc69c36 QA 紀錄

## PR #649

- ✅ Review：PASS（PR-649-review.md，head 031d87e6e5faab5faaf42fffca3e27504677fbe0；靜態審查，未執行測試）
- ✅ Merge-guard：由 pr-merge.sh 在合併前檢查，PR MERGED #649 31c96b9da105e0c5c011b5d0a70cdce88d42a0ab
- ✅ CI：`CI NOREGRESS run=51148143924 base=51144881388 known=0`

內容：修正 main 的兩個 CI 失敗：權限規則判定純搬移到 `loop_/rule_decision.rs`，並配合 SA-180 的新簽名修正一處測試。

合入前退回紀錄：查無（本分支的 CI run 都沒有失敗，也沒有退回紀錄）。

驗收：不適用（CI 修正，行為不變）。

使用教學：不需要（沒有使用者看得到的變更）。

後續注意：`run_install_commands_aggregates_any_failure` 偶發失敗，本 PR 未修。

對應測試報告：docs/test-reports/MAIN-CI-fail-76e62cc69c36.md
