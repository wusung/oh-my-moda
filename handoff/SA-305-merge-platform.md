**Task ID:** SA-305
**PR:** #577 https://github.com/wusung/oh-my-moda/pull/577
**分支：** SA-305-swe-20262147
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20262147
**Head：** 7636521c096f7bb7572c8db0e212ecbe852611f0
**標題：** SA-305: MCP tools/list 接線，每個 server 工具以 mcp__server__tool 個別工具提供
**開立：** task_pr.py 2026-12-22 13:41:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-305: MCP tools/list 接線，每個 server 工具以 mcp__server__tool 個別工具提供

Task ID: SA-305
分支：SA-305-swe-20262147
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20262147/oh-my-moda
PR：#577（同一張 PR 更新，重新 review）

本次修正與原因：
- PR #577 review agent FAIL（head f75f9095f，見 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-305-verify-fail.md §「重驗：PR #577 review agent FAIL」）：宣稱 loop_.rs 非測試程式碼呼叫 `mcp_permission::mcp_rule_decision`，而 `mod mcp_permission` 僅於 `#[cfg(test)]` 宣告，導致 `cargo check` 編譯失敗。本次複查判定為誤判：本分支已在 loop_.rs:1164 以非 `#[cfg(test)]` 方式宣告 `mod mcp_permission`（定義 crates/oh-my-moda-agent/src/loop_/mcp_permission.rs），`cargo check --workspace` 與 `cargo check --workspace --tests` 皆 exit 0；不需改程式碼，僅補寫 swe 筆記說明複查結果與根因（docs/notes/swe/SA-305.md §2026-12-22 swe-20262191，與修正同一個 commit 7636521c0）。
- 僅修本任務的問題；不實作退回檔或驗收檔註明屬其他任務／阻塞於其他 REQ 的條件。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20262147 log --oneline main..HEAD：
7636521c0 SA-305: 複查 PR #577 review agent FAIL（head f75f9095f）為誤判，本地驗證皆通過並補寫 swe 筆記（swe-20262191）
f75f9095f SA-305: 拆 plugin run 函式為 build_plugin_agent 輔助函式，修 module_lint 單一函式行數超標
6b98cab25 SA-305: plugin 命令補呼叫 register_mcp_tools，修 /plugin 路徑不註冊 mcp__<server>__<tool> 個別工具（review agent FAIL）
58035ed6e SA-305: 修正 CI lint module 模組化違規（拆 mcp__ 決策與 Bash 前置拒絕至子模組）
0bc8f954e SA-305: 補寫 swe 筆記（2026-12-21 swe-20262154）
7e7abcacf SA-305: 解決與 main 的合併衝突（device_code_flow.rs）
65869d864 SA-305: MCP tools/list 接線，每個 server 工具以 mcp__server__tool 個別工具提供

本地驗證（2026-12-22，worktree 路徑）：
- cargo check --workspace：通過（exit 0，僅預有 warnings）
- cargo check --workspace --tests：通過（exit 0）
- cargo test --workspace --no-fail-fast：6 個測試失敗均為預先存在的 auth::tests::resolve_auth_source_* 與 oh-my-moda-cli --test auth_status 3 個測試，與 OMMD_AUTH_TOKEN 環境變數有關，與本 PR 無關；本分支未異動 crates/oh-my-moda-agent/src/auth 與 crates/oh-my-moda-cli/tests/auth_status.rs
- module_lint.py --base $(git merge-base main HEAD)：MODULE-LINT OK 508
- git merge-tree main HEAD：exit 0，無衝突，可直接合併

驗收條件（SA-305-merge-platform.md）：PR 開立、task_pr.py 寫 PR 紀錄 handoff/SA-305-merge-platform.md，推進器推 review 審查，pr-merge.sh 合併；合入前不直接執行 gh。

**已合入：** PR #577 643e844337cca2a7b3884abcd67e11c5534b6e3a（pr_merge.py）
