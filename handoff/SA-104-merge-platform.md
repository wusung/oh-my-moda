**Task ID:** SA-104
**PR:** #359 https://github.com/wusung/oh-my-moda/pull/359
**分支：** SA-104-swe-20261779
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261779
**Head：** c0dad5d59f8663db3cb3bf7eabb31f503315a762
**標題：** SA-104: 背景會話頂層子命令補測試與清理（從最新 main 重開，修正 PR #340 CI 測試編譯失敗根因）
**開立：** task_pr.py 2026-12-19 05:10:42（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-104
分支：SA-104-swe-20261779
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261779
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-104-swe-20261779.md

背景：PR #340（分支 SA-104-swe-20261622）連續 10 次退回，lead 裁決作廢，從最新 main（e1c2277cf）重開。SA-104 主體（agents/attach/logs/stop/kill/rm/respawn 頂層子命令＋tests/agents.rs 錯誤路徑測試）已由 PR #333 合入 main；本 PR 只移植 #340 中有價值的清理與測試。

PR #340 CI 失敗根因（實證）：舊分支 commands/logs.rs 宣告 `#[cfg(test)] mod tests;`，但 commands/logs/tests.rs 被 oh-my-moda/.gitignore:20 的 `logs/` 規則忽略（`git check-ignore -v` 輸出 `oh-my-moda/.gitignore:20:logs/`），從未進 commit。本機 worktree 有檔故 check/test 全過；CI checkout 沒有 → 測試目標編譯失敗（E0583），log 無失敗測試名稱，符合退回原文「build cargo test 失敗但 log 沒有失敗測試或中止目標（測試編譯失敗？）」。前輪歸因跨任務 PTY 逾時不成立。

本次修正：
- commands/{agents,attach,logs,stop,kill,rm,respawn}.rs：刪除未使用的 `let store`（unused variable 警告），仍只做分派。
- commands/background/mod.rs：加 `#[cfg(test)] mod tests;`；新增 background/tests.rs（6 個 store 單元測試，各用 TempDir；排序測試以明確 created_unix 寫入，避免舊分支同秒建立的不穩定排序）。
- 新增 tests/sa104_background_flow.rs（5 個整合測試，跑真實 ommd binary，以 OMMD_BACKGROUND_SESSIONS_DIR 指向 TempDir，涵蓋 AC-104-01～06 成功路徑）。
- 不建立任何 `logs/` 目錄；新檔均以 `git check-ignore` 確認未被忽略，並以 `git ls-tree HEAD` 確認已進 commit。
- 未移植 #340 的 args.rs doc-comment 縮寫（純外觀、main 現況 lint 已通過）與 agents `run_does_not_panic`（會讀真實 ~/.moda，非 hermetic）。

本機驗證：
- cargo check --workspace --tests：EXIT 0
- cargo test --workspace --no-fail-fast：EXIT 0，72 個測試目標、1063 passed、0 failed
- python3 -I scripts/py/module_lint.py：MODULE-LINT OK 276

Commits (main..HEAD):
c0dad5d59 SA-104: 從最新 main 重開；移除頂層包裝未用 store、補 store 單元測試與真實 binary 成功路徑測試（避開被 .gitignore logs/ 吃掉的 commands/logs/tests.rs，即 PR #340 CI 測試編譯失敗根因）

驗收條件（REQ-104）：
- AC-104-01 ommd agents 列出 ID、名稱、狀態，exit 0 — 測試：agents_lists_seeded_sessions、agents_lists_empty_store_and_exits_zero
- AC-104-02 attach — 依 id／名稱解析並標為 running（attach_by_name_and_logs_by_short_id）
- AC-104-03 logs — 依 short id 解析、印出會話標頭、不改狀態（同上）
- AC-104-04 stop／kill — 確認訊息並標 stopped（stop_kill_then_rm）
- AC-104-05 rm — 確認訊息並刪除記錄；running 中拒絕（stop_kill_then_rm、rm_running_session_fails）
- AC-104-06 respawn — 無 id 取最新、有 id 取指定（respawn_latest_or_given）
- NFR-104-02 不存在會話明確錯誤＋非零（tests/agents.rs 既有 6 項）

未做項目與原因：
- AC-104-02「恢復互動」與 AC-104-03「實際日誌內容」：REQ-062 `--bg` 目前只寫會話記錄（register_bg_session），沒有背景程序與輸出擷取；真正的 reattach／log 串流屬 REQ-062 背景執行基礎，不在本任務範圍。
- NFR-104-03 多用戶隔離：存放區位於各使用者 ~/.moda（目錄 0700），未另做。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
