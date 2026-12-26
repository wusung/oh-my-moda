**Task ID:** D-289
**PR:** #846 https://github.com/wusung/oh-my-moda/pull/846
**分支：** D-289-swe-20262462
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462
**Head：** f327666228573c89a176e7b71c8f64ff6b344c85
**標題：** D-289: Bash 重定向不得寫入其他 worktree
**開立：** task_pr.py 2026-12-26 12:36:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-289
**分支：** D-289-swe-20262462
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462
**修正輪：** swe-20262468（退回檔 handoff/D-289-verify-fail.md 第三段，head 75c82ab06）

## 退回項目與修正

1. `env -C /abs/w2 rm f`、`sudo -D /abs/w2 rm f` 放行（目錄當選項值略過、未記錄切換）→ 修正：包裝命令的 `-C`（env）、`-D`（sudo）、`--chdir[=DIR]` 與黏值寫法（`-C/dir`、`-iC/dir`）視為切換目錄，比照 `cd`；重定向由外層 shell 套用，不受影響。
2. `cp -rt /abs/w2/dir a b`、`cp -t/abs/w2/dir a`、`ln -sft /abs/w2 a` 放行（合併或黏值 `-t` 未辨識）→ 修正：短選項叢集中的 `t`（`-rt`、`-sft`）與黏值（`-t/dir`）、`--target-directory` 的唯一縮寫與 `=` 形式皆判定為目的目錄；叢集中 `S`（`-S SUFFIX`）之後的字元不解讀。
3. `cargo fmt -- /abs/w2/src/lib.rs` 放行 → 修正：`cargo fmt` 列入路徑子命令，`--` 之後的位置參數判定為寫入目標；`rustfmt` 列入全部位置參數即寫入的命令。

退回檔第三段第 (3) 點原文在檔案中截斷，本輪依其可見前綴與同類命令推定處理範圍。

## 未做項目

無。退回檔未列「屬其他任務／阻塞於其他 REQ」條件。

## 已知殘留（未在本任務處理）

- `rustfmt --check` 等唯讀模式也會被判定為寫入目標（僅造成多一次權限確認，不放行）。
- 其他需要額外位置參數的包裝命令（`chrt`、`taskset`）未列入白名單。
- `env -S '…'`（字串內含命令）未解析，維持與修正前相同。
- 直譯器內部寫檔仍回到一般權限流程（D-032）。

## 本地驗證

- `cargo check --workspace --tests`：Finished（exit 0）。
- `cargo test --workspace --no-fail-fast`：各 test result 加總 4802 passed，0 failed，11 ignored（exit 0）。
- 新增測試：`bash_targets/tests.rs::wrapper_chdir_makes_relative_targets_dynamic`、`copy_link_target_dir_forms`、`cargo_fmt_and_rustfmt_path_operands`。
- `bash_targets.rs` 行數 772（≤ 800）。
- `module_lint.py` 對主 checkout：`MODULE-LINT OK 1060`；對本 worktree 報 `tool_render.rs 124 > 30`，該檔與 main 相同、不在本 diff 內。

## 提交

```
git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462 log --oneline main..HEAD
```
見 PR 分支最新提交（f32766622 修正＋筆記；前三輪 75c82ab06、39eb06276、1a0716ed1）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
