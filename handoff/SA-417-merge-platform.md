**Task ID:** SA-417
**PR:** #1243 https://github.com/wusung/oh-my-moda/pull/1243
**分支：** SA-417-swe-20263103
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-417-swe-20263103
**Head：** a65728fa3d0685318279706980e9da17de2f9c7b
**標題：** SA-417: 修正 MCP schema list_changed 動態新增工具呼叫與 lint 超標
**開立：** task_pr.py 2027-01-02 19:28:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-417
Branch: SA-417-swe-20263103
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-417-swe-20263103/oh-my-moda

本次修正與原因：
- CI lint (run 53285669869) 失敗：`scripts/py/callsite_lint.py` 判 `tool_call.rs:142` 的 `mcp.call_by_full_name` 違反 `tool-invoke` 規則（執行工具前必須經過 gate_target 或 gate_sync），清單允許 0 次，導致 PR #1243 CI lint job 不過。module_lint、cargo check、cargo test 均通過。
- 在 `scripts/callsites.json` 的 `tool-invoke.allow` 依字母序登記 `agent/loop_/tool_call.rs`（1 次）：mcp_fallback 轉發僅在本機工具表未命中時啟動，且 `process_tool_call` 已先完成權限與 hook 門檻（FR-287-15、SA-417）。
- 同時補上 `docs/notes/swe/SA-417.md` 第 2027-01-02 swe-20263135 筆記（退回項目、根因、教訓）。
- 本機 `cargo check --workspace` 通過；已在 GitHub 驗收：`cargo test -p oh-my-moda-agent --lib schema` 26/26 通過、run 53290632684；`cargo test -p oh-my-moda-cli --test it sa417_mcp_schema` 14/14 通過、run 53290310060；`scripts/py/callsite_lint.py` 與 `scripts/py/module_lint.py` 本地 MODULE-LINT OK / CALLSITE-LINT OK。

git log --oneline main..HEAD：
a65728fa3d SA-417: 登記 MCP 後備轉發呼叫進 callsites.json（修正 CI lint tool-invoke 違規）
579d3a5bc7 SA-417: 修正 MCP schema list_changed 動態新增工具呼叫與 lint 超標
24149ce076 SA-417: 修正 MCP schema 測試字串與 flatten 匹配分支編譯錯誤
10de38e0fc SA-417: 修正 MCP schema 模組編譯失敗（flatten 借用衝突與 pub 可見度）
5d9fc2f442 SA-417: 不合規的 MCP schema 不讓請求失敗（第 3 批：整合測試、stub、文件）
ab540069d5 SA-417: MCP 被排除工具的模型告知段（第 2 批）
d9d1015aa6 SA-417: MCP input schema 攤平、排除與接線（第 1 批）

驗收條件：
- cargo test -p oh-my-moda-cli --test it sa417_mcp_schema：14/14 通過（GitHub run 53290310060）
- cargo test -p oh-my-moda-agent --lib schema：26/26 通過（GitHub run 53290632684）
- scripts/py/module_lint.py：MODULE-LINT OK（本地 1721）
- scripts/py/callsite_lint.py：CALLSITE-LINT OK（本地 58）
- cargo check --workspace：Finished，無錯誤（本地驗證）

範圍：只修本任務問題；不合併 PR、不移除 worktree、不直接執行 gh、不 prompt platform、不送 coordinator。
