**Task ID:** D-289
**PR:** #846 https://github.com/wusung/oh-my-moda/pull/846
**分支：** D-289-swe-20262462
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462
**Head：** 39eb06276e50ae17a67855a2364aa5d5f719799d
**標題：** D-289: Bash 重定向不得寫入其他 worktree
**開立：** task_pr.py 2026-12-26 11:12:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-289
**分支：** D-289-swe-20262462
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462
**修正輪：** swe-20262465（退回檔 handoff/D-289-verify-fail.md 的兩項實作缺陷）

## 退回項目與修正

1. `git worktree remove --force /abs/w2` 放行 → 修正：git／cargo 子命令的位置參數判定為寫入路徑（`git rm`、`git mv`、`git add`、`git restore`、`git checkout`、`git clean`、`git apply`、`git init`、`git clone`、`git reset`、`git update-index`、`git worktree add|remove|move`、`cargo new|init`）。`git worktree lock|unlock|list|prune` 不判定路徑（只改 metadata）。子命令為動態字詞時 fail-closed。
2. `nice -n 5 rm /abs/w2/f`、`timeout 5 rm /abs/w2/f` 放行 → 修正：包裝命令略過帶值選項（nice `-n`、timeout `-s`／`-k`、stdbuf、sudo、env、exec、time）與 `timeout` 的 DURATION 位置參數。

## 未做項目

無。退回檔未列「屬其他任務／阻塞於其他 REQ」條件。

## 已知殘留（未在本任務處理）

- `env -S '…'`（字串內含命令）未解析，維持與修正前相同。
- 直譯器內部寫檔仍回到一般權限流程（D-032）。

## 本地驗證

- `cargo check --workspace --tests`：exit 0。
- `cargo test --workspace --no-fail-fast`：4799 passed，0 failed，exit 0（第一輪 2 項 l5 失敗已定位為 `git worktree lock "$PWD"` 被誤判，修正後重跑全綠）。
- 新增測試：`bash_targets/tests.rs::git_and_cargo_path_subcommands`、`wrapper_option_values_are_skipped`。
- `scripts/py/module_lint.py`：`MODULE-LINT OK 1060`。

## 提交

```
git log --oneline main..HEAD
```
見 PR 分支最新提交（39eb06276 修正＋筆記；前一輪 1a0716ed1）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
