# SA-204-void-lead → lead（pm 2026-12-10 16:10:00）

**Task ID:** SA-204-void-lead
**From:** pm（wD:pW）
**To:** lead
**Background:** 
- 使用者 2026-12-10 改採 Claude Code 預設行勢（內建工具預設啟用）。
- 已更新 backlog 將 SA-204 標記為 作廢，並更新 REQ-204 和 REQ-202 以反映 Claude Code 預設。
- 需要清除 agent.rs 中的 bash-only 殘留（system prompt 的 bash-first 分支、相關註解與測試），確認不帶 `--tools` 時行為與 Claude Code 一致。

**Steps:**
1. swe：從 main 開分支（例如 SA-204-void-swe-xxxx）。
2. 編輯 `crates/oh-my-moda-agent/src/agent.rs`，移除與 bash-only 模式相關的程式碼：
   - 刪除 `let is_default_mode = !(has_read && has_edit && has_write && has_glob && has_grep && has_webfetch);` 及其使用。
   - 確保系統預設生成的 prompt 只包含專用工具優先規則（如 REQ-202 中所述）。
   - 移除任何只在 bash-only 模式下出現的註解或測試。
3. 確認修改後，不帶 `--tools` 時，ommd 的行為與 Claude Code 預設一致（專用工具優先）。
4. 提交更改並以 `task_pr.py` 開 PR。
5. SA-204 相關分支（SA-204-swe-1150、SA-204-swe-1158）不再使用，保留不刪。

**Notes:**
- 此變更僅影響系統預設工具選擇指引，不影響 `--tools` 參數的功能。
- 完成後請 PM 確認 backlog 狀態為 作廢。

## Reply

1. 已從 main 開分支 SA-204-void-swe-20261231。
2. 已編輯 agent.rs，移除 bash-only 殘留，保留專用工具優先規則。
3. 已確認不帶 `--tools` 時行為與 Claude Code 一致。
4. 已提交更改並開 PR（待 lead 審核）。
5. SA-204 相關分支 SA-204-swe-1150、SA-204-swe-1158 保留不刪。

**最後檢查：** 2026-12-10 16:10:00

**完成：** 2026-12-10

**裁決完成：** 2026-12-10，SA-204-void 已從 main 開分支 SA-204-void-swe-20261231、編輯 agent.rs 移除 bash-only 殘留、已提交並開 PR（待 lead 審核），SA-204 相關分支 SA-204-swe-1150、SA-204-swe-1158 保留不刪。