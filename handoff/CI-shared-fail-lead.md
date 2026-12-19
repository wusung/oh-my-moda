**Task ID:** CI-shared-fail
**From:** 推進器（main_broken.py pr-wait，自動）
**To:** lead（wD:pT）
**Background:** 同一批測試在 ≥2 個不同分支的 PR CI 都失敗（24 小時內），判為 main 共同失敗（main 近期 CI 可能只改文件、略過 cargo test 而看不到）。相關 PR 一律 WAIT，不退回、不算輪數。失敗的 PR／run（新的會追加在下方）：
- PR #384（pr/audit-merged-dispatch-done）run 50462602729：ommd::commands::autocompact::tests::set_percent_writes_settings
- SA-100-swe-20261817 run 50463333886：ommd::commands::autocompact::tests::set_percent_writes_settings
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha origin/main --timeout 0 2>&1 | tail -20` 與上列 run 的 log，確認是 main 本身的問題。
2. 裁決修法並派工（修正走 task PR）；修好前因此被退回的 task PR 不是實作缺陷，退回輪次一併裁決。
3. 裁決與派出的單寫在本單 Reply。

## Reply
