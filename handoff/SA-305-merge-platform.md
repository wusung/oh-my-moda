**Task ID:** SA-305
**PR:** #605 https://github.com/wusung/oh-my-moda/pull/605
**分支：** SA-305-swe-20262211
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20262211
**Head：** ea891abed665959e60ab59fb6c1b16cd1110b46d
**標題：** SA-305: MCP 工具分頁、命名、衝突、list_changed 與 resources 工具
**開立：** task_pr.py 2026-12-22 22:04:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** SA-305（剩餘範圍，REQ-287）
**分支：** SA-305-swe-20262211
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20262211
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-305-swe-20262211.md
**Commits（main..HEAD）：**
- ea891abed SA-305: 還原 loop_.rs 模組化基準為 main 的值，修正合併後 lint 超標
- 67414b1dd Merge branch 'main' into SA-305-swe-20262211
- bb2adfbb6 SA-305: MCP 工具分頁、命名、衝突、list_changed 與 resources 工具

補齊 REQ-287 剩餘範圍：每個 MCP server 的工具以 `mcp__<server>__<tool>` 完整、可預期地提供給模型。

## 本次修正（CI run 51066010205，job=lint）
- **原因**：前一輪把 `loop_.rs` 的模組化基準由 1174 下修到 1164；併入 main（D-106 增加 6 行）後該檔為 1170 行，module_lint 失敗。
- **修正**：併入 main（無衝突），基準還原為 main 的 1174。本任務對該檔是淨增 4 行，不應下修。產品程式碼沒有改動。
- lint job 的其他步驟：gitleaks、doc-refs、bash_lint 本機通過；clippy 本機禁跑，由 CI 判定。

## 行為變更
- **通用 `mcp` 工具移除**，模型不再看到它；resources 改由 `ListMcpResourcesTool`、`ReadMcpResourceTool` 提供（至少一個 server 連上才有）。`/mcp`、`ommd mcp` 不變；`--tools mcp` 仍接受但沒有作用。
- **命名正規化**：`A-Z a-z 0-9 _ -` 以外的字元換成 `_`，呼叫 server 時仍用原名。
- 正規化後同名的工具全部不註冊，stderr 說明衝突。
- 移除 64 個工具的數量上限，改限制名稱長度：`/v1/messages` 128、`/chat/completions` 64。
- `tools/list` 取完所有分頁，整體受 `MCP_TIMEOUT` 限制（原本誤用 `MCP_TOOL_TIMEOUT`，預設 600 秒）。
- 收到 `notifications/tools/list_changed` 後，下一次模型請求前更新工具；失敗保留原清單。
- 多個 server 平行啟動；送出的工具清單固定依名稱排序。
- 權限規則：
  - deny／ask 接受 `mcp__<server>`、`mcp__*`，以原名書寫也有效；裸名 deny 的工具不送給模型。
  - allow 必須以 `mcp__<server>__` 起頭，且帶括號的 allow 不再放行；不生效的 allow 會印警告。
- `--permission-prompt-tool` 改走 session 的 MCP 連線，接受正規化名稱。
- `--restricted` 的 `allowedCommands` 現在也套用到個別工具。
- MCP 工具回 `isError` 時，錯誤訊息包含 server 的文字。

## 測試
- `sa305_mcp_tools.rs`：stub stdio server＋本機假端點的黑箱測試，修正前多數失敗。
- 名稱長度兩種端點上限、權限規則與命名各有單元測試。
- 改寫：依賴通用 `mcp` 工具的 agent 測試合併為 `mcp_session_test.rs`；`evaluate_mcp_rules_priority…` 的 allow 改為不帶括號（FR-287-09）。

AC-287-13（真實模型）留給 qa。

結果：併入 main 後全套 147 個測試執行檔 2095 passed、0 failed、1 ignored；doctest exit 0；`MODULE-LINT OK`（`--base main`）。測試執行檔以 `cargo test --no-run` 編譯後平行執行；`sa201_paste_collapse` 有 2 個測試在本機高負載時逾時一次，重跑通過。clippy 由 CI 判定。

## 主要檔案
- `oh-my-moda-agent/src/tool/mcp/`：由單檔拆成命名、個別工具、resources、清單更新。
- `oh-my-moda-mcp`：`paging.rs`（分頁）、`reader.rs`（通知）、`pool.rs`（每個 server 各自的鎖，才能平行啟動）。
- `oh-my-moda-config`：`mcp_names.rs`（正規化）、`permission_rules/mcp.rs`（MCP 規則，自 `permission_rules.rs` 移出）。

## 驗收條件
AC-287-01～12 各有測試，對應表在交接單 Reply。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #605 2a608aca697dd50ce6747e9b00ea7aa639eff516（pr_merge.py）
