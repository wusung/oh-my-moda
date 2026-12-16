**Task ID:** SA-221
**PR:** #141 https://github.com/wusung/oh-my-moda/pull/141
**分支：** SA-221-swe-20261352
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352
**Head：** a0df849fc15d35e70bb417409e1ef4e1e57337d3
**標題：** SA-221: args.rs 歸入 lint 上限、兩項 FR-221 缺陷已修正，與 main 同步，重推 PR #141
**開立：** task_pr.py 2026-12-16 12:55:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-221
**分支:** SA-221-swe-20261352
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-swe-20261460.md
**參照合併單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-merge-platform.md

## 改動與原因
PR #141 因兩項 FR-221 實作缺陷並與 main 衝突退回（handoff/SA-221-verify-fail.md，分類：實作缺陷）。本輪僅修本任務的阻塞項，並與 main 同步，重推同一張 PR（不開新 PR、不合併、不自行 gh）：

1. CI lint 新違規：`crates/oh-my-moda-cli/src/args.rs` 由 main 版 785 行增至 805 行，超過 FILE_MAX 800，module_lint FAIL 會擋下合併。移除現已由 `crate::tools::parse_tools` 取代的本分支重複定義，args.rs 現為 793 行（≤ 800），module_lint OK。
2. FR-221-06／FR-221-02 兩項實作缺陷已在樹中修正：`auth status` 未登入 `method` 輸出 "none"（`AuthSource::None` 回傳 `CredentialMethod::None`，與 `loggedIn:false`、`source:"none"` 一致）；`auth login` TTY 未給 `--provider` 時列出可選 provider、`moda` 排第一、Enter 預設，不靜默預設；非 TTY 維持 `moda` 預設。
3. 與 main 同步：`git merge main`（args.rs 衝突已以保留本分支 `parse_tools`/`Auth(AuthCommands)` 方式解決；非 rebase，無 force）。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352 log --oneline main..HEAD`：
5b75ce31 Merge branch 'main' into SA-221-swe-20261352
2d4ea9b5 SA-221: 補寫 2026-12-16 swe-20261460 修正筆記（PR #141 退回根因與教訓）
1ca8ec38 SA-221: args.rs 縮至 800 行以內滿足模組化 lint，補寫 2026-12-16 修正筆記
a0df849f SA-221: 移除 args.rs 重複的 parse_tools 定義，使檔案線數回到 lint 上限以下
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

## 本機驗收（2026-12-16；CI 仍為最終判定）
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：d018_input_echo、sa201_paste_collapse 兩測試目標失敗（sa201_cache_lost_placeholder_removed_and_notified 斷言失敗）；兩測試檔與 main 版本完全相同（`git diff main HEAD -- crates/oh-my-moda-cli/tests/` 無輸出），為主線既存失敗，非本任務範圍，不修。
- `scripts/py/module_lint.py`：MODULE-LINT OK 167；`args.rs` 793 行 ≤ 800。

## 驗收條件（REQ-221）
- FR-221-06：`auth status` 未登入時 `method` 輸出 "none"，與 `loggedIn:false`、`source:"none"` 一致。
- FR-221-02：`auth login` TTY 且未給 `--provider` 時列出可選 provider，`moda` 排第一且為預設選項，不靜默預設；非 TTY 維持 `moda` 預設。

**已合入：** PR #141 3d68ce158b7c00104f2ba8db056166847b8a47c4（pr_merge.py）
