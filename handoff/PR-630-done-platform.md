**Task ID:** PR-630-done（D-084）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 D-084 的 PR #630（分支 `D-084-swe-20262237`，head a2a979c0a7c17f2dc123d10f66367004abd913f6）已由腳本以 merge commit 合入 main（84a29b0a1a059a94b487fa4789f529e8724d7be5），本機 main 已同步。出版：RELEASE SKIP 出版暫停中（/home/ubuntu/.local/state/oh-my-moda/release/hold：RELEASE-hold-merge-window 第二批 #630 #660 #669（coordinator 2026-12-23 08:24:46，解除條件：rel-triage 在單上寫「可解除」））。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-084-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 630 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base 84a29b0a1a059a94b487fa4789f529e8724d7be5^1 a2a979c0a7c17f2dc123d10f66367004abd913f6) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/D-084.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/D-084.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-630-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #630」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-630 D-084: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/D-084-swe-20262237 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d D-084-swe-20262237`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`D-084 已經 PR #630 合入 main（84a29b0a1a05），報告 docs/test-reports/D-084.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

```
JOB changes success
JOB build-test failure
JOB fmt success
JOB scripts-e2e success
JOB deps success
JOB lint success
JOB windows-build success
JOB release-bin skipped
FAILED d052_mcp_session_load::denied_mcp_servers_blocks_scoped_servers
FAILED d052_mcp_session_load::project_servers_follow_enabled_mcpjson_servers
FAILED d052_mcp_session_load::self_approved_mcp_json_is_not_loaded_in_print_session
FAILED d052_mcp_session_load::settings_local_json_can_only_reject
FAILED d052_mcp_session_load::strict_mcp_config_ignores_all_scopes
BASE 51201849568 failed=5
BASEFAIL d052_mcp_session_load::denied_mcp_servers_blocks_scoped_servers
BASEFAIL d052_mcp_session_load::project_servers_follow_enabled_mcpjson_servers
BASEFAIL d052_mcp_session_load::self_approved_mcp_json_is_not_loaded_in_print_session
BASEFAIL d052_mcp_session_load::settings_local_json_can_only_reject
BASEFAIL d052_mcp_session_load::strict_mcp_config_ignores_all_scopes
CI NOREGRESS run=51205800294 base=51201849568 known=5
```
報告 commit e58cad61b（docs/test-reports/D-084.md、docs/qa/D-084.md）。worktree 與分支已移除。

**Done：** PR #630 收尾
**收尾完成：** 2026-12-23 08:32:36
