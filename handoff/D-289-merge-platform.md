**Task ID:** D-289
**PR:** #846 https://github.com/wusung/oh-my-moda/pull/846
**分支：** D-289-swe-20262462
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462
**Head：** a099a9c9dadb3aabfef9d7cf1706133697a681c6
**標題：** D-289: Bash 重定向不得寫入其他 worktree
**開立：** task_pr.py 2026-12-26 14:17:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-289
**分支：** D-289-swe-20262462
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462
**修正輪：** swe-20262473（退回檔 handoff/D-289-verify-fail.md 最後一段，head 31ddce765）

## 退回項目與修正

1. `cd oh-my-moda && cargo test`、`cd oh-my-moda && git commit -am x`、`cd oh-my-moda && echo x > f` 被誤拒（`cannot determine the write target of 'oh-my-moda'`）→ 修正：`cd`、`env -C`、`sudo -D` 指向靜態相對路徑（非絕對、非 `~`、非 `-` 開頭、不含 `..`）時，之後的相對寫入目標解析為 `<相對目錄>/<路徑>`，不再記為動態；不帶路徑的寫入子命令以該目錄為目標。含 `..`、動態字詞、`cd` 無參數、`pushd`／`popd` 仍 fail-closed。
2. 退回檔要求的 `cd /abs/w2 …` 放行案例維持拒絕（測試 `cwd_switch_makes_pathless_write_subcommands_targets` 仍通過）。

## 未做項目

無。退回檔最後一段未列「屬其他任務／阻塞於其他 REQ」條件。

## 本地驗證

- `cargo check --workspace --tests`：Finished（exit 0）。
- `cargo test --workspace --no-fail-fast`：4803 passed，1 failed，11 ignored。失敗項 `no_and_escape_interrupt_the_turn`（`oh-my-moda-cli` `sa355_approval_menu`，PTY 介面測試，全套件負載下等不到中斷）；單獨執行連續兩次皆 `ok`，與 bash 寫入判定無關。
- 新增／修改測試：`bash_targets/tests.rs::relative_cd_resolves_relative_targets_under_original_cwd`；`cd_switch…` 中 `cd sub && git reset --hard` 的斷言由 `Dynamic` 改為 `Path("sub")`。
- `scripts/py/module_lint.py`：`MODULE-LINT OK 1061`；`bash_targets.rs` 800 行（≤ 800），新邏輯放 `bash_targets/cwd.rs`（88 行）。
- 與 main 衝突檢查（`git merge-tree`）：無衝突，未 merge。

## 提交

```
a099a9c9d D-289: cd 相對路徑後的寫入解析為外層 cwd 下的路徑，不再誤拒
31ddce765 D-289: cd／env -C 之後不帶路徑的 git／cargo 寫入子命令以切換目錄為目標
f32766622 D-289: 包裝命令 env -C／sudo -D 視為切換目錄；cp／ln 的 -t 黏值與叢集寫法；cargo fmt 與 rustfmt 路徑判定
75c82ab06 D-289: mv 來源與 setsid／ionice 包裝命令納入寫入判定
39eb06276 D-289: 寫入判定補 git／cargo 子命令路徑與包裝命令選項值
1a0716ed1 D-289: Bash 重定向不得寫入其他 worktree
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)
