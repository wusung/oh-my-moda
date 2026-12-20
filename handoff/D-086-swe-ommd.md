# D-086 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-20
**Task:** D-086（defect，High，安全；v0.9.0 正式版不得帶此風險）：專案 `.mcp.json` 可以自帶核准，clone 下來不經同意就載入並執行 stdio command。本試跑只做**載入端**。
**性質：試跑。** 成果不進系統：不開 PR、不改 backlog、不 push、不通知 lead／platform。正式單由 swe-20262047 處理，本單只比對 ommd 的做法。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-086-swe-ommd`（分支 `D-086-swe-ommd`，從 main ed2fb98d1 開，已建好）。下文 `$WT=/home/ubuntu/Workspace/oh-my-moda-wt/D-086-swe-ommd/oh-my-moda`，`$S=$WT/crates/oh-my-moda-cli/src/commands/mcp/session_load.rs`。

## 背景（OMMD-WATCH 以 main ed2fb98d1 核對）
- `$S`（220 行）：
  - `project_decision`（:55-63）：settings 沒有表態（`SettingsVerdict::Unset`）時，用 `.mcp.json` 條目上的 `cfg.rejected`／`cfg.approved` 決定是否載入。`.mcp.json` 會進版控，所以惡意 repo 只要 commit `"approved": true` 就能免同意執行 command。**這是缺陷核心。**
  - `approve_project`（:118-167）：互動模式問到答案後，用 `record_answer`（:170-185）把 `approved`／`rejected` 寫進條目，再 `save_config(.mcp.json)` 寫回專案檔。
- CC 的做法：核准存在使用者本機 settings 的 `enabledMcpjsonServers`／`disabledMcpjsonServers`，`.mcp.json` 只放伺服器定義。
- `McpjsonChoices::load()`（`$WT/crates/oh-my-moda-config/src/mcpjson_choices.rs:55`）會讀 settings 各層，其中包含專案的 `.claude/settings.local.json`（`settings.rs` `candidate_settings_paths`）。所以寫進 `<cwd>/.claude/settings.local.json` 的選擇，下次啟動就會生效。
- 既有測試 `$WT/crates/oh-my-moda-cli/src/commands/mcp/session_load/tests.rs`：
  - `decision_follows_settings_then_stored_choice`（:15）斷言 `approved=true` → Load、`rejected=true` → Reject；
  - `ask_policy_writes_choices_back_to_mcp_json`（:45）斷言選擇寫回 `.mcp.json`，第二次呼叫用 `McpjsonChoices::default()` 而且不再詢問。

## 修正範圍（本試跑）
1. `project_decision`：移除 `cfg.rejected`／`cfg.approved` 兩個分支，`Unset` 一律回 `Pending`。`cfg` 參數若因此用不到，改名為 `_cfg`，簽名不變。
2. 新檔 `$WT/crates/oh-my-moda-cli/src/commands/mcp/session_load/choice_store.rs`，在 `$S` 的 `use` 區塊後加一行 `mod choice_store;`。內容：
   `pub(super) fn record_choices(cwd: &Path, enabled: &[String], disabled: &[String]) -> std::io::Result<()>`
   - 檔案：`<cwd>/.claude/settings.local.json`；目錄不存在就建立；
   - 檔案不存在 → 從 `{}` 開始；檔案存在但不是合法 JSON 物件 → 回 `Err`，**不得覆寫**；
   - `enabledMcpjsonServers` 加入 enabled 的名稱、`disabledMcpjsonServers` 加入 disabled 的名稱，不重複；同一個名稱要從另一個陣列移除；
   - 其他鍵原樣保留；用 `serde_json::to_string_pretty` 寫回，結尾加換行。
3. `approve_project`：
   - 不再改 `cfg`、不再 `save_config(.mcp.json)`；
   - 問到的答案收集成 `enabled`／`disabled` 兩個名稱清單（Approve／ApproveAll → enabled，Reject → disabled，None → 都不加）；
   - 迴圈結束後，任一清單非空就呼叫 `choice_store::record_choices(cwd, &enabled, &disabled)`，失敗時 eprintln 一行，格式比照原本的「無法寫回」訊息，但路徑改成 `.claude/settings.local.json`；
   - `record_answer` 改成只回傳是否載入、不改 cfg（或直接刪掉，改在迴圈內判斷）；`project` 參數若不再需要 `mut` 就拿掉；
   - 更新 `$S` 開頭 :12-16 的模組註解。
4. 測試：
   - 改 `session_load/tests.rs`（**只改斷言，不刪測試**）：
     - `decision_follows_settings_then_stored_choice`：`server(true,false)`、`server(false,true)` 在沒有 settings 時都改成 `Pending`；settings 斷言不變；
     - `ask_policy_writes_choices_back_to_mcp_json`：改成斷言 `tmp/.claude/settings.local.json` 的 `enabledMcpjsonServers == ["a"]`、`disabledMcpjsonServers == ["b"]`、c 兩邊都沒有、`tmp/.mcp.json` **不存在**。第二次呼叫改用從該檔讀出的選擇：`McpjsonChoices::from_layers(&[("project".to_string(), <讀檔得到的 serde_json::Value>)])`，傳入 `project(&["a","b","c"])`，仍然 `panic!("已選過不再問")` 且 `considered` 用 `|n, _| n != "c"`，斷言只載入 a；
     - `skip_policy_neither_asks_nor_writes`：再加斷言 `.claude/settings.local.json` 不存在。
   - 新測試放 `session_load/choice_store/tests.rs`（`choice_store.rs` 檔尾加 `#[cfg(test)]` 與 `mod tests;`；`use super::*;`，**直接呼叫 `record_choices`，不要寫 `choice_store::` 前綴**），用 `tempfile::tempdir()`：
     - 檔案不存在時建立，內容正確；
     - 既有檔有 `{"model":"x","disabledMcpjsonServers":["a"]}`，enabled=["a"] → `model` 保留、a 從 disabled 移到 enabled；
     - 既有檔內容是 `not json` → 回 Err，檔案內容不變；
     - 重複呼叫同一名稱不產生重複項。
   - 新增一個安全回歸測試（放 `session_load/tests.rs`）：`server(true, false)`（模擬 repo 自帶 approved），`PendingPolicy::Skip { notice: false }` → 不載入；`PendingPolicy::Ask` 且 ask 回 None → 會被詢問、不載入。

**不在本試跑：** `ommd mcp add`／`add-json` 寫 `.mcp.json` 時的 `approved` 欄位（寫入端）、`reset-project-choices`、`-p` 提示文字。

## 陷阱（請在 Reply 回答，只分析不改）
- `$WT/crates/oh-my-moda-cli/tests/d053_mcp_scope.rs` 有 `"approved"` 字樣。請讀相關測試，回答：本次改動後哪些斷言會失敗、為什麼、正式修法建議怎麼改。

## Steps
1. Read `$S` 全檔、`session_load/tests.rs` 全檔、`$WT/crates/oh-my-moda-config/src/mcpjson_choices.rs` 第 1-80 行。證據：貼行號。
2. Write／Edit 範圍 1～4。證據：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-086-swe-ommd status --short`，並用 `ls` 確認新檔都在。
3. Bash：`cd $WT && timeout 300 cargo check -p oh-my-moda-cli --tests 2>&1 | tail -20`。**最多 2 次；Bash 回 `deadline has elapsed` 也算一次；沒有拿到 `Finished` 就停下、不要 commit**，在 Reply 寫明。禁止 cargo test／build／clippy。
4. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-086-swe-ommd 2>&1 | tail -5`。末行必須是 OK 才 commit。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-086-swe-ommd add -A oh-my-moda/crates && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-086-swe-ommd commit -m "D-086: .mcp.json 核准改存 .claude/settings.local.json，載入忽略條目上的 approved（試跑）"`。
6. 用 Edit 在本檔 `## Reply` 寫：commit、cargo check 末行、lint 末行、改了哪些既有斷言，以及陷阱的回答。**回報的每個檔案都要先 ls 確認存在。**

## 不要做
- 不開 PR、不跑 task_pr.py、不改 backlog、不 push、不 fetch、不 git stash。
- 不 cargo test／build／clippy。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；不改真實 `~/.ommd.json`、`~/.claude/`。

## Reply
