**Task ID:** SA-100
**PR:** #370 https://github.com/wusung/oh-my-moda/pull/370
**分支：** SA-100-swe-20261798
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20261798
**Head：** 042fec1d7abf347ba78605dc0ef6161dc9bbf2c7
**標題：** SA-100 實作 /usage /cost /stats 用量與花費斜線命令（REQ-081）
**開立：** task_pr.py 2026-12-19 12:15:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-100: 修正 PR #370 CI 未過（autocompact 兩測試 NEWFAIL）

Task ID: SA-100
分支: SA-100-swe-20261798
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20261798
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-100-swe-20261802.md
驗收條件: SA-100-merge-platform.md（PR #370 合入 main 前 CI 必須通過；不自行合併、不移除 worktree）

本次修正與原因：
CI 回報 ommd::commands::autocompact::tests::set_percent_writes_settings 與 show_window_default_when_no_settings NEWFAIL（SA-100-verify-fail.md）。本分支 diff 僅碰 usage.rs、dispatch.rs、usage/tests.rs，未碰 autocompact 或任何共用設定檔；本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 均通過，autocompact 兩測試單獨跑 25 輪亦皆通過，判斷為 CI 平行執行時測試暫存檔名複用所致的抖動。

修正：
- oh-my-moda/crates/oh-my-moda-cli/src/commands/autocompact/tests.rs：test_path() 的暫存檔名加入遞增序號，每次呼叫產生不同檔名，消除平行/重複執行的名稱複用風險。
- docs/notes/swe/SA-100.md：補寫 swe-20261802 輪次筆記（結果、根因、教訓；事實敘述，不寫自評）。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20261798 log --oneline main..HEAD：
042fec1d7 SA-100: 強化 autocompact 測試暫存檔名唯一性，避免 CI 抖動
dffc44cc9 oh-my-moda-cli: 實作 SA-100 /usage 用量與花費子命令（REQ-081）

驗收條件：cargo check --workspace --tests 無 error；cargo test --workspace --no-fail-fast 中 autocompact 兩測試通過；CI PR #370 通過後由推進器以 pr-merge.sh 合併。

**已合入：** PR #370 b23b501f7ba82229486bfa8e6857c599b16c5a2c（pr_merge.py）
