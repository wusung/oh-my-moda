**Task ID:** SA-221
**PR:** #141 https://github.com/wusung/oh-my-moda/pull/141
**分支：** SA-221-swe-20261352
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352
**Head：** 366d2a89633d0b59e80ec6b93046d1e840041053
**標題：** 修正 auth status 未登入 method 與 auth login TTY 預設 provider，合併主線解衝突（REQ-221 FR-221-02／06）
**開立：** task_pr.py 2026-12-15 05:12:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-221
**分支:** SA-221-swe-20261352
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-swe-20261359.md

## 改動與原因
PR #141 因兩項實作缺陷並與 main 衝突退回（handoff/SA-221-verify-fail.md，分類：實作缺陷），僅修本任務的兩項並合併 main 解衝突：

1. `auth status` 未登入時回報 `method:"api-key"`，與 `loggedIn:false`、`source:"none"` 矛盾，違反 REQ-221 FR-221-06 的 `method` 值域（`api-key|oauth|device|none`，未登入應為 "none"）。
   - 根因：`crates/oh-my-moda-agent/src/auth/credential.rs` `AuthSource::method()` 的 `AuthSource::None` 分支預設回傳 `CredentialMethod::ApiKey`。
   - 修正：新增 `CredentialMethod::None`（`as_str()` = "none"），`AuthSource::None` 的 `method()` 回傳它；`auth status` 未登入時輸出 `method:"none"`，與 `loggedIn:false`、`source:"none"` 一致。
2. `auth login` TTY 模式未給 `--provider` 時不列出可選 provider、`moda` 排第一，直接靜默預設 `moda`，違反 REQ-221 FR-221-02。
   - 根因：`crates/oh-my-moda-cli/src/commands/auth/login.rs` 用 `provider.unwrap_or("moda")` 直接預設。
   - 修正：TTY 且未給 `--provider` 時列出可選 provider（`moda` 排第一且為預設選項），供使用者選擇（Enter 即預設 `moda`）；不再靜默預設。非 TTY 維持以 `moda` 預設。
3. 衝突：`git merge main` 解 `crates/oh-my-moda-cli/src/args.rs` 衝突（保留 `Auth(AuthCommands)` 與 `Doctor` 兩個子命令），已 commit。

## 本次提交
`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352 log --oneline main..HEAD`：

## 本機驗收（2026-12-15；CI 仍為最終判定）
- `cargo check --workspace --tests`：CHECK_RC=0，通過（僅既有無關檔警告）
- `cargo test --workspace --no-fail-fast`：TEST_RC=0，通過，0 失敗，59 個 `test result: ok`

第二階段 M3-M6（OAuth／裝置碼）需 provider 轉接，不在本範圍，由 PM 決定是否立案。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
