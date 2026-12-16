**Task ID:** D-004
**PR:** #192 https://github.com/wusung/oh-my-moda/pull/192
**分支：** D-004-swe-20261452
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-004-swe-20261452
**Head：** b3d041396c35e109af1cdb266877426c8bafecf1
**標題：** D-004 Redo：instance.rs pane_id 從 .result.root_pane.pane_id 取得並補 fake herdr 單元測試（AC3）
**開立：** task_pr.py 2026-12-16 11:55:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-004
分支: D-004-swe-20261452
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-004-swe-20261452
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-004-swe-20261452.md
HEAD vs main (`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-004-swe-20261452 log --oneline main..HEAD`):
b3d04139 D-004: Redo instance.rs 從 .result.root_pane.pane_id 取得 pane_id，並以 fake herdr 補充單元測試（AC3）

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-cli/src/instance.rs：start_instance 的 swe-<N> 分支從 tab create 輸出的 `.result.root_pane.pane_id` 解析 pane_id，原讀頂層 pane_id（QA 稽核 AC3 ❌ 的程式碼事實）；`#[cfg(test)] mod tests;` 宣告一行。
- oh-my-moda/crates/oh-my-moda-cli/src/instance/tests.rs：新增 5 筆單元測試，以自備假 herdr（PATH 注入暫存腳本，不碰真實 herdr／真實 pane）覆蓋正確解析與缺少 root_pane.pane_id 時回錯誤，達成 AC3 測試覆蓋。
- docs/notes/swe/D-004.md：2026-12-16 Redo 交接筆記（結果／根因／教訓），與修正同一個提交（b3d04139）。

逐條對應退回原因（QA 稽核 D-004，AUDIT FAIL；REQ /home/ubuntu/Workspace/oh-my-moda/handoff/D-004-lead.md 已讀，未改 backlog，狀態留由 lead/PM 變更）：
- AC1 ✅：oh-my-moda/crates/oh-my-moda-cli/tests/instance.rs 9 筆測試維持 #[ignore]，`rg` 對 `start_instance("(lead|swe-[0-9]+)")` / `_instance("wD:p"` 無 active 呼叫輸出；測試不碰真實 herdr。
- AC2 ✅（本環境）：`cargo test --workspace --no-fail-fast` 全通過（exit 0），未建立新 herdr tab、lead 無新 moda 訊息（所有與真實環境互動的測試皆 #[ignore] 或使用假 herdr）。
- AC3 ✅：instance.rs 已從 `.result.root_pane.pane_id` 取 pane_id；新增 fake 輸出單元測試覆蓋（5/5 pass，lib 與 bin 兩個測試目標）。
- AC4 ✅（本環境）：`cargo test --workspace` 全通過；`cargo build --workspace` 正常；deploy-ommd.sh D-004 DEPLOY PASS 之環境確認留由 platform/CI 最終判定。

驗收條件總結：AC1 ✅、AC2 ✅（本環境證據）、AC3 ✅、AC4 ✅（本環境證據；CI 為最終判定，使用者 2026-12-14）。

範圍遵守：僅修本任務問題；未新增非本任務檔案；未改動 backlog（D-004 已為 Redo/Medium，歸 lead）。

**已合入：** PR #192 a2ddb1779767dfcef0f3e379a7a2742749c7bc13（pr_merge.py）
