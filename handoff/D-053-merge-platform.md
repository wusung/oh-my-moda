**Task ID:** D-053
**PR:** #461 https://github.com/wusung/oh-my-moda/pull/461
**分支：** D-053-swe-20261922
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-053-swe-20261922
**Head：** 0b0a07ce797d514f171fa4b6b3d974b51302fd88
**標題：** D-053: mcp scope 儲存與欄位對齊 Claude Code
**開立：** task_pr.py 2026-12-20 08:56:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-053
**分支：** D-053-swe-20261922
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-053-swe-20261922
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-053-swe-20261922.md

## git log --oneline main..HEAD
0b0a07ce7 D-053: mcp local scope 改存 ~/.ommd.json、type 欄位、OAuth discovery、--no-browser、拒絕 ws

## 改動（crates/oh-my-moda-cli/src/commands/mcp/）
- `config/local_store.rs`（新）：local scope 存 `~/.ommd.json` 的 `projects.<cwd>.mcpServers`；讀→改→寫保留其他鍵，同目錄暫存檔＋rename 原子寫入，權限 0600；既有 `projects` 不是物件時拒絕覆寫。不讀寫 `~/.claude.json`。
- `config/compat.rs`（新）：讀取時 `type` 優先，沒有才讀舊 `transport`；寫入只用 `type`。
- `config.rs`：`transport` 欄位序列化為 `type`；新增 `load_scope`／`save_scope`／`scope_location`；`list_all` 依 local → project → user 讀取。
- `add.rs`、`add_json.rs`、`add_from_claude_desktop.rs`、`remove.rs`、`get.rs`：改呼叫 `load_scope`／`save_scope`（只改呼叫點）；remove 未指定 scope 時依序找 local、project、user。
- `reset_project_choices.rs`：只處理 project scope（`./.mcp.json`）。
- `add/websocket.rs`（新）：`--transport ws|wss|websocket` 或 `ws://`／`wss://` 目標拒絕，stderr 列出 stdio、sse、http，exit≠0。
- `oauth_discovery.rs`（新）：RFC 9728 `/.well-known/oauth-protected-resource<path>`（再試根）取 `authorization_servers[0]`（取不到以伺服器 origin 當 AS，MCP 2025-03-26 相容），再 RFC 8414 `/.well-known/oauth-authorization-server<path>`（再試根）取 `authorization_endpoint`／`token_endpoint`；失敗退回 `<server>/oauth/authorize`，並在 stderr 註明。使用 `oh_my_moda_model::tls::client_builder()`（SA-261 TLS 政策）。
- `browser.rs`（新）：使用 xdg-open／open／rundll32 開啟，不加相依。
- `login.rs`：帶 `--no-browser` 只印 URL；沒帶時嘗試開瀏覽器，失敗則印 URL。token 交換使用探索到的 `token_endpoint`。
- `mod.rs`：依字母序登記 `browser`、`oauth_discovery`。
- 既有單元測試（`tests.rs`、`add_json/tests.rs`）改用 project scope，避免寫入真實的 `~/.ommd.json`。

## 偏離交接單之處
- discovery 依 RFC 把 path 插在 well-known 之後（`<origin>/.well-known/...<path>`），而非字面上的 `<server>/.well-known/...`，並以根路徑當後備。

## 驗收條件（crates/oh-my-moda-cli/tests/d053_mcp_scope.rs，HOME＝tempdir，HTTP 只用 127.0.0.1 stub）
- (a) `add --scope local` 寫入 `<HOME>/.ommd.json` 的 projects 區，`./.mcp.json` 不存在，權限 0600，保留其他鍵
- (b) `--scope project` 寫入 `./.mcp.json`，欄位為 `type`
- (c) `"transport":"http"` 與 `"type":"http"` 都能被 list／get 讀出
- (d) `reset-project-choices` 不影響 local server
- (e) ws 被拒，exit≠0
- (f) discovery 成功時授權 URL 取自 `authorization_endpoint`；404 時退回舊 URL
- (g) 帶 `--no-browser` 不呼叫 xdg-open，只印 URL；沒帶時會呼叫

## 測試
- `cargo check --workspace --tests` 通過
- `cargo test --workspace --no-fail-fast`：只有 `plugin::install::install_command_timed_out_sets_command_failed` 失敗（已知干擾 D-054），單獨重跑 9 passed
- `module_lint`：MODULE-LINT OK 372

## 不在範圍
- user scope 位置（`~/.claude/mcp.json`）維持不變。
- 執行期（agent）載入 local scope 的 `~/.ommd.json` 伺服器不在本單範圍。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
