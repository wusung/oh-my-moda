# MAIN-CI-fail-408b7df52996 swe-20261804 筆記

## 2026-12-19 swe-20261804

**結果**：退回項目 `ommd::commands::autocompact::tests::set_percent_writes_settings`，CI NEWFAIL，build-test job（參考 /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-408b7df52996-verify-fail.md：`FAILED ommd::commands::autocompact::tests::set_percent_writes_settings`）。

**根因**：本 branch 已含前任的設定鍵名修正（`autocompact` → `autoCompactWindow`，e490eacd1），本地單測 pass；但測試暫存檔僅以執行緒 ID 命名（`ommd-autocompact-test-{threadId}.json`），CI 平行跨程序執行時執行緒 ID 可重複碰撞，檔案互相覆寫，讀回舊內容，斷言 `Some("80%")` 失敗；main 上同測試已以 042fec1d7（SA-100）補上單調序號，本 branch 尚未併入。

**教訓**：平行測試的暫存檔不可只用執行緒 ID 命名，須加單調遞增序號；開 task PR 前先確認 `main..HEAD` > 0，否則 task_pr.py 預檢 FAIL。
