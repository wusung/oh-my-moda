**Task ID:** OMMD-WATCH-ommd-crash-startup
**來源：** 推進器（swe-ommd 監控 pane wD:pDM 回報，OMMD-WATCH-ommd-crash-startup-triage.md）
**失敗項目：** ommd-moda 啟動即終止（歡迎畫面後無錯誤訊息）
**分類：** 實作缺陷

**根因與歸屬：**
swe-ommd（wD:pDM）在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-114-swe-20262516` 自動重啟 ommd-moda 3 次，PID 598319／729359／807493，每次皆在印出歡迎畫面與版本 `0.0.0-main.g4edf1ee23` 後立即終止（`[1]    PID terminated`），無任何錯誤訊息；3 次後自動重啟停止。非 D-114 任務邏輯導致，是 ommd 啟動流程本身崩潰。疑似 `workspace_trust::at_startup`（main.rs:152）在非終端環境下 `refused.exit()` 靜默 `std::process::exit(1)`，或 `interactive_loop` 歡迎畫面印出後的初始化步驟（register_mcp_tools 等）異常終止。

**建議修正點：**
從 main 開新 worktree＋swe-N，重現 `ommd-moda` 啟動即終止，定位 `workspace_trust::at_startup` 與 `interactive_loop` 歡迎畫面後的首個異常退出點，修正為不靜默終止（有錯誤訊息且非零退出碼可被捕捉），或確保非終端環境下不誤觸信任對話框退出路徑。

**驗證方式：**
在新 worktree 內 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過；以 `ommd` 無參數啟動於非終端背景，應不在歡迎畫面後靜默終止。

**派工：** 從 main 開 worktree＋swe-N（命名 `OMMD-WATCH-ommd-crash-startup-swe-<n>`），開 task PR 合入 main。swe 名額目前已滿（CAP=2，現有功能 swe 4 個），需待名額釋放後排隊派出。

**交接單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-WATCH-ommd-crash-startup-verify-fail.md`
