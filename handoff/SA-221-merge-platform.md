**Task ID:** SA-221
**PR:** #141 https://github.com/wusung/oh-my-moda/pull/141
**分支：** SA-221-swe-20261352
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352
**Head：** f70d4b25ef6a86f79e5d732f139033bcb71e4754
**標題：** SA-221: auth status 未登入 method 輸出 none、auth login TTY 列可選 provider（重推 PR #141）
**開立：** task_pr.py 2026-12-15 11:19:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-221
**分支:** SA-221-swe-20261352
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-swe-20261381.md
**參照合併單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-merge-platform.md

## 改動與原因
PR #141 因兩項實作缺陷並與 main 衝突退回（handoff/SA-221-verify-fail.md，分類：實作缺陷），僅修本任務的兩項並合併 main 解衝突：

1. `auth status` 未登入時回報 `method:"api-key"`，與 `loggedIn:false`、`source:"none"` 矛盾，違反 REQ-221 FR-221-06 的 `method` 值域（`api-key|oauth|device|none`，未登入應為 "none"）。
   - 根因：`crates/oh-my-moda-agent/src/auth/credential.rs` `AuthSource::method()` 的 `AuthSource::None` 分支預設回傳 `CredentialMethod::ApiKey`。
   - 修正：`AuthSource::None` 的 `method()` 回傳 `CredentialMethod::None`（`as_str()` = "none"）；`auth status` 未登入時輸出 `method:"none"`，與 `loggedIn:false`、`source:"none"` 一致。
2. `auth login` TTY 模式未給 `--provider` 時不列出可選 provider、`moda` 排第一，直接靜默預設 `moda`，違反 REQ-221 FR-221-02。
   - 根因：`crates/oh-my-moda-cli/src/commands/auth/login.rs` 用 `provider.unwrap_or("moda")` 直接預設。
   - 修正：TTY 且未給 `--provider` 時列出可選 provider（`moda` 排第一且為預設選項），供使用者選擇（Enter 即預設 `moda`）；不再靜默預設。非 TTY 維持以 `moda` 預設。
3. 衝突：`git merge main` 解 `crates/oh-my-moda-cli/src/args.rs`（auth ＋ mcp import）與 `app.rs`（Auth ＋ Mcp match 分支）衝突，保留 `Auth(AuthCommands)` 與 `Doctor` 兩個子命令，已 commit f70d4b25。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352 log --oneline main..HEAD`：

f70d4b25 SA-221: auth status 未登入 method 輸出 none、auth login TTY 列可選 provider，並合併 main 解衝突
f69000cd SA-221: 補寫 swe-20261369 修正筆記（REQ-221 FR-221-02／06：auth status 未登入 method 輸出 none、auth login TTY 列可選 provider）
d5174182 Merge branch 'main' into SA-221-swe-20261352
366d2a89 Merge branch 'main' into SA-221-swe-20261352
9ea01391 SA-221: 合併 main 並解 args.rs 衝突（保留 Auth 與 Doctor 子命令），補寫 swe-20261359 修正筆記（REQ-221 FR-221-02／06）
feab7cf5 SA-221: 修正 auth status 未登入 method 與 auth login TTY 預設 provider 缺陷（REQ-221 FR-221-02／06）
099887f0 SA-221: 實作 omod auth login|logout|status 子命令（REQ-221 M0-M2）
13064a18 SA-221: 實作 ommd auth login/logout/status 子命令（M0-M2）

## 本機驗收（2026-12-15；CI 仍為最終判定）
- `cargo check --workspace --tests`：CHECK_RC=0，通過（僅既存無關檔警告）
- `cargo test --workspace --no-fail-fast`：TEST_RC=0，通過，651 通過、0 失敗
