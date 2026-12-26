**Task ID:** D-289
**PR:** #846 https://github.com/wusung/oh-my-moda/pull/846
**分支：** D-289-swe-20262462
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462
**Head：** 75c82ab065d0bc839c496e477c681b4a06aded8e
**標題：** D-289: Bash 重定向不得寫入其他 worktree
**開立：** task_pr.py 2026-12-26 11:58:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-289
**分支：** D-289-swe-20262462
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462
**修正輪：** swe-20262467（退回檔 handoff/D-289-verify-fail.md 第二段，head 39eb06276）

## 退回項目與修正

1. `mv /abs/w2/f mine` 放行（來源未列為寫入目標，mv 會刪除來源）→ 修正：`mv` 的所有位置參數（來源）與 `-t` 目錄都判定為寫入目標；`cp`、`ln` 維持只判定目的地。
2. `setsid rm /abs/w2/f`、`ionice -c 3 rm /abs/w2/f` 放行（包裝命令清單不含）→ 修正：`WRAPPERS` 加入 `setsid`、`ionice`；`ionice` 的帶值選項（`-c`、`--class`、`-n`、`--classdata`）略過其值。

## 未做項目

無。退回檔未列「屬其他任務／阻塞於其他 REQ」條件。

## 已知殘留（未在本任務處理）

- 其他包裝命令（`chrt`、`taskset` 等需要額外位置參數者）未列入白名單；本輪只處理退回檔點名的命令。
- `env -S '…'`（字串內含命令）未解析，維持與修正前相同。
- 直譯器內部寫檔仍回到一般權限流程（D-032）。

## 本地驗證

- `cargo check --workspace --tests`：Finished（exit 0）。
- `cargo test --workspace --no-fail-fast`：各 test result 加總 382 passed，0 failed（exit 0）。
- 更新測試：`bash_targets/tests.rs::write_commands_targets`（mv 來源）、`wrapper_option_values_are_skipped`（setsid、ionice）。
- `scripts/py/module_lint.py`：`MODULE-LINT OK 1060`。

## 提交

```
git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462 log --oneline main..HEAD
```
見 PR 分支最新提交（75c82ab06 修正＋筆記；前兩輪 1a0716ed1、39eb06276）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
