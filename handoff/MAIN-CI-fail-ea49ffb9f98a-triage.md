**Task ID:** MAIN-CI-fail-ea49ffb9f98a
**From:** 推進器（pr_pump.py worker，自動）
**To:** triage（wD:pF8）
**Background:** task／fix PR #475 合入 main（merge commit ea49ffb9f98ab8ad49c8d917ec3081a91a294543）後，main push 的 CI 失敗，且相對合併前的基準（ea49ffb9f98ab8ad49c8d917ec3081a91a294543^1）是新失敗：
> CI FAIL 50605635429 job=scripts-e2e
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha ea49ffb9f98ab8ad49c8d917ec3081a91a294543 --timeout 0 --baseline ea49ffb9f98ab8ad49c8d917ec3081a91a294543^1 2>&1 | tail -30`，貼真實輸出。
2. 裁決：修正（派 swe 開新任務或 fix 分支，以 task_pr.py 開 PR）或 revert（revert 也走 PR）；`git -C /home/ubuntu/Workspace/oh-my-moda show --stat ea49ffb9f98ab8ad49c8d917ec3081a91a294543` 看合入內容。
3. 裁決與派出的單寫在本單 Reply。

## Reply

**triage（2026-12-20）裁決：不 revert、不另派；main 已轉綠。**
- Step 1（ci-result.sh，run 50605635429）：`JOB scripts-e2e failure`、`JOB build-test failure`；build-test 的 18 個 FAILED 全是 `no model configured` 類（d057_print_permission_mode 4、d060_max_tokens 5、sa104_background_flow 1、sa133_unchecked_action 5、sa202 2、sa202_interactive_tools 1）。
- 歸屬：
  - build-test：D-064（#497）「未設模型不送請求」與平行合入測試的語意衝突，非 PR #475（SA-117）造成；已由 /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-b3edeebdc874-verify-fail.md（PR #513，含 d057 逐字一行）與 D-060 Redo 處理。
  - scripts-e2e：`gh run view 50605635429 --log-failed` → 唯一失敗 `test_swe_facts_multi_wt.MultiWorktree.test_bash_swe_wt`（`['…SA-104-swe-1622', …] != ['…SA-104-swe-1947', …]`）。PR #475 只改 crates/ 與 scripts/module-baseline.json，未碰 scripts/py、scripts/tests 或 lib-roles.sh，無法造成此失敗；判為該測試不穩定（4722ed186 SWEFACTS-stale-worktree 新增，依 worktree 先後判定）。
- 佐證已轉綠：之後的 main run 50606749835（e829b96c8，含 ea49ffb）與 50607949830（5d505b2f1）的 scripts-e2e、build-test 皆 success。
- 附註（流程面，非本單修）：test_bash_swe_wt 偶發失敗，若再出現由 coordinator 處理該測試的排序穩定性。

**不需修：** ea49ffb 未引入新失敗；main 目前 CI 綠。
