**Task ID:** SA-221
**PR:** #141 https://github.com/wusung/oh-my-moda/pull/141
**分支：** SA-221-swe-20261352
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352
**Head：** e0144f41036a45b4ccd0775e92877f5a73dc66bf
**標題：** SA-221: auth status 未登入 method 輸出 none、auth login TTY 列可選 provider（重推 PR #141）
**開立：** task_pr.py 2026-12-15 19:01:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-221
**分支:** SA-221-swe-20261352
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-swe-20261447.md
**參照合併單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-merge-platform.md

## 改動與原因
PR #141 因兩項 FR-221 實作缺陷並與 main 衝突退回（handoff/SA-221-verify-fail.md，分類：實作缺陷），本輪僅修本任務的兩項並與 main 同步，重推同一張 PR：

1. `auth status` 未登入時回報 `method:"api-key"`，與 `loggedIn:false`、`source:"none"` 矛盾，違反 FR-221-06 的 `method` 值域（未登入應為 "none"）。
   - 檔：`crates/oh-my-moda-agent/src/auth/credential.rs`，`AuthSource::method()` 的 `AuthSource::None` 分支回傳 `CredentialMethod::None`（`as_str()` = "none"）。
2. `auth login` TTY 模式未給 `--provider` 時不列出可選 provider、`moda` 排第一並直接靜默預設，違反 FR-221-02。
   - 檔：`crates/oh-my-moda-cli/src/commands/auth/login.rs`，`resolve_provider` 在 TTY 且未給 `--provider` 時列出可選 provider（`moda` 排第一且為預設選項，Enter 即預設）；非 TTY 維持以 `moda` 預設。
3. 與 main 同步：`git merge main`（本次無衝突，merge commit d7adf8bf）；補寫 `docs/notes/swe/SA-221.md` `## 2026-12-15 swe-20261447` 筆記（結果、根因、教訓）。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352 log --oneline main..HEAD`：

e0144f41 SA-221: swe-20261447 補寫修正筆記，與 main 同步，備重推 PR #141
d7adf8bf Merge branch 'main' into SA-221-swe-20261352
f70d4b25 SA-221: auth status 未登入 method 輸出 none、auth login TTY 列可選 provider，並合併 main 解衝突
f69000cd SA-221: 補寫 swe-20261369 修正筆記（REQ-221 FR-221-02／06：auth status 未登入 method 輸出 none、auth login TTY 列可選 provider）
d5174182 Merge branch 'main' into SA-221-swe-20261352
366d2a89 Merge branch 'main' into SA-221-swe-20261352
9ea01391 SA-221: 合併 main 並解 args.rs 衝突（保留 Auth 與 Doctor 子命令），補寫 swe-20261359 修正筆記（REQ-221 FR-221-02／06）
feab7cf5 SA-221: 修正 auth status 未登入 method 與 auth login TTY 預設 provider 缺陷（REQ-221 FR-221-02／06）
099887f0 SA-221: 實作 omod auth login|logout|status 子命令（REQ-221 M0-M2）
13064a18 SA-221: 實作 ommd auth login/logout/status 子命令（M0-M2）

## 本機驗收（2026-12-15；CI 仍為最終判定）
- `cargo check --workspace --tests`：通過（僅既存無關檔警告）。
- `cargo test --workspace --no-fail-fast`：TEST_RC=0，全通過，0 個失敗目標。

## 驗收條件（REQ-221）
- FR-221-06：`auth status` 未登入時 `method` 輸出 "none"，與 `loggedIn:false`、`source:"none"` 一致。
- FR-221-02：`auth login` TTY 且未給 `--provider` 時列出可選 provider，`moda` 排第一且為預設選項，不靜默預設；非 TTY 維持 `moda` 預設。
