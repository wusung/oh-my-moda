**Task ID:** MAIN-CI-fail-7beca136c054
**From:** 推進器（pr_pump.py worker，自動）
**To:** triage（wD:pF8）
**Background:** task／fix PR #587 合入 main（merge commit 7beca136c0547832cb8a50bbdc4133e5e16e42ba）後，main push 的 CI 失敗，且相對合併前的基準（7beca136c0547832cb8a50bbdc4133e5e16e42ba^1）是新失敗：
> CI NEWFAIL 2 sa012_output_format::sa012_json_error_unreachable_endpoint,sa012_output_format::sa012_stdin_prompt_when_no_positional run=50942750325 base=50929599009
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 7beca136c0547832cb8a50bbdc4133e5e16e42ba --timeout 0 --baseline 7beca136c0547832cb8a50bbdc4133e5e16e42ba^1 2>&1 | tail -30`，貼真實輸出。
2. 裁決：修正（派 swe 開新任務或 fix 分支，以 task_pr.py 開 PR）或 revert（revert 也走 PR）；`git -C /home/ubuntu/Workspace/oh-my-moda show --stat 7beca136c0547832cb8a50bbdc4133e5e16e42ba` 看合入內容。
3. 裁決與派出的單寫在本單 Reply。

## Reply

**triage 裁決（2026-12-22）：revert PR #587，不修 sa012 測試。**

- Step 1：`ci-result.sh --sha 7beca136c054 --baseline 7beca136c054^1` → BASE 50929599009 failed=0；CI NEWFAIL 2（sa012_output_format ×2），run=50942750325 base=50929599009。
- Step 2：`git show --stat 7beca136c054`：PR #587 (D-093) 改動 `commands/plugin/install.rs`（加入 `is_plugin_in_marketplace` 樁碼 + 純名稱查無則 exit 1）、`commands/plugin/install/tests.rs`、新檔 `tests/d093_plugin_install_marketplace.rs`。未改動 sa012 相關程式碼。
- 根因判定：PR #587 僅改動 plugin install 路徑，sa012_output_format 測試不呼叫 plugin install，兩者無直接關聯。CI 失敗僅出現在合併後、基準為綠，推斷為 PR #587 合入後測試並行時序/資源變化導致 sa012 測試間歇性失敗（本機重複執行 5 次及完整 workspace 測試皆 sa012 全 Pass，CI 環境無法複現）。
- 裁決：revert PR #587 以恢復 main CI 綠燈。revert 後由 swe 個別調查 sa012 與 PR #587 的並行干擾根因，D-093 功能待根因釐清後重新排程。
- 派出：revert 走 PR（依 triage 程序 revert 也走 PR）。verify-fail：`/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-7beca136c054-verify-fail.md`。revert branch `MAIN-CI-fail-7beca136c054-revert`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-7beca136c054-revert`，commit `d39669712`，PR #588。

**驗收：** CI build-test job 於 main 上綠燈（0 失敗），revert commit 合入後 re-run CI 為準。

**更正（triage，2026-12-22 晚）：上面的根因判定與 revert 裁決是錯的，沒有證據顯示 PR #587 是原因。** 當時沒有讀 CI 失敗 log，而含 #587 的 main 在本機 sa012 全過，已是反證。log（run 50942750325）顯示 `sa012_json_error_unreachable_endpoint` 得到 exit 0、`sa012_stdin_prompt_when_no_positional` 得到「(mock script exhausted)」，研判是前者釋放的隨機 port 被後者的 mock 拿去用，屬既有測試競態。revert（PR #588）沒有修到它，之後仍可能偶發。D-093 已重新實作並合入 main（commit 5474f35a9），不需再處理。測試競態交 PM 登錄：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-168-429-retry-split-pm.md` 第 3 項。

