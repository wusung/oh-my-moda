**Task ID:** OMMD-WATCH-todowrite-create（待 PM 登錄 defect 後確認 backlog ID）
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

**需請 PM 登錄 defect：** docs/bootstrap/ommd-watch.md 第 12207 行（2026-12-27 03:01:00）回報 todowrite create 缺 content 參數重複失敗（≥3 次，卡在同一工具呼叫），backlog 中無直接對應項目，屬新缺陷，建議歸屬 triage。缺陷登錄由 PM 執行（Source=defect），登錄後由 lead/swe-ommd 依 backlog ID 排程；triage 不自行定需求、不自行改程式碼、不派 swe。已通知 PM（見 Steps 第 3 步）。
