**Task ID:** D-027
**PR:** #307 https://github.com/wusung/oh-my-moda/pull/307
**分支：** D-027-swe-20261680
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-027-swe-20261680
**Head：** 94e301a760a348a5f4bb67a71e8249abda4bfa19
**標題：** D-027: 修復 ommd session 與工作樹 task 對應邏輯
**開立：** task_pr.py 2026-12-18 09:43:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-027: 修復 ommd session 與工作樹 task 對應邏輯

任務 ID：D-027
分支：D-027-swe-20261680
工作樹：/home/ubuntu/Workspace/oh-my-moda-wt/D-027-swe-20261680/oh-my-moda
交接單：貼上的 D-027 實作指南（參照 D-026 已完成 PR #305 模式；repo 內無 docs/notes/swe/D-027.md，以貼文為準）

git log --oneline main..HEAD：
94e301a76 修復 SA-078 session/task 對應缺陷（D-027）

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/session_task.rs（新）：task_from_cwd / task_compatible / validate_task_correspondence，fail-closed 對應驗證
- crates/oh-my-moda-agent/src/lib.rs：註冊 pub mod session_task
- crates/oh-my-moda-agent/src/cli_session_store.rs：SessionRecord 加 task（#[serde(default)]），load_or_create 寫入 cwd 推導的 task，most_recent_for_cwd 加 task_compatible 篩選
- crates/oh-my-moda-cli/src/session.rs：SessionRecord 加同樣 task 欄位，load_or_create 寫入，most_recent_for_cwd 加 task_compatible 篩選
- crates/oh-my-moda-cli/src/app.rs：--session-id 現有 session 復用時 validate_task_correspondence（失敗 exit 2）；--resume <name> find_by_name 結果經 task_compatible 過濾；fork_session 建立新 record 時寫入 task

驗收條件：
- cargo check --workspace --tests：無 error（未因本改動新增 warning）
- cargo test --workspace --no-fail-fast：全區通過（d018_input_echo 的 3 個 interactive pty/tty 測試因環境無終端失敗，與本改動無關；其餘 0 失敗）

對照 Claude Code 行為：session 復用時驗證 task 與目前 cwd 相符，不符則拒絕跨任務復用（fail-closed，exit 2）。
