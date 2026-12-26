**Task ID:** D-289
**PR:** #846 https://github.com/wusung/oh-my-moda/pull/846
**分支：** D-289-swe-20262462
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462
**Head：** 3718f2253e98ed7f28c6e75878ad84d8190d7a8c
**標題：** D-289: Bash 重定向不得寫入其他 worktree
**開立：** task_pr.py 2026-12-26 17:56:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-289
**分支：** D-289-swe-20262462
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462
**修正輪：** swe-20262481（退回檔 handoff/D-289-verify-fail.md 最後一段，head 7b73c2384）

## 退回項目與修正

1. `env -C sub true; echo x > l_rel`、`sudo -D sub true; echo x > l_rel` 放行，實際寫入 w2 → 修正：包裝命令（`env -C`、`sudo -D`）的目錄只作用於被包裝的那一個命令（`command()` 以 `replace` 暫存並於命令結束還原），之後的 `;`、`&&` 段回到外層目錄。
2. `env -C /abs/w2 ls; echo x > f` 把 w1 的 `f` 誤判為 w2 → 同上修正（目錄不再洩漏到後續段）。
3. `cargo install --root /abs/w2 …` 寫入 w2 放行 → 修正：`cargo install` 的 `--root`、`--path`（含 `=` 寫法）列為輸出選項，值判定為寫入目標；crate 名等位置參數不判定。
4. 退回檔該段原文在 `--root ` 處截斷（檔案內容本身不全），第 3 點依同類輸出選項推定，以測試涵蓋 `--root DIR`、`--root=DIR`、`--path DIR`、`--path=DIR`、無選項（`cargo install foo`）。

## 未做項目

無。退回檔最後一段未列「屬其他任務／阻塞於其他 REQ」條件。

## 本地驗證

- `cargo check --workspace --tests`：Finished（exit 0）。
- `cargo test --workspace --no-fail-fast`：3256 passed, 0 failed, 7 ignored（exit 0）。
- `worktree_access` 測試：57 passed, 0 failed。
- 新增測試：`wrapper_directory_applies_only_to_wrapped_command`、`cargo_install_root_and_path_are_targets`。
- `module_lint.py`：`MODULE-LINT OK 1062`；`bash_targets.rs` 800 行（≤ 800）。

## 已知未涵蓋

- `git bundle create <file>` 的輸出檔未判定（退回檔未列，本輪未做）。
- `rustfmt --check` 對 `cwd.rs` 有既有格式差異（非本輪改動，未處理）。

## 提交

```
3718f2253 D-289: 包裝命令的目錄只作用於被包裝的命令；cargo install --root／--path 納入寫入判定
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)
