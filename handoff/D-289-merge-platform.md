**Task ID:** D-289
**PR:** #846 https://github.com/wusung/oh-my-moda/pull/846
**分支：** D-289-swe-20262462
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462
**Head：** b03da7d51625fde2cd376547a387f0f7b8aaa225
**標題：** D-289: Bash 重定向不得寫入其他 worktree
**開立：** task_pr.py 2026-12-26 15:03:43（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-289
**分支：** D-289-swe-20262462
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462
**修正輪：** swe-20262475（退回檔 handoff/D-289-verify-fail.md 最後一段，head a099a9c9d）

## 退回項目與修正

1. `(cd sub); echo x > l_rel` 放行（實際寫入 w2）→ 修正：`(`、`)` 改為獨立 token；進入 `(` 保存執行目錄，離開 `)` 還原。不成對的 `)` 視為目錄不可靠（fail-closed）。
2. `git archive -o /abs/w2/f HEAD`、`git archive --output=…`、`-o/abs`、`git format-patch -o DIR`、`cargo vendor /abs/w2/vendor` 放行 → 修正：`git archive` 的 `-o`／`--output` 值與 `git format-patch` 的 `-o`／`--output-directory` 值判定為寫入目標（位置參數 revision／路徑不判定）；`cargo vendor` 的位置參數列為寫入路徑。`cd /w2 && git archive HEAD` 依切換後目錄判定。

## 未做項目

無。退回檔最後一段未列「屬其他任務／阻塞於其他 REQ」條件。

## 本地驗證

- `cargo check --workspace --tests`：Finished（exit 0）。
- `cargo test --workspace --no-fail-fast`：4806 passed, 0 failed, 11 ignored（exit 0）。
- 新增測試：`bash_targets/tests.rs::subshell_restores_cwd_after_close_paren`、`git_archive_output_and_cargo_vendor_path`；`worktree_access` 相關 55 項全數通過。
- `scripts/py/module_lint.py`：`MODULE-LINT OK 1074`；`bash_targets.rs` 794 行（≤ 800），新邏輯放 `bash_targets/scope.rs`（66 行）。

## 已知未涵蓋

- `git bundle create <file>` 的輸出檔未判定（退回檔未列，本輪未做）。

## 提交

```
b03da7d51 D-289: 子殼層 ( … ) 結束時還原執行目錄；git archive -o、git format-patch -o 與 cargo vendor 路徑納入寫入判定
a099a9c9d D-289: cd 相對路徑後的寫入解析為外層 cwd 下的路徑，不再誤拒
31ddce765 D-289: cd／env -C 之後不帶路徑的 git／cargo 寫入子命令以切換目錄為目標
f32766622 D-289: 包裝命令 env -C／sudo -D 視為切換目錄；cp／ln 的 -t 黏值與叢集寫法；cargo fmt 與 rustfmt 路徑判定
75c82ab06 D-289: mv 來源與 setsid／ionice 包裝命令納入寫入判定
39eb06276 D-289: 寫入判定補 git／cargo 子命令路徑與包裝命令選項值
1a0716ed1 D-289: Bash 重定向不得寫入其他 worktree
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)
