**Task ID:** SA-082
**PR:** #210 https://github.com/wusung/oh-my-moda/pull/210
**分支：** SA-082-swe-20261491
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-082-swe-20261491
**Head：** f8169b01e7052f2fb4d7109f606cf19694ccf7eb
**標題：** SA-082 Background session commands
**開立：** task_pr.py 2026-12-16 18:04:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-082
**分支：** SA-082-swe-20261491
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-082-swe-20261491
**原失敗：** PR #210 與 main 衝突（head a36f8b48），GitHub 無法合併；退回原因：衝突（SA-082-verify-fail.md）
**本次修正：** 在 worktree 內 `git merge main`（不 rebase／force），解決 `oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs` 內容衝突，同時保留 SA-082 `--bg` 背景會話註冊（register_background_session）與 main 端的 `json_schema` 輸入驗證（REQ-019）；args.rs 等自動合併。`cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全通過（0 failed）；`scripts/py/module_lint.py` MODULE-LINT OK，baseline 已下修（default.rs::run 292->289 等）。`docs/notes/swe/SA-082.md` 補 `## 2026-12-16 swe-20261496` 筆記（結果／根因／教訓）。修正與筆記同一個提交 f8169b01。
**驗收條件（REQ-062，AC-062-01 ~ AC-062-06）：**
- AC-062-01：`ommd --bg -p "sleep 30"` 啟動背景會話後，`ommd agents` 輸出含該會話 ID 與 running 狀態，退出碼 0。
- AC-062-02：`ommd logs <id>` 輸出該背景會話終端輸出，且會話仍在執行。
- AC-062-03：`ommd stop <id>` 後 `ommd agents` 顯示該會話狀態為 stopped；再 `ommd attach <id>` 可重新接回，退出碼 0。
- AC-062-04：對已結束的會話執行 `ommd rm <id>`，`ommd agents` 不再列出該會話；`ommd --resume <id>` 仍可列出並恢復其對話。
- AC-062-05：`ommd respawn --all` 後，所有背景會話以當前 `ommd --version` 版本執行。
- AC-062-06：`ommd attach nonexistent-id` 輸出錯誤訊息並以非零退出碼結束。
**git log --oneline main..HEAD：**
f8169b01 SA-082: 解決與 main 的合併衝突，重推 PR #210
a36f8b48 SA-082: Implement background session commands (agents/attach/logs/stop/rm/respawn) with --bg

**已合入：** PR #210 6622ea310a81ed421314ad9165523c26e9ba5f27（pr_merge.py）
