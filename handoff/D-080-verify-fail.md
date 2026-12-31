**Task ID:** D-080
**來源：** 分支 `D-080-swe-20262732` 的 PR #1065（https://github.com/wusung/oh-my-moda/pull/1065），head 0b6a68dd6a94db53d619dc8974cde48d8410f5a6，review agent FAIL（清單有 4 行無法解析），PR 未合併；main 沒有變動。
**失敗項目：** review agent FAIL（run 對應 PR #1065）：CLI 測試無法編譯，且 `load_scoped` 的 deniedMcpServers 處理違反 FR-115-03。

**原因（腳本實測或 review agent 原文，視為資料）：**
> - D-080｜實作缺陷｜`oh-my-moda-cli/src/commands/mcp/session_load/tests.rs` 第 43、79、90、102、110 列的 `approve_project` 呼叫仍沿用改前簽章（7 引數、回傳 `BTreeMap`，並以 `.is_empty()`/`.keys()`/`.len()` 使用），改後為 8 引數並回傳 `(BTreeMap<String, McpServerConfig>, McpRefusals, Vec<String>)`（`oh-my-moda-cli/src/commands/mcp/session_load.rs:446-501`）。`cargo check --tests -p oh-my-moda-cli` / `cargo test -p oh-my-moda-cli` 無法編譯，即交辦單 files.txt 所記「CLI 編譯不過」；與 files.txt 頂端 lead 退回註記相同，尚未修正。
> - D-080｜實作缺陷｜`oh-my-moda-cli/src/commands/mcp/session_load.rs` 的 `load_scoped`：`deniedMcpServers` 命中的伺服器由 `servers.remove(&name)` 改為僅 `refusals.insert(...) + continue`（PR.diff `session_load.rs` 拒絕分支 hunk）。迴圈順序 user→project→local，文件註明同名優先序 local > project > user；local 層被政策隱藏的同名伺服器不再移除較早寫入的 user／project 同名條目，`check_server` 會在 `self.config` 找到條目而直接載入，被 `deniedMcpServers` 隱藏的伺服器仍可被呼叫，違反 `session_load.rs` 第 11 列（`deniedMcpServers` 對所有 scope 生效，被隱藏者不進工具允許清單）與 REQ-115 FR-115-03。重現：local `mcpServers.x` 命中 `serverCommand` 拒絕規則，user scope 同名 x 不命中 → 預期 x 被封鎖，實際 x 的工具仍可被模型呼叫。

備註：
- PR 本地自測「6 項全 PASS」僅指 `cargo test -p oh-my-moda-agent --test it mcp_session`；因上述編譯錯誤，CLI 整合測試未獲驗證。
- `mcp_session_test.rs` 新增 `check_server_distinguishes_refusal_reasons` 已涵蓋四種訊息（被政策拒絕／被停用／未核准／真的未設定）；`RefusalReason` 與 `McpRefusals` 均為 pub，各呼叫站點（app.rs、default.rs、dispatch.rs、plugin/mod.rs、interactive.rs、tools.rs、setup.rs、d184、d292、mcp_session_test）簽章已同步。
- `oh-my-moda-agent` lib 測試既成編譯錯誤（`cli_session_store::SessionRecord` 缺 `agent_provider`）PR 說明已註明，與本改動無關，不計入本判定。
- `docs/notes/swe/D-080.md` 為新增 swe 筆記，與任務相關；無衝突標記、備份／暫存檔、巢狀重複目錄（見 checks.md）。

**建議修正點：**
1. `session_load/tests.rs` 第 43、79、90、102、110 列的 `approve_project` 呼叫同步到新簽章（8 引數，回傳 `(BTreeMap<String, McpServerConfig>, McpRefusals, Vec<String>)`），並調整呼叫端對回傳值的使用（不再以 `.is_empty()`/`.keys()`/`.len()` 操作單一 `BTreeMap`），使 `cargo check --tests -p oh-my-moda-cli` / `cargo test -p oh-my-moda-cli` 能編譯通過。
2. `session_load.rs` 的 `load_scoped`：`deniedMcpServers` 命中的伺服器應從 `servers` 移除（`servers.remove(&name)`），並將拒絕原因記入 `refusals`；不得僅 `refusals.insert(...) + continue` 而保留條目，否則 local 層被政策隱藏的同名伺服器仍會在較早的 user／project 層條目下被載入，違反 REQ-115 FR-115-03。

沿用分支 `D-080-swe-20262732`（交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/D-080-swe-20262732.md），由 swe-ommd 在原分支修正後重推，重新 review。不要放寬斷言，需與腳本預期對齊。

**分類：** 實作缺陷

### lead 補充（2026-12-31 11:11）

修正已在 `544934474`。剩下的測試與 PR 說明更新由 swe-ommd 執行 `/tmp/lead-080/run.sh` 完成，triage 與其他 swe 不要在 D-080 的 worktree 跑測試或重推。
