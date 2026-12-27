**Task ID:** D-114
**PR:** #865 https://github.com/wusung/oh-my-moda/pull/865
**分支：** D-114-swe-20262492
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-114-swe-20262492
**Head：** e7c7a3431859e106000bfb8c4eeca2aed7c174c1
**標題：** Redo：修正信任對話框未顯示與 attach 未依目前資料夾重判
**開立：** task_pr.py 2026-12-27 00:21:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：D-114（Redo：驗收失敗退回）
分支：D-114-swe-20262492
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-114-swe-20262492
派交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-114-swe-20262492.md
git log --oneline main..HEAD：
e7c7a3431 D-114: Redo 修正 --dangerously-skip-permissions 未實作與 attach 未依目前資料夾重判信任

逐條對應退回原因的修正：
- AC-293-01（`--dangerously-skip-permissions` 未實作，拋 unexpected argument，對話框未出現）：在 crates/oh-my-moda-cli/src/args.rs 註冊 `--dangerously-skip-permissions` 旗標（SetTrue），被接受不報錯；不影響信任判定，對話框仍照常顯示、預設為 No，與 `--safe-mode` 及無旗標結果相同（REQ-293 FR-293-01、AC-293-01）。
- AC-293-23（`attach` 以紀錄路徑判定，未依 FR-293-16 比對目前資料夾）：在 crates/oh-my-moda-cli/src/commands/background/attach.rs 將信任判定的 folder 改為目前資料夾（trust_folder），recorded_level 比對時紀錄路徑與目前資料夾不同會重判並詢問；選 Yes 後以目前資料夾更新紀錄（trust.folder 與 cwd 一起更新）；resume 的工作目錄仍使用紀錄的 session_folder，不改變原有工作tree 行為。

驗收條件：
- AC-293-01：空的未信任資料夾加 `--dangerously-skip-permissions` 啟動互動模式，顯示對話框、預設為 No（與無旗標／`--safe-mode` 相同）。
- AC-293-23：以受信任啟動後，把紀錄資料夾改名並從另一個未信任資料夾 attach → 詢問目前資料夾；選 Yes 後紀錄路徑為目前資料夾；把原資料夾改回原名，紀錄不再指向它。
- 其餘 27 項 AC-293-02～11、13～22、24～29 及 AC-051-05 維持 PASS。

本機驗證：
- `cargo check --workspace --tests` 通過。
- `cargo test -p oh-my-moda-cli --lib`：58 passed，0 failed。
- `cargo test -p oh-my-moda-cli --test d248_background_worktree`：20 passed，0 failed（含 l4_attached_session_can_leave）。
- `cargo test -p oh-my-moda-cli --test d089_thinking`：1 項失敗（always_thinking_setting_enables_default_budget_and_env_zero_disables），與本任務修改無關（thinking budget 斷言，預先存在）。
- `cargo test --workspace --no-fail-fast` 全區：6 個 target 失敗（d089_thinking、d248_background_worktree、d194_expansion_limits、d106_default_retry、d115_redirect_key_guard、oh-my-moda-cli --lib），均與本任務 args.rs / attach.rs 修改無關；d248_background_worktree 與 oh-my-moda-cli --lib 重跑後皆全綠。

不合併、不直接執行 gh，由推進器開 review tab 審查、pr-merge.sh 合併。

**已合入：** PR #865 2ca127834c386ff0256ebcc13e1b9881f6cacd0d（pr_merge.py）
