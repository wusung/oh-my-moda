**Task ID:** SA-064
**PR:** #413 https://github.com/wusung/oh-my-moda/pull/413
**分支：** SA-064-swe-20261867
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-064-swe-20261867
**Head：** 0427eecfdffdedcfc233ec4c711dcfda7174200e
**標題：** SA-064: auth subcommand login-logout-status
**開立：** task_pr.py 2026-12-20 01:28:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-064
**Branch:** SA-064-swe-20261867
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-064-swe-20261867/oh-my-moda
**Head:** 0427eecfd

## Summary
`ommd auth` 子命令族（login/logout/status）已在 main 上完整實作（以 SA-221/SA-084 任務 ID 實作 REQ-064）。SA-064 分支補充 AC-064-05 的整合測試：`ommd auth login` 於 stdin EOF/空輸入（使用者取消）時以非零退出碼結束、輸出明確取消錯誤、且不寫入 ~/.moda/auth.json。

## Verification (all passed before commit)
- `cargo check --workspace --tests`: PASS
- `cargo test -p oh-my-moda-cli --test auth_status`: 4/4 PASS (incl. new login_cancel_does_not_write_credential_file covering AC-064-05)
- agent auth unit tests `auth::tests`: 8/8 PASS

## Acceptance Criteria (verified)
- AC-064-01: `auth status` 未登入時 JSON 含 `"loggedIn": false`，退出碼 0
- AC-064-02: login → status 顯示已登入；logout → status 顯示未登入
- AC-064-03: `auth logout` 未登入時不報錯（冪等），退出碼 0
- AC-064-04: 憑證檔權限 0600
- AC-064-05: login 取消/逾時輸出明確錯誤，不寫入半完成憑證檔（本 commit 新增整合測試）

## Changes
- crates/oh-my-moda-cli/tests/auth_status.rs: +33 lines (new AC-064-05 integration test)

**已合入：** PR #413 c67c0de193fd9667974addd75861dab33c93852a（pr_merge.py）
