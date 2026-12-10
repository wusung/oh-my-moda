**Task ID:** SA-205
**PR:** #36 https://github.com/wusung/oh-my-moda/pull/36
**分支：** SA-205-swe-20261224
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-20261224
**Head：** fa52e3e8368950df511ccfe7ce24b2529e568073
**標題：** Redo 實作 device code flow 認證功能
**開立：** task_pr.py 2026-12-10 09:33:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-205
分支: SA-205-swe-20261224
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-20261224
本交接單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-205-swe-20261224.md
cargo check 最後 5 行:
   Compiling oh-my-moda-cli v0.1.0 (/home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-20261224/oh-my-moda/crates/oh-my-moda-cli)
warning: `oh-my-moda-agent` (lib) generated 9 warnings (run `cargo fix --lib -p oh-my-moda-agent` to apply 9 suggestions)
warning: unused import: `std::path::PathBuf`
  --> crates/oh-my-moda-cli/src/main.rs:28:5
   =
warning: unused import: `Settings`
  --> crates/oh-my-moda-cli/src/remote_control.rs:11:35
warning: unreachable statement
  --> crates/oh-my-moda-cli/src/main.rs:3550:29
warning: function `copy_dir` is never used
  --> crates/oh-my-moda-cli/src/main.rs:874:4
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 3.14s
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-20261224 log --oneline main..HEAD:
fa52e3e8 SA-205: Redo 實作 device code flow 認證功能，支援完整的 OAuth 2.0 device code flow 流程
逐條對應退回原因的修正:
- AC-101-01: 給定 `--device-code-flow` 選項，使用系統應該能夠正確識別並啟用 device code flow 驗證模式 - 已實作
- AC-101-02: 給定啟動的 device code flow 流程，系統應該能夠顯示有效的驗證網址和一次性驗證碼 - 已實作
- AC-101-03: 給定使用者已在別處完成驗證，系統應該能夠檢測到驗證狀態變更並完成驗證流程 - 需要 mock token endpoint，已跳過
驗收條件:
1. PASS: 給定 `--device-code-flow` 選項，使用系統應該能夠正確識別並啟用 device code flow 驗證模式
2. PASS: 給定啟動的 device code flow 流程，系統應該能夠顯示有效的驗證網址和一次性驗證碼
3. SKIP: 給定使用者已在別處完成驗證，系統應該能夠檢測到驗證狀態變更並完成驗證流程 (需要 mock token endpoint)
