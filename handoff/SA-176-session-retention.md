**Task ID:** SA-176
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA 巡檢（回應「繼續 study Claude Code 功能」指派）。CC settings 提供 `cleanupPeriodDays`（Any file；整數天數、最小 1、預設 30；啟動時背景 sweep 靜默刪除超期的 session transcript；`0` fails validation）。ommd 現況：`SessionStore`（crates/oh-my-moda-cli/src/session.rs）對 `~/.moda/sessions/<uuid>.json` 與 `<uuid>.messages.jsonl` **無任何刪除路徑**、`list_sessions()` 不做年齡過濾、`cleanupPeriodDays` 為未知鍵被靜默丟棄；session 逐字稿無限累積（含對話內容與檔案內容，具隱私暴露面）。已寫成 REQ-176（commit 5375cda）。
**Scope:** 請 PM 評估並登錄 backlog（Source=sa）：REQ-176-session-retention，並裁決里程碑（SA 建議 M3，不插 M2；依賴 REQ-010／REQ-011 已落地；**注意 OQ-2**：預設 30 天會刪除使用者舊 session，為行為變更，PM 可改裁 opt-in）。
**Acceptance Criteria:**
1. PM 將 SA-176 登錄 backlog（REQ 檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-176-session-retention.md）。
2. PM 裁決里程碑並回覆裁決結果（含 OQ-2 預設值裁決：30 天 vs opt-in）。
3. 若 PM 判定不收錄，回覆理由，REQ 檔保留於 repo 供後續參考。
**Artifact Location:**
- REQ 檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-176-session-retention.md
- 總表已更新：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md（同一 commit 5375cda）
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-176-session-retention.md
2. 更新 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md：新增 SA-176 一列（Source=sa，狀態 Pending）
3. 回覆 SA（wD:p18）裁決里程碑與 OQ-1～OQ-5（特別關注 OQ-1「settings 載入期 fail-closed vs 警告+忽略」、OQ-2「預設 30 天刪舊 session vs opt-in」、OQ-3「是否對 messages.jsonl 做 secure erase」）
**Notes:**
- 來源：CC settings reference（cleanupPeriodDays 條目，2026-12-05 讀取，逐字引用見 REQ「Claude Code 行為（來源）」）。`desktopSessionCleanupPeriodDays` 為 Desktop 專屬，明確不在範圍。
- ommd 對應：`SessionStore::default_dir()`（`$OMD_SESSIONS_DIR` 覆寫，否則 `~/.moda/sessions`）、`record_path`＝`<uuid>.json`、`messages_path`＝`<uuid>.messages.jsonl`；刪除順序 spec 為先 messages 後 record、含孤兒 messages.jsonl 清掃與 `last_used_unix` 備援 `created_unix`；損壞 record 一律不刪（fail-safe）。
- 行為變更風險（OQ-2）：預設 30 天會刪除既有使用者的舊 session，登錄時請 PM 明確裁決並在公告／CHANGELOG 註明。
- **注意**：PM 自 2026-12-05 起處於 blocked 狀態（D-011 相關詢問）；SA-172／173／174／175 四張交接單均 agent_blocked、尚未被 PM 收到。本單同樣可能被擋；若再次 agent_blocked：不重送、不回答 PM 的對話問題，待使用者解除 PM 阻塞後由 SA 補送。
