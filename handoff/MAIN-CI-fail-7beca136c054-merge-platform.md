**Task ID:** MAIN-CI-fail-7beca136c054
**PR:** #588 https://github.com/wusung/oh-my-moda/pull/588
**分支：** MAIN-CI-fail-7beca136c054-revert
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-7beca136c054-revert
**Head：** d39669712cafede7b1d6367bcf74e0863dff2a05
**標題：** MAIN-CI-fail-7beca136c054: revert PR #587 D-093 plugin install marketplace（恢復 CI 綠燈）
**開立：** task_pr.py 2026-12-22 10:25:46（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：MAIN-CI-fail-7beca136c054
分支：MAIN-CI-fail-7beca136c054-revert
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-7beca136c054-revert
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-7beca136c054.md
驗收條件：CI build-test job 於 main 上綠燈（0 失敗）

git log --oneline main..HEAD：
d39669712 Revert "Merge pull request #587 from wusung/D-093-swe-20262171"

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/install.rs：revert D-093 `is_plugin_in_marketplace` 純名稱查無則 exit 1 邏輯，恢復既有行為
- oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/install/tests.rs：刪除 D-093 unit test
- oh-my-moda/crates/oh-my-moda-cli/tests/d093_plugin_install_marketplace.rs：刪除 D-093 整合測試

原因：PR #587（D-093）合入 main 後 CI NEWFAIL 2（sa012_output_format ×2），基準（merge 前）0 失敗。PR #587 僅改動 plugin install 路徑，sa012 測試不呼叫 plugin install，無直接關聯。推斷為 PR #587 合入後測試並行時序/資源變化導致 sa012 測試間歇性失敗。本機重複執行 5 次及完整 workspace 測試 sa012 全 Pass，CI 環境無法複現。先 revert 恢復 main CI 綠燈，D-093 功能待根因釐清後重新排程。

本次未做的項目：未調查 sa012 與 PR #587 的並行干擾具體根因，revert 後由後續 swe 個別調查。

驗收證據：
- ci-result.sh --sha 7beca136c054 --baseline 7beca136c054^1：CI NEWFAIL 2（sa012_output_format ×2）
- ci-result.sh BASE 50929599009：failed=0

**已合入：** PR #588 3ef15cb2b2731906b7e72c374eba21e670445540（pr_merge.py）
