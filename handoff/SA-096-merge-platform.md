**Task ID:** SA-096
**PR:** #311 https://github.com/wusung/oh-my-moda/pull/311
**分支：** SA-096-swe-20261687
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261687
**Head：** f3ae61876e761d7523ca1f3d52b081eb61b03c1d
**標題：** 修正 slash_commands.rs handle_statusline 編譯失敗（REQ-076 statusline）
**開立：** task_pr.py 2026-12-18 12:17:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-096
**分支:** SA-096-swe-20261687
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261687
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-096-verify-fail.md
**原 PR:** #275（與 main 衝突）及 #311（review agent FAIL）

**git log --oneline main..HEAD:**
f3ae61876 SA-096: 修正 slash_commands.rs handle_statusline 編譯失敗（REQ-076）

**改動檔與原因：**
- crates/oh-my-moda-agent/src/slash_commands.rs：修正 `handle_statusline` 中 `format!("statusLine：{sl}")` 將 `serde_json::Value` 直接格式化的問題（`Value` 未實作 `std::fmt::Display`，會導致 `cargo check --workspace --tests` 編譯失敗）。改為 `format!("statusLine：{}", serde_json::to_string(sl)?)`，先將 `Value` 序列化為 JSON 字串再格式化。（+1/-1 行）

**驗證：**
- `cargo check --workspace --tests`：通過（exit 0）。
- `cargo test --workspace --no-fail-fast`：全綠（exit 0）。

**PM 裁決（SA-096-verify-fail.md 第 82 行）：** SA-096 僅實作 FR-076-01（settings 寫入/刪除）即視為 MVP 完成，餘下 FR-076-02/04/06/07 及 NFR-076-03 延到後續版本。本 PR 僅修 review agent 指出的編譯缺陷。

PR 以 main 為基準，`git diff main` 僅 1 個檔（slash_commands.rs 1 行修正）。

**已合入：** PR #311 8df781b81713e37f0d138d9198e50f6ffa642b6e（pr_merge.py）
