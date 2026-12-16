**Task ID:** SA-087
**PR:** #239 https://github.com/wusung/oh-my-moda/pull/239
**分支：** SA-087-swe-20261545
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-087-swe-20261545
**Head：** e39217220720f6c57a0c7dc09d6b863554e85c6c
**標題：** Redo 驗收失敗：auto-mode 原始碼已完整，補單元測試與 redo 筆記
**開立：** task_pr.py 2026-12-17 02:19:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-087 Redo：驗收失敗修正（REQ-067 auto-mode）

## Task ID
SA-087

## 分支
SA-087-swe-20261545

## Worktree
/home/ubuntu/Workspace/oh-my-moda-wt/SA-087-swe-20261545

## 派工單
/home/ubuntu/Workspace/oh-my-moda/handoff/SA-087-swe-20261545.md

## `git log --oneline main..HEAD`
e3921722 SA-087: Redo 驗收失敗修正；auto-mode 原始碼已完整，補單元測試與 redo 筆記

## 改了哪些檔與原因
- crates/oh-my-moda-cli/src/commands/auto_mode/mod.rs：補 `#[cfg(test)] mod tests;`（新增單元測試入口）
- crates/oh-my-moda-cli/src/commands/auto_mode/tests.rs（新檔）：effective/filter_by_label 4 單元測試，對應 AC-067-01（未設定 autoMode 時以預設填充）、AC-067-02（使用者 allow 以使用者值為準）、AC-067-03（`--label` 不分大小寫前綴過濾）
- docs/notes/swe/SA-087.md：補 `## 2026-12-17 swe-20261545 Redo` 筆記（驗收 FAIL 結果／根因／教訓）

## 退回原因（docs/acceptance/SA-087.md）與本 Redo 的對應
AC-067-01~05 全部 FAIL：部署二進位 `ommd @ 78bf1e5c`（release/v0.6.0）未 clap 暴露 `auto-mode` 子命令群（config/defaults/reset 退回互動模式回 HTTP 400，或被 clap 拒絕 `unexpected argument`）。主因是實作／部署對不上：main @ 05ca82b0 已合併 PR #214 (e9b676ebe02e)，`commands/auto_mode/`、`args.rs:527`、`app.rs:689`、config crate `autoMode` 區段皆完整；逐條對照 REQ-067，`config`/`defaults [--label]`/`reset [-y]` 行為皆符合 AC-067-01~05。部署二進位僅未包含該變更，非原始碼缺陷，故本 Redo 不改行為原始碼。

## 驗證
- `cargo check --workspace --tests`：0 error
- `cargo test -p oh-my-moda-cli --bin ommd effective/filter_by`：4/4 通過
- `python3 -I scripts/py/module_lint.py --base main`：MODULE-LINT OK 203（無新違規）
- `cargo test --workspace --no-fail-fast`：僅 import/d018/sa201 3 個與本任務無關的既有 target 失敗；CI 仍為最終判定

**已合入：** PR #239 f50de6b135039f1fb5086129532cd0846c98750e（pr_merge.py）
