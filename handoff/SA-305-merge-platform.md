**Task ID:** SA-305
**PR:** #577 https://github.com/wusung/oh-my-moda/pull/577
**分支：** SA-305-swe-20262147
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20262147
**Head：** 6b98cab2514712cd89995ca893603237cba1a252
**標題：** SA-305: MCP tools/list 接線，每個 server 工具以 mcp__server__tool 個別工具提供
**開立：** task_pr.py 2026-12-22 02:52:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-305: MCP tools/list 接線，每個 server 工具以 mcp__server__tool 個別工具提供。

Task ID: SA-305
分支：SA-305-swe-20262147
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20262147
PR：#577（同一張 PR 更新，重新 review）

本次修正與原因：
- PR #577 review agent FAIL（head 58035ed6e，見 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-305-verify-fail.md）：crates/oh-my-moda-cli/src/commands/plugin/mod.rs:65 僅呼叫 register_effective_tools，未配套呼叫 register_mcp_tools；register_effective_tools 內 "mcp" 分支已清空，導致 /plugin 路徑下 generic mcp 工具與 mcp__<server>__<tool> 個別工具皆不註冊，SA-272 參數級規則失效、SA-305 核心功能在 plugin 路徑不可用（既有行為回溯，與「SA-272 不退步」衝突）。本次修正於 register_effective_tools 後補呼叫 register_mcp_tools，與 interactive.rs（interactive.rs:93）、default.rs（default.rs:153）保持一致。
- 本地驗證（2026-12-22）：cargo check --workspace --tests 通過（exit 0，僅預有 warnings）；cargo test --workspace --no-fail-fast 通過，唯 oh-my-moda-agent lib 3 個 auth::tests::resolve_auth_source_* 與 oh-my-moda-cli --test auth_status 3 個測試失敗為預先存在、與 OMMD_AUTH_TOKEN 環境變數有關、與本 PR 無關（與上輪 2026-12-22 本地驗證相同）。
- 僅修本任務的問題；不實作退回檔或驗收檔註明屬其他任務／阻塞於其他 REQ 的條件。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20262147 log --oneline main..HEAD：
6b98cab25 SA-305: plugin 命令補呼叫 register_mcp_tools，修 /plugin 路徑不註冊 mcp__<server>__<tool> 個別工具（review agent FAIL）
58035ed6e SA-305: 修正 CI lint module 模組化違規（拆 mcp__ 決策與 Bash 前置拒絕至子模組）
0bc8f954e SA-305: 補寫 swe 筆記（2026-12-21 swe-20262154）
7e7abcacf SA-305: 解決與 main 的合併衝突（device_code_flow.rs）
65869d864 SA-305: MCP tools/list 接線，每個 server 工具以 mcp__server__tool 個別工具提供

驗收條件（SA-305-merge-platform.md）：PR 開立、task_pr.py 寫 PR 紀錄 handoff/SA-305-merge-platform.md，推進器推 review 審查，pr-merge.sh 合併；合入前不直接執行 gh。
