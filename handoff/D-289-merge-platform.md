**Task ID:** D-289
**PR:** #846 https://github.com/wusung/oh-my-moda/pull/846
**分支：** D-289-swe-20262462
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462
**Head：** 31ddce765c2e7dc944af86fffa9fa30c8e42cc4f
**標題：** D-289: Bash 重定向不得寫入其他 worktree
**開立：** task_pr.py 2026-12-26 13:09:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-289
**分支：** D-289-swe-20262462
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462
**修正輪：** swe-20262470（退回檔 handoff/D-289-verify-fail.md 第四段，head f327666）

## 退回項目與修正

1. `cd /abs/w2 && git reset --hard`、`git clean -fdx`、`git checkout -f`、`env -C /abs/w2 git clean -fdx` 放行（不帶路徑的寫入子命令無目標）→ 修正：`cd`、`pushd`、`popd`、`env -C`、`sudo -D` 之後，寫入子命令（git 非唯讀子命令、cargo 非 metadata 類）以切換後的目錄為寫入目標；目錄不可靠（`cd` 無參數、`pushd`、`popd`）fail-closed。
2. `cd /abs/w2 && git commit -am x`、`git stash`、cargo 同類命令 → 同上，由同一規則涵蓋。
3. 退回檔第四段原文在 `carg` 處截斷，本輪依可見前綴與同類命令推定處理範圍（cargo 寫入子命令以目前目錄為目標）。

## 未做項目

無。退回檔未列「屬其他任務／阻塞於其他 REQ」條件。

## 已知殘留（未在本任務處理）

- 切換目錄後 `git diff --output=…` 等寫檔選項不解讀（唯讀清單內的子命令仍放行）。
- `cd` 後的狀態為整條命令沿用（sticky）：`env -C /w2 cmd; git reset --hard` 的第二個 git 也判定為 /w2，屬保守誤判。
- 直譯器內部寫檔仍回到一般權限流程（D-032）。

## 本地驗證

- `cargo check --workspace --tests`：Finished（exit 0）。
- `cargo test --workspace --no-fail-fast`：各 test result 加總 4803 passed，0 failed，11 ignored（exit 0）。
- 新增測試：`bash_targets/tests.rs::cwd_switch_makes_pathless_write_subcommands_targets`；既有測試改為 `Cwd::Original` 參數。
- `bash_targets.rs` 行數 794（≤ 800）；新增 `bash_targets/cwd.rs`。
- `module_lint.py`（worktree）：`MODULE-LINT OK 1061`。

## 提交

```
git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462 log --oneline main..HEAD
```
見 PR 分支最新提交（31ddce765 修正＋筆記；前幾輪 f32766622、75c82ab06、39eb06276、1a0716ed1）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
