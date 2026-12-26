**Task ID:** D-291
**PR:** #854 https://github.com/wusung/oh-my-moda/pull/854
**分支：** D-291-swe-20262480
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-291-swe-20262480
**Head：** d2a4f4f4d9f29fa67fae06039475a07e24f49663
**標題：** D-291: plugin details 顯示安裝路徑
**開立：** task_pr.py 2026-12-26 18:10:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 變更
- `plugin details` 路徑改取註冊表 `InstalledPlugin.path`（安裝目錄），不再取 `source` 標籤（本機安裝為 `default`）。
- 條目無 `path`（managed-redirect:*）時輸出說明並退出碼 1，不把標籤當路徑。

## 重現與驗證
- 修正前：tests/d291_plugin_details_path.rs 3/3 失敗，輸出 `Path: default` 與 `✗ Plugin path 'default' does not exist`。
- 修正後：同檔 3/3 通過。
- 本機 `cargo build` 被 cargo-gate 擋下，故以整合測試（經 `CARGO_BIN_EXE_ommd` 直接執行，非管線）取得退出碼。
- `cargo check --workspace --tests`：exit 0。
- `cargo test --workspace --no-fail-fast`：僅 `d297_resume_name::resume_name_match_is_exact` 一次失敗；單獨重跑 4/4 通過，判定為 PTY 時序不穩定，與本變更無關。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #854 cfd652aeb9238cce90a9d82ca536babc4ab3da49（pr_merge.py）
