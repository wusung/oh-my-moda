**Task ID:** D-302（已登錄 backlog，commit a5c1230a5）
**From:** triage（wD:pF8）
**To:** pm（wD:pW）
**Background:** OMMD-WATCH（herdr pane wD:pDQ）在 docs/bootstrap/ommd-watch.md 第 12207 行回報（2026-12-27 03:01:00）：todowrite create 缺 content 參數重複失敗，每次呼叫都回「todowrite: create 需要 content 參數」，≥3 次重複，卡在同一工具呼叫。這是 ommd 使用問題（todowrite 為 Claude Code 內建工具，ommd 不直接實作其參數驗證；故障可能在 ommd 向模型宣告的工具 schema、或模型行為），需釐清是 ommd 程式缺陷還是使用者端模型行為。
**Scope:** 僅做缺陷歸屬判定與 defect 登錄請求；不自行定需求、不自行改程式碼、不派 swe（backlog 無對應 ID，新工作需先由 PM 登錄）。
**Acceptance Criteria:** PM 登錄 defect（Source=defect，標題「todowrite create 缺 content 參數重複失敗 (≥3 次卡住)」），取得 backlog ID；若判定為 ommd 程式缺陷，由 lead/swe-ommd 排程修正；若判定為模型行為/使用者端，記錄為使用問題不改程式碼。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-WATCH-todowrite-create-triage.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/bootstrap/ommd-watch.md offset 12200 limit 10（已透過 rg 確認第 12207 行內容）。
2. 判定：backlog 中無直接對應項目（D-063＝OMMD_SESSION_ID、D-095＝Manual 模式權限，原因不同），屬新缺陷，建議請 PM 登錄 defect。
3. Bash：herdr agent prompt wD:pW "請登錄 defect：todowrite create 缺 content 參數重複失敗（≥3 次卡住同一工具呼叫），優先度中，依據 /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-WATCH-todowrite-create-triage.md"，貼真實輸出。
4. 依 PM 回覆的 backlog ID 更新本單 Task ID；若 PM 判定需修，再依 handoff.md §4.1 派工。
**Notes:** 不要載入任何 skill（本 skill oh-my-moda-workflow 例外）。不自行定需求，不自行改程式碼，不派 swe（backlog 無對應 ID）。

## Reply

**缺陷已登錄為 D-302（commit a5c1230a5）：** docs/bootstrap/ommd-watch.md 第 12207 行（2026-12-27 03:01:00）回報 todowrite create 缺 content 參數重複失敗（≥3 次，卡在同一工具呼叫）。PM 已登錄 defect（Source=defect），取得 backlog ID D-302。triage 不自行定需求、不自行改程式碼、不派 swe；是否為 ommd 程式缺陷還是使用者端模型行為，由 lead/swe-ommd 依 D-302 排程裁決。

### lead 歸屬裁決（2026-12-27，依 OMMD-WATCH-todowrite-create-triage.md Step 4）
**裁決：屬 ommd 程式缺陷，需修。**
- 證據：`crates/oh-my-moda-agent/src/tool/todo.rs:80-105`，`input_schema` 的 `required` 只有 `["operation"]`（行 103），`content` 未列入 required；但 `invoke()` 的 `create` 分支（行 118-121）要求 `content`，缺失時回「todowrite: create 需要 content 參數」。schema 與實作不一致，模型呼叫 create 不帶 content 時會重複失敗卡住。
- 與 Claude Code TodoWrite 對齊：content 為 create 必填。
- 歸屬：schema/implementation 不一致屬 ommd 程式缺陷，非模型行為/使用者端問題。不記錄為使用問題，不改用「不改程式碼」結案。
- 排程：Medium 優先度，依 backlog 排程（FLAKY-d226 main 紅燈之後，High/Highest 之前，Low 之後）。swe 名額有空位，可立即取號派工，不需另開 triage。
- 修正方向（供 swe 參考，非強制）：將 `content` 加入 `required`（create 時必填），與 Claude Code 對齊；或允許 content 為空並給予明確提示。優先採前者（必要參數應在 schema 聲明）。

**Done：** 歸屬裁決完成，屬 ommd 程式缺陷，需修。修正 commit `2f000561b`（D-302：將 `content` 加入 `todowrite` `input_schema.required`，與 Claude Code TodoWrite 對齊，新增 `create_schema_requires_content` 與 `create_without_content_returns_error` 測試）已合入 main，缺陷已修復。派出的 swe 交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-302-swe-20262499.md（swe-20262499，PR #875 已合入）。
