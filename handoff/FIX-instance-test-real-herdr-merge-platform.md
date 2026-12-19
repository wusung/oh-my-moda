**Task ID:** FIX-instance-test-real-herdr
**PR:** #367 https://github.com/wusung/oh-my-moda/pull/367
**分支：** FIX-instance-test-real-herdr-swe-20261790
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/FIX-instance-test-real-herdr-swe-20261790
**Head：** 9f0e365a38e594d39049486b696b8b4aefbbbe95
**標題：** FIX-instance-test-real-herdr: 測試不得呼叫真 herdr，注入 herdr 執行檔路徑
**開立：** task_pr.py 2026-12-19 11:19:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## Task ID
FIX-instance-test-real-herdr

## 分支 / worktree
- 分支：FIX-instance-test-real-herdr-swe-20261790
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/FIX-instance-test-real-herdr-swe-20261790/oh-my-moda（HEAD 9f0e365a3）

## 本次修正與原因
PR #367 CI FAIL（run 50433236959）：ommd::commands::autocompact::tests::set_percent_writes_settings NEWFAIL（base 50414178961）。該測試位於 main（SA-113 /autocompact），本分支並無 crates/oh-my-moda-cli/src/commands/autocompact/；僅在 PR 與 main 合併後的 CI 才會編入驗證。

本機將 main 的 autocompact 程式碼暫入本分支後驗證：set_percent_writes_settings 綠；`cargo test -p oh-my-moda-cli instance` 頂層 9/9、lib instance 子模組含在 57/57，0 failed；`cargo check --workspace --tests` 通過。CI 單次失敗未在本機重現，未改動該測試或其實作（代碼修正：測試不得呼叫真 herdr，注入 herdr 執行檔路徑，已於 7ffde8a44 完成）。

本次僅補交驗收筆記 docs/notes/swe/FIX-instance-test-real-herdr.md（結果／根因／教訓），與代碼修正同一個 commit。

## commits (main..HEAD)
9f0e365a3 FIX-instance-test-real-herdr: 補交 autocompact CI 失敗分析筆記（代碼修正已於 7ffde8a44 完成）
7ffde8a44 FIX-instance-test-real-herdr: 測試不得呼叫真 herdr，注入 herdr 執行檔路徑

## 驗收條件
- `cargo check --workspace --tests`：通過
- `cargo test -p oh-my-moda-cli instance`：頂層 9/9、lib 57/57，0 failed
- `cargo test --workspace --no-fail-fast`：本任務相關測試綠；全工作區尚有與本任務無關的干擾性失敗（commands::mcp、sa201；單獨執行皆綠），歸屬其他任務，依規則不在此修正，CI 仍為最終判定
