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

**裁決與結案：** CI 共同失敗（ommd::commands::autocompact::tests::set_percent_writes_settings）已由 SA-103（PR #383，16:17 合入 main）修復。失敗的 PR #384 run 50462602729 與 SA-100-swe-20261817 run 50463333886 均早於修復，非實作缺陷，非 main 本身問題。**steps 1 確認：** origin/main 最新 CI RUN 50469527063（commit 43958b7）全項 PASS（changes/scripts-e2e/fmt/windows-build/build-test/lint/deps 皆 success），CI PASS。main 近期 CI 僅改文件略過 cargo test 的情況未發生，main 本身無問題。**結案：** 此共同失敗已解決，PR #384（已併 main 958390b48fd6，報告 docs/test-reports/PR-384.md）、PR #385（SA-100，已合入 main b0855107bea8，報告 docs/test-reports/SA-100.md，包含 SA-103 修復）、PR #387（pr/shared-fail-recheck，已合入 main d7a54ee64aed，報告 docs/test-reports/PR-387.md）均已完成，無需進一步動作。不退回、不算輪次。
**Done：** CI 共同失敗（ommd::commands::autocompact::tests::set_percent_writes_settings）已由 SA-103（PR #383）修復；PR #384、PR #385、PR #387 均已合入 main，無需進一步動作，不退回、不算輪次。