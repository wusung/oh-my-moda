**Task ID:** BATCH-20261206-1301
**From:** coordinator
**To:** lead（wD:pT）
**Background:** 批次 1301（SA-001、SA-008）13:01 開始；develop 上的 test 沒過後，platform 沒有寫 verify-fail，而是自行改程式碼（13:47～18:06，卡 1h17m）：`tool_render.rs` 把 `color_enabled()` 寫死為 `false`、`agent.rs` 新增預設 system prompt 並放寬測試斷言。AGENTS.md：platform 不修改程式碼。使用者 2026-12-06 裁決：**還原**。coordinator 已備份 diff 到 `/home/ubuntu/Workspace/oh-my-moda/handoff/backup/BATCH-20261206-1301/platform-overreach.diff`，已 `git restore` 這兩檔，批次 worktree 現為乾淨的 d68e4cb；platform 已被 esc 中斷。
**Scope:** 技術裁決（lead）：失敗歸因與後續；lead 不改程式碼。
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-1301 status --short; git -C /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261206-1301 log --oneline -3`，貼真實輸出確認已還原。
2. Read 備份 diff，判斷失敗的測試屬 SA-001 還是 SA-008（或 develop 既有問題）。
3. 交接單給 platform（wD:pZ）：依 BATCH-20261206-1301-platform.md 繼續，**不得修改程式碼**；沒過的測試照 AGENTS.md Git Worktree §4 寫 `handoff/<TaskID>-verify-fail.md`（含 `**分類：**` 行），無法歸因寫 `DEVELOP-TEST-fail-<hash>-lead.md`，再以 `batch-done.sh 20261206-1301 --test-fail` 結束本輪。
4. 在本檔 Reply 記錄裁決與理由。
**Notes:** 不要載入任何 skill；不送 coordinator。

## Reply
