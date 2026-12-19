**Task ID:** SA-122
**PR:** #389 https://github.com/wusung/oh-my-moda/pull/389
**分支：** SA-122-swe-20261826
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-122-swe-20261826
**Head：** 61e296a12b7638fb402e99e9dc152f2fca705854
**標題：** /mcp Server message row (REQ-122)
**開立：** task_pr.py 2026-12-19 18:20:42（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-122
**分支：** SA-122-swe-20261826
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-122-swe-20261826/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-122-swe-20261826.md
**提交:** `git log --oneline main..HEAD`
61e296a12 SA-122: /mcp Server message row (REQ-122)

## 改了哪些檔與原因

新增 /mcp 單一伺服器頁面「Server message」列，顯示遠端 HTTP MCP 伺服器 JSON-RPC 錯誤的 `message` 欄位（REQ-122 / FR-122-01～07），僅展示用途，不自動重試/停用/改變核准；訊息顯示前經終端安全處理（去除控制字元），並標示來源為該伺服器。

- `crates/oh-my-moda-cli/src/commands/mcp/health.rs`：健檢由 HTTP GET 改為以 JSON-RPC `initialize` 呼叫遠端伺服器；新增 `JsonRpcError{code,message}` 變體，擷取伺服器回傳的錯誤碼與訊息（含 SSE `data:` 前綴行）；未核准伺服器仍 fail-closed 跳過，不改變連線行為。
- `crates/oh-my-moda-cli/src/commands/mcp/server_message.rs`（新）：顯示層。`sanitize_terminal` 去除 U+0000..=U+001F 與 U+007F 控制字元（FR-122-06）；`truncate_message` 超過 1000 字截斷並提示（NFR-122-01）；`render_health` 僅於 JSON-RPC 錯誤時產生 Server message，正常與非 JSON-RPC 失敗為空狀態（不殘留舊訊息，FR-122-04）。
- `crates/oh-my-moda-cli/src/commands/mcp/get.rs`：單一伺服器頁面（`ommd mcp get <name>`）顯示「Server message（來源：遠端伺服器）：<message>」列；未核准時不執行健檢，不顯示 Server message（AC-122-05，不改變連線與核准狀態）。
- `crates/oh-my-moda-cli/src/commands/mcp/list.rs`：清單頁面不顯示 Server message（REQ-122 僅單一伺服器頁面），僅標示健檢結果。
- `crates/oh-my-moda-cli/src/commands/mcp/mod.rs`：登記 `server_message` 模組。
- 新增 `server_message/tests.rs`、`health/tests.rs`、`get/tests.rs`：單元測試涵蓋 AC-122-01（JSON-RPC error 顯示含 message 的列）、AC-122-02（正常連線為空狀態）、AC-122-03（HTTP 401 不偽造 JSON-RPC 訊息）、AC-122-04（控制字元不執行終端序列）、AC-122-05（顯示前後連線與核准狀態不變）。

## 驗收條件（REQ-122 §驗收條件）

- AC-122-01：initialize 回傳 JSON-RPC error `{"error":{"code":-32000,"message":"forbidden: bad token"}}`，顯示含 "forbidden: bad token" 的 Server message 列。✅（測試 `json_rpc_error_message_is_captured`、`render_health_json_rpc_error_shows_server_message`）
- AC-122-02：正常連線後 Server message 列為空狀態。✅（測試 `normal_initialize_is_ok`、`render_health_ok_is_empty_state`）
- AC-122-03：HTTP 401（非 JSON-RPC 錯誤體）拒絕時不顯示偽造訊息。✅（測試 `http_401_without_jsonrpc_error_is_unreachable`）
- AC-122-04：含 ESC／CR 等控制字元的 `message` 時，終端輸出不執行該控制序列。✅（測試 `sanitize_terminal_removes_control_characters`、`format_server_message_strips_escape_sequence`、`render_health_strips_control_characters_from_message`）
- AC-122-05：顯示前後伺服器連線狀態與核准狀態皆不變。✅（僅讀顯示，不觸發重連，不改寫 `.mcp.json`；測試 `check_does_not_mutate_config`）

## 驗證結果

- `cargo check --workspace --tests`：通過（無新增警告）
- `cargo test --workspace --no-fail-fast`：1164 passed, 0 failed
- `scripts/py/module_lint.py --report`：MODULE-LINT OK 307（無新違規）

本區塊僅為展示用途，不自動重試、不停用伺服器、不改變核准狀態。僅涵蓋遠端 HTTP MCP 伺服器，不涉及本機 stdio 伺服器。

**已合入：** PR #389 7335d1f5053e5ddf2787b198701f88a2c35615d6（pr_merge.py）
