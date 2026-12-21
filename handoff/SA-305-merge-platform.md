**Task ID:** SA-305
**PR:** #577 https://github.com/wusung/oh-my-moda/pull/577
**分支：** SA-305-swe-20262147
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20262147
**Head：** 58035ed6e402f25d21a6198845fbb05a2696562a
**標題：** SA-305: MCP tools/list 接線，每個 server 工具以 mcp__server__tool 個別工具提供
**開立：** task_pr.py 2026-12-22 00:36:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-305: MCP tools/list 接線，每個 server 工具以 mcp__server__tool 個別工具提供。

Task ID: SA-305
分支：SA-305-swe-20262147
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20262147
PR：#577（同一張 PR 更新，重新 review）

本次修正與原因：
- PR #577 與 main 衝突（device_code_flow.rs），GitHub 無法合併。於 worktree 執行 `git merge main`（不 rebase／force），保留 main 端裝置碼流程輪詢邏輯，移除分支頭誤植的 register_tool 區塊，解決衝突後 commit（7e7abcacf）。
- CI lint FAIL（run 50816647100，job=lint）：module_lint 3 違規皆在 SA-305 改動。於 58035ed6e 將 loop_.rs::permission_gate 內嵌的 mcp__ 決策邏輯拆入 loop_/mcp_permission.rs::mcp_rule_decision、Bash 前置拒絕拆入 loop_/safety_gate.rs::bash_pre_deny_checks、default.rs 合併一行，使 module_lint 回 MODULE-LINT OK；commands/default.rs::run 不再超基準。
- 僅修本任務的問題；不實作退回檔或驗收檔註明屬其他任務／阻塞於其他 REQ 的條件。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20262147 log --oneline main..HEAD：
58035ed6e SA-305: 修正 CI lint module 模組化違規（拆 mcp__ 決策與 Bash 前置拒絕至子模組）
0bc8f954e SA-305: 補寫 swe 筆記（2026-12-21 swe-20262154）
7e7abcacf SA-305: 解決與 main 的合併衝突（device_code_flow.rs）
65869d864 SA-305: MCP tools/list 接線，每個 server 工具以 mcp__server__tool 個別工具提供

本地驗證（2026-12-22）：
- cargo check --workspace --tests：通過（exit 0；僅預有 warnings）
- cargo test --workspace --no-fail-fast：oh-my-moda-agent lib 406 passed；3 個 auth::tests::resolve_auth_source_* 失敗為預先存在、與 OMMD_AUTH_TOKEN 環境變數有關、與本 PR 無關；所有 MCP 相關測試（sa305_*/loop_::mcp_permission）通過；oh-my-moda-cli --test auth_status 3 失敗同為預先存在 auth/env 問題、與本 PR 無關。
- module_lint：MODULE-LINT OK（3 違規已修正，loop_.rs 1180→1166）。
- CI 仍為最終判定。

變更（原 PR 說明，維持不變）：
- 每個 MCP server 的 tools/list 結果以 mcp__<server>__<tool> 個別工具註冊並暴露給模型（名稱、description、inputSchema 取自 tools/list）
- server 啟動失敗或 tools/list 失敗時不註冊該 server 的工具，並在 --debug 與錯誤輸出寫明 server 名稱與原因
- 命名上限：moda 64（Anthropic 128），超過不註冊
- 保留 settings 參數級規則對個別 mcp__<server>__<tool> 工具生效（SA-272 不退步）
- 補測試：通用 mcp 工具 vs 個別工具暴露、tools/list 失敗不註冊、命名上限
- 將 Tool::name()/description() 改為回傳 String 以支援動態工具名稱

驗收條件（SA-305-merge-platform.md）：PR 開立、task_pr.py 寫 PR 紀錄 handoff/SA-305-merge-platform.md，推進器推 review 審查，pr-merge.sh 合併；合入前不直接執行 gh。
