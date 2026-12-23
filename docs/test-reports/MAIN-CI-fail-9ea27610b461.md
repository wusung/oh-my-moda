# MAIN-CI-fail-9ea27610b461 測試報告

## PR #672

分支 MAIN-CI-fail-9ea27610b461-swe-20262289，head 8590022515bd5cbc47200bdbaa86c3f07e26c3c2，由 pr-merge.sh 以 merge commit 合入 main（f06d958c09fceafc5fa6d4412930b33cf23505d2）。

`d052_mcp_session_load` 改比對新的「工具不存在」訊息（只改測試）。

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
Build PASS / Test PASS（必要 job 全部 success）。BASEFAIL 5 項是基準的既有失敗，本 PR 全部 FIXED。

本機測試（PR 說明所列，收尾時未重跑）：未在本機編譯或執行，由 CI 判定。
