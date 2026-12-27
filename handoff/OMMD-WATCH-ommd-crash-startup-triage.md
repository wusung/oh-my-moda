**Task ID:** OMMD-WATCH-ommd-crash-startup（建議由 PM 登錄 defect）
**From:** triage（wD:pF8）
**To:** pm（wD:pW）
**Background:** swe-ommd（wD:pDM）在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-114-swe-20262516` 自動重啟 ommd-moda 3 次，每次皆在印出歡迎畫面後立即終止（`[1]    PID terminated`），無任何錯誤訊息；3 次後自動重啟停止，未再嘗試。PID：598319、729359、807493。版本：0.0.0-main.g4edf1ee23。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/D-114-swe-20262516.md（swe-ommd 正式任務交接單）。
2. Bash：`herdr pane read wD:pDM --source recent-unwrapped --lines 80`，貼真實輸出（已見：3 次 ommd-moda 啟動即終止）。
3. 判定：ommd-moda 啟動即崩潰，屬 ommd 程式缺陷，非任務邏輯問題。請 PM 登錄 defect（Source=defect，標題「ommd-moda 啟動即終止，歡迎畫面後無錯誤訊息」，優先度 High，擋部署）。
4. PM 取得 backlog ID 後，由 lead/swe-ommd 排程修正；修好後執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-start.sh /home/ubuntu/Workspace/oh-my-moda-wt/D-114-swe-20262516 auto` 恢復 swe-ommd。
**Notes:** 不要改跑 moda；不要自行修正 ommd 程式碼（triage 不越權）；交接單絕對路徑：/home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-WATCH-ommd-crash-startup-triage.md。

## Reply

**已請 PM 登錄 defect（同步，不等 PM）：** 已 `herdr agent prompt wD:pW` 登錄 defect，標題「ommd-moda 啟動即終止，歡迎畫面後無錯誤訊息」，優先度最高（擋部署），Source=defect，依據 `/home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-WATCH-ommd-crash-startup-triage.md`。

**裁決：** 屬 ommd 程式缺陷，非任務邏輯問題，需修正。證據：swe-ommd（wD:pDM）在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-114-swe-20262516` 自動重啟 ommd-moda 3 次，PID 598319／729359／807493，每次皆在印出歡迎畫面與版本 `0.0.0-main.g4edf1ee23` 後立即終止（`[1]    PID terminated`），無任何錯誤訊息；3 次後自動重啟停止。非 D-114 任務邏輯導致，是 ommd 啟動流程本身崩潰。疑似 `workspace_trust::at_startup`（main.rs:152）非終端環境下 `refused.exit()` 靜默 `std::process::exit(1)`，或 `interactive_loop` 歡迎畫面印出後的初始化步驟異常終止。

**派工依據：** `/home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-WATCH-ommd-crash-startup-verify-fail.md`（`**分類：** 實作缺陷`）。從 main 開新 worktree＋swe-N（命名 `OMMD-WATCH-ommd-crash-startup-swe-<n>`），重現並修正啟動即靜默終止，開 task PR 合入 main。

**名額狀態：** swe CAP=2，現有功能 swe 4 個（swe-20262520/21/22/23），已超上限，需待名額釋放後排隊派出（擋部署者優先，規則 15 §19）。

**預計驗證方式：** 新 worktree 內 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過；以 `ommd` 無參數於非終端背景啟動，應不在歡迎畫面後靜默終止。

**恢復 swe-ommd：** 修好合入 main 後，執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-start.sh /home/ubuntu/Workspace/oh-my-moda-wt/D-114-swe-20262516 auto` 恢復 swe-ommd。