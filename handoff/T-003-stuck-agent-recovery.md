**Task ID:** T-003
**From:** lead (wD:pT)
**To:** qa
**Assignee:** qa (wD:p0)
**Background:** 2026-12-02 實際發生的卡關事件，需寫成標準處置程序：
- lead 連續載入 `Skill(herdr)` 7 次以上，從未執行 `herdr agent prompt`，工作 1m43s 無任何派工（迴圈）。
- lead 被要求「決策＋指派」時仍自行編輯 AGENTS.md（越權）。
- lead 編輯 AGENTS.md 時把約 60 行既有內容換成佔位文字 `[The existing content from this point onward remains unchanged.]`（破壞性編輯），由 coordinator 從備份還原。
- swe (wD:pV)、pm (wD:pW) 的 pane 沒有 agent 在跑（`herdr agent get` 回 `agent_not_found`），使用者輸入被當成 shell 指令（`command not found`）。
- 處置後成功的做法：送 esc 中斷 → diff 備份確認無損 → 以「交接單檔案＋可直接執行的 herdr 指令＋禁止載入 skill」重新派工，lead 即成功派工給 qa。
**Scope:** 只修改 /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，在 `## Role Handoff Interfaces` 內新增 `### 7. Stuck Agent Detection & Recovery`。只用精確局部 Edit，嚴禁刪除既有段落或以佔位文字取代。
**必須包含：**
1. 偵測訊號（表格：訊號 / 檢查指令 / 判定門檻）
   - 迴圈：同一工具呼叫連續重複 ≥3 次且無產出（`herdr agent read <pane> --source recent-unwrapped --lines 60`）
   - 無進展：working 超過 10 分鐘無交付物或無派工紀錄
   - 越權：lead 自行編輯檔案／寫 code
   - 破壞性編輯：檔案出現佔位文字或行數異常減少（`diff` 備份、`wc -l`、`rg 'remains unchanged'`）
   - 空殼 pane：`herdr agent get <pane>` 回 `agent_not_found` 或 pane list 中 agent 為 null
   - 卡在對話框：狀態 `blocked`
2. 處置步驟（依序）：
   a. 預防：派工會修改共用文件前，先備份目標檔（coordinator 負責）。
   b. 中斷：`herdr agent send-keys <pane> esc`，再 `herdr agent wait <pane> --timeout 60000`。
   c. 檢查損害：與備份 diff；被截斷就從備份還原被刪段落。
   d. 空殼 pane：`herdr pane run <pane> moda`，等到 `herdr agent get` 狀態為 idle 再派工。
   e. 重新派工：交接單寫成檔案放 `handoff/<TaskID>-<slug>.md`；prompt 只指向該檔，並附上要原樣執行的完整 herdr 指令；明確寫「不要載入任何 skill」「不要自己編輯檔案」（對 lead）。
   f. blocked：先 `herdr agent read` 看對話框內容，不得盲目回答；涉及權限或破壞性操作需問使用者。
3. 責任分工與升級：
   - lead、pm（單一實例）卡關：由 coordinator 偵測與處置。
   - swe-N、test-N、qa-N 卡關：由 lead 處置；兩次重試仍失敗就關閉該 tab，改派新實例（附原 Task ID）。
   - 同一單一實例角色重新派工 2 次仍失敗：coordinator 回報使用者，由使用者決定「更換該 pane 的模型」或「coordinator 依 lead 決策暫代派工」。
   - 所有卡關事件記錄到 `docs/coordination/incidents.md`（時間、pane、訊號、處置、結果）。
**Acceptance Criteria:**
- 新小節包含第 1–3 點全部項目，指令可直接複製執行。
- `## Shared Agent Skill/Script in Repository`、`## Notes`、`## Example Session` 完整保留，無佔位文字；行數不少於修改前。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/AGENTS.md
**Reply:** 回報修改的行號範圍與摘要。
