**Task ID:** D-289
**PR:** #857 https://github.com/wusung/oh-my-moda/pull/857
**分支：** D-289-swe-20262462
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462
**Head：** c37c582ad07190b8ac7588580224801418482356
**標題：** D-289: Bash 重定向不得寫入其他 worktree
**開立：** task_pr.py 2026-12-26 19:19:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-289
**分支：** D-289-swe-20262462
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462
**修正輪：** swe-20262484（退回檔 handoff/D-289-verify-fail.md 最後一段，head 3718f2253）

## 退回項目與修正

1. `git bundle create /w2/f HEAD`、`git diff --output /w2/f HEAD` 放行並寫入 w2 → 修正：`bundle create` 的第一個位置參數（檔案）為寫入目標，`verify`、`list-heads` 等動作不判定；`git diff`、`git log`、`git show` 的 `--output`（獨立、`=` 寫法）列為輸出選項。（`bash_targets/scope.rs`）
2. `cd ~/<w1 路徑> && git add src/a.rs`、`cd ~/<w1 路徑> && echo x > f` 被誤拒 → 修正：`cd`、`env -C`、`sudo -D` 的目錄以 `~`、`~/…` 展開為 `$HOME` 後視為靜態目錄，與絕對路徑 `cd` 相同；`$HOME` 不可用時仍 fail-closed。（`bash_targets/cwd.rs`）

## 未做項目

無。退回檔最後一段未列「屬其他任務／阻塞於其他 REQ」條件。

## 本地驗證

- `cargo check --workspace --tests`：Finished（exit 0）。
- `cargo test --workspace --no-fail-fast`：`4808 passed; 0 failed; 11 ignored`（逐 crate `test result` 加總）。
- 新增測試：`git_bundle_and_diff_output_are_targets`、`cd_home_relative_resolves_like_absolute`（`tests.rs`）。
- `module_lint.py --base main`：`bash_targets.rs` 800 行（≤ 800，未增長）；唯一 VIOLATION 為 `crates/oh-my-moda-agent/src/tool_render.rs`（124 > 30，本 PR 未改該檔）。

## 已知未涵蓋

- `rustfmt --check` 對 `cwd.rs` 的既有格式差異（非本輪改動，未處理）。
- `git bundle` 的 `unbundle`、`verify` 只讀或讀入，不判定。

## 與 main

- `git merge-tree` 檢查：與 main 無衝突，未 merge。

## 提交

```
c37c582ad D-289: git bundle create、git diff/log/show --output 的輸出檔納入寫入判定；cd ~ 展開為 HOME 的靜態目錄
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #857 ed6ad751d2f5986e1f9f06733ad22f7f94dcdf21（pr_merge.py）
