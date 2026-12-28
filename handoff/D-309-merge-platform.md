**Task ID:** D-309
**PR:** #926 https://github.com/wusung/oh-my-moda/pull/926
**分支：** D-309-swe-20262550
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-309-swe-20262550
**Head：** 4fc0133b33b86953d2c8e1c68f42e784c48e2013
**標題：** D-309: auto-mode reset 保留檔案權限與符號連結
**開立：** task_pr.py 2026-12-28 17:35:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：D-309（swe-20262550）
分支：D-309-swe-20262550
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-309-swe-20262550
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-309-swe-20262550.md

git log --oneline main..HEAD：
4fc0133b3 D-309: auto-mode reset 保留檔案權限與符號連結

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-cli/src/commands/auto_mode/reset.rs：重寫寫檔安全邏輯。暫存檔建立時即鎖定原檔權限（不先寫再 chmod）；符號連結寫到實際目標檔並保留連結；YAML 含註解時拒絕所有檔寫入並以非零結束碼結束；字串值裡的 # 不視為註解；先檢查所有使用者設定檔再寫入，任一檔無法處理時全部不改；--settings 指向使用者層檔案時視為使用者檔，重置後不再印「仍然有效」。
- oh-my-moda/crates/oh-my-moda-config/src/settings/inspect.rs：candidate_settings_paths 由 pub(crate) 改為 pub，供 reset.rs 複用使用者層路徑清單。
- oh-my-moda/crates/oh-my-moda-config/src/settings.rs：重新匯出 pub use inspect::candidate_settings_paths。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/d192_auto_mode_reset.rs：新增 T1 權限保留、T2 符號連結保留、T3 YAML 註解拒絕/字串 # 通過、T4 單檔 YAML 註解阻斷全部、T5 --settings 指向使用者檔、T6 使用者檔無 autoMode 時 managed 仍有效、T7 無效 JSON 中止不改任何檔。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/d192_auto_mode_merge.rs：新增 T8（AC-067-13）使用者層 [U1]、專案檔 ["$defaults","P1"] → allow 只有 U1。
- oh-my-moda/docs/usage.md：更新 auto-mode reset 說明，反映實際行為（只改使用者設定檔）。
- docs/notes/swe/D-309.md：SWE 筆記（根因、做法、測試結果）。

驗收條件：
- T1-T8 皆通過（d192_auto_mode 共 20 項測試全部通過）。
- cargo check --workspace --tests 通過。
- cargo test --workspace --no-fail-fast 僅剩 main 既有 4 項失敗（d089_thinking、doctor、d106_default_retry、d115_redirect_key_guard），與本任務無關，不修。
- module_lint.py OK，基準未調高。
- 權限相關程式碼使用 #[cfg(unix)]，Windows 可編譯。

TASKPR OPEN

**已合入：** PR #926 f7e86ac6e993f75266c9c817b1103289d5cba528（pr_merge.py）
