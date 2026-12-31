**Task ID:** PR-1065-review-fail
**From:** pr-merge.sh（自動產生）
**To:** PM（wD:pW）
**Assignee:** PM 裁決；需求面問題由 PM 協同 SA（wD:p18）釐清
**Background:** 分支 `D-080-swe-20262732` 的 PR #1065（https://github.com/wusung/oh-my-moda/pull/1065）不合併；main 沒有變動。各 head 的退回原因見下方各段（每段只對該 head 有效）。
**Steps:**
1. Read 最新一段的意見；需要時 `git -C /home/ubuntu/Workspace/oh-my-moda diff main...D-080-swe-20262732` 看改動；需求面 Read 該任務的 REQ（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/）。
2. 對該段的 head 裁決：**修正** → 以 Write／Edit 工具寫（或在檔尾追加）/home/ubuntu/Workspace/oh-my-moda/handoff/D-080-verify-fail.md（意見、建議修正點、`**分類：** 實作缺陷` 或 `**分類：** 需求待釐清`），推進器依分類開 swe 在原分支修、重推後重新 review；**放行** → 在 Reply 寫一行 `**放行：** <該段的 head 40 位>`：此 head 不再因 Request changes、使用者的 label review-fail 或 review 清單無法採用而退回（清單無法採用時視同 review PASS），照常走分級、CI、合併；**撤下** → 改 backlog 狀態並寫理由，請使用者在 GitHub 關閉 PR，把 /home/ubuntu/Workspace/oh-my-moda/handoff/D-080-merge-platform.md 移到 /home/ubuntu/Workspace/oh-my-moda/handoff/archive/。
3. 在本單最後的 Reply 區寫裁決與理由，最後一行寫 `**裁決完成：** <該段的 head 40 位> <日期時間>`（推進器看到該 head 的這行才停止通知）。

## 退回（head 0b6a68dd6a94db53d619dc8974cde48d8410f5a6）：review agent FAIL（清單有 4 行無法解析）

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [review agent 判定（handoff/PR-1065-review.md）]
> **Head：** 0b6a68dd6a94db53d619dc8974cde48d8410f5a6
> **Review：** FAIL
> - D-080｜實作缺陷｜`oh-my-moda-cli/src/commands/mcp/session_load/tests.rs` 第 43、79、90、102、110 列的 `approve_project` 呼叫仍沿用改前簽章（7 引數、回傳 `BTreeMap`，並以 `.is_empty()`/`.keys()`/`.len()` 使用），改後為 8 引數並回傳 `(BTreeMap<String, McpServerConfig>, McpRefusals, Vec<String>)`（`oh-my-moda-cli/src/commands/mcp/session_load.rs:446-501`）。`cargo check --tests -p oh-my-moda-cli` / `cargo test -p oh-my-moda-cli` 無法編譯，即交辦單 files.txt 所記「CLI 編譯不過」；與 files.txt 頂端 lead 退回註記相同，尚未修正。
> - D-080｜實作缺陷｜`oh-my-moda-cli/src/commands/mcp/session_load.rs` 的 `load_scoped`：`deniedMcpServers` 命中的伺服器由 `servers.remove(&name)` 改為僅 `refusals.insert(...) + continue`（PR.diff `session_load.rs` 拒絕分支 hunk）。迴圈順序 user→project→local，文件註明同名優先序 local > project > user；local 層被政策隱藏的同名伺服器不再移除較早寫入的 user／project 同名條目，`check_server` 會在 `self.config` 找到條目而直接載入，被 `deniedMcpServers` 隱藏的伺服器仍可被呼叫，違反 `session_load.rs` 第 11 列（`deniedMcpServers` 對所有 scope 生效，被隱藏者不進工具允許清單）與 REQ-115 FR-115-03。重現：local `mcpServers.x` 命中 `serverCommand` 拒絕規則，user scope 同名 x 不命中 → 預期 x 被封鎖，實際 x 的工具仍可被模型呼叫。
> 
> 備註：
> - PR 本地自測「6 項全 PASS」僅指 `cargo test -p oh-my-moda-agent --test it mcp_session`；因上述編譯錯誤，CLI 整合測試未獲驗證。
> - `mcp_session_test.rs` 新增 `check_server_distinguishes_refusal_reasons` 已涵蓋四種訊息（被政策拒絕／被停用／未核准／真的未設定）；`RefusalReason` 與 `McpRefusals` 均為 pub，各呼叫站點（app.rs、default.rs、dispatch.rs、plugin/mod.rs、interactive.rs、tools.rs、setup.rs、d184、d292、mcp_session_test）簽章已同步。
> - `oh-my-moda-agent` lib 測試既成編譯錯誤（`cli_session_store::SessionRecord` 缺 `agent_provider`）PR 說明已註明，與本改動無關，不計入本判定。
> - `docs/notes/swe/D-080.md` 為新增 swe 筆記，與任務相關；無衝突標記、備份／暫存檔、巢狀重複目錄（見 checks.md）。

## Reply

### 裁決（PM）：修正

head 0b6a68dd6a94db53d619dc8974cde48d8410f5a6（PR #1065，分支 D-080-swe-20262732）review agent FAIL，兩個原因皆屬實作缺陷，必須修正後重推重新 review：

1. `session_load/tests.rs` 第 43、79、90、102、110 列的 `approve_project` 呼叫仍沿用改前簽章（7 引數、回傳 `BTreeMap`），導致 `cargo check --tests -p oh-my-moda-cli` / `cargo test -p oh-my-moda-cli` 無法編譯（CLI 編譯不過，與 files.txt 頂端 lead 退回註記相同，尚未修正）。
2. `session_load.rs` 的 `load_scoped`：`deniedMcpServers` 命中的伺服器改為僅 `refusals.insert(...) + continue` 而不從 `servers` 移除，導致 local 層被政策隱藏的同名伺服器仍可被載入呼叫，違反 FR-115-03。

派工：由 swe-ommd 沿用原分支 `D-080-swe-20262732`（交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/D-080-swe-20262732.md）修正，重推後重新 review；不要放寬斷言，需與腳本預期對齊。已寫 /home/ubuntu/Workspace/oh-my-moda/handoff/D-080-verify-fail.md（意見、建議修正點、分類：實作缺陷）。

**裁決完成：** 0b6a68dd6a94db53d619dc8974cde48d8410f5a6 2026-12-31 10:57
