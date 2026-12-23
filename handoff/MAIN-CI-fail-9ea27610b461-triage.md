**Task ID:** MAIN-CI-fail-9ea27610b461
**From:** 推進器（pr_pump.py worker，自動）
**To:** triage（wD:pF8）
**Background:** task／fix PR #667 合入 main（merge commit 9ea27610b46171265c4021abd8770f1f6a9bfeb9）後，main push 的 CI 失敗，且相對合併前的基準（9ea27610b46171265c4021abd8770f1f6a9bfeb9^1）是新失敗：
> CI NEWFAIL 5 d052_mcp_session_load::denied_mcp_servers_blocks_scoped_servers,d052_mcp_session_load::project_servers_follow_enabled_mcpjson_servers,d052_mcp_session_load::self_approved_mcp_json_is_not_loaded_in_print_session,d052_mcp_session_load::settings_local_json_can_only_reject,d052_mcp_session_
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 9ea27610b46171265c4021abd8770f1f6a9bfeb9 --timeout 0 --baseline 9ea27610b46171265c4021abd8770f1f6a9bfeb9^1 2>&1 | tail -30`，貼真實輸出。
2. 裁決：修正（派 swe 開新任務或 fix 分支，以 task_pr.py 開 PR）或 revert（revert 也走 PR）；`git -C /home/ubuntu/Workspace/oh-my-moda show --stat 9ea27610b46171265c4021abd8770f1f6a9bfeb9` 看合入內容。
3. 裁決與派出的單寫在本單 Reply。

## Reply

**裁決（triage 2026-12-23）：修正，不 revert。** 沿用 lead 已派的單 `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-9ea27610b461-swe-20262289.md`，不另派。

**第 1 步輸出（節錄）：**
```
RUN 51201849568 commit=9ea27610b46171265c4021abd8770f1f6a9bfeb9
JOB build-test failure（其餘 job success，release-bin skipped）
BASE 51201039515 failed=0
CI NEWFAIL 5 d052_mcp_session_load::…（5 項）
```
- 2528 項測試中只有這 5 項失敗，都在 `d052_mcp_session_load.rs`，斷言為 `refusal for '<server>' expected`，沒有其他失敗。
- 原因（lead 查證）：#631 把訊息改成 `No such tool available: …`，測試仍比對舊字串；產品行為正確。

**修正結果：** PR #672 已合入（f06d958c0，只改該測試檔 1 行）。
- 該 commit 的 main run 51207457723：各 job success，`2564 tests run: 2564 passed, 4 skipped`，上述 5 項都是 PASS。
- 之後的 main run 51208171909（33f299926）、51208511014（9508f632e）也都 success，且都包含 f06d958c0。

**結案：** main CI 已恢復。
