**Task ID:** PR-672-done（MAIN-CI-fail-9ea27610b461）
**From:** pr-merge.sh（task PR 合入 main 後自動產生）
**To:** platform（wD:pZ）
**Background:** 任務 MAIN-CI-fail-9ea27610b461 的 PR #672（分支 `MAIN-CI-fail-9ea27610b461-swe-20262289`，head 8590022515bd5cbc47200bdbaa86c3f07e26c3c2）已由腳本以 merge commit 合入 main（f06d958c09fceafc5fa6d4412930b33cf23505d2），本機 main 已同步。出版：RELEASE SKIP v0.8.0 沒有新的相關變動；v0.9.0 沒有新的相關變動；v0.10.0 沒有新的相關變動；v0.11.0 開放線等 PM 規劃下一版（/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-v0.11.0-pm.md Reply 區 **規劃完成：**）；。platform 只做收尾：不合併、不解衝突、不本機 build／test（CI 已判定）。
**PR 紀錄：** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-9ea27610b461-merge-platform.md
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --pr 672 --timeout 0 --baseline $(git -C /home/ubuntu/Workspace/oh-my-moda merge-base f06d958c09fceafc5fa6d4412930b33cf23505d2^1 8590022515bd5cbc47200bdbaa86c3f07e26c3c2) 2>&1 | tail -20`，貼真實輸出（合併依據的 CI 結果）。
2. 以 Write 工具寫 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/MAIN-CI-fail-9ea27610b461.md（CI run id、build／test 判定、BASEFAIL 行）與 /home/ubuntu/Workspace/oh-my-moda/docs/qa/MAIN-CI-fail-9ea27610b461.md（review 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-672-review.md、merge-guard、CI 結論，逐項 ✅／❌＋真實輸出）。已存在就以 Replace 在檔尾追加「## PR #672」一段。
3. 有使用者入口的功能：在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 寫使用方式教學（同批次步驟 9）；不改 changelog（只由 PM 寫）。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <上面的檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "PR-672 MAIN-CI-fail-9ea27610b461: 合入收尾報告" -- <上面的檔>`（只提交這些檔）。
5. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-9ea27610b461-swe-20262289 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d MAIN-CI-fail-9ea27610b461-swe-20262289`（worktree 有未提交改動、或分支刪不掉 → 停下，寫原因到 Reply 交 triage）。
6. 一行通知 lead（wD:pT）：`MAIN-CI-fail-9ea27610b461 已經 PR #672 合入 main（f06d958c09fc），報告 docs/test-reports/MAIN-CI-fail-9ea27610b461.md`。不通知 coordinator。
7. 在本單最後的 Reply 區寫一行 `**收尾完成：** <日期時間>`（推進器看到才停止提醒）。

## Reply

```
JOB changes success
JOB windows-build success
JOB scripts-e2e success
JOB deps success
JOB lint success
JOB fmt success
JOB build-test success
JOB release-bin skipped
BASE 51201849568 failed=5
BASEFAIL d052_mcp_session_load::denied_mcp_servers_blocks_scoped_servers
BASEFAIL d052_mcp_session_load::project_servers_follow_enabled_mcpjson_servers
BASEFAIL d052_mcp_session_load::self_approved_mcp_json_is_not_loaded_in_print_session
BASEFAIL d052_mcp_session_load::settings_local_json_can_only_reject
BASEFAIL d052_mcp_session_load::strict_mcp_config_ignores_all_scopes
FIXED d052_mcp_session_load::denied_mcp_servers_blocks_scoped_servers
FIXED d052_mcp_session_load::project_servers_follow_enabled_mcpjson_servers
FIXED d052_mcp_session_load::self_approved_mcp_json_is_not_loaded_in_print_session
FIXED d052_mcp_session_load::settings_local_json_can_only_reject
FIXED d052_mcp_session_load::strict_mcp_config_ignores_all_scopes
CI NOREGRESS run=51205160677 base=51201849568 known=5
```
報告 commit 334d5abbb（docs/test-reports/MAIN-CI-fail-9ea27610b461.md、docs/qa/MAIN-CI-fail-9ea27610b461.md）。worktree 與分支已移除。

**Done：** PR #672 收尾
**收尾完成：** 2026-12-23 08:32:35
