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
