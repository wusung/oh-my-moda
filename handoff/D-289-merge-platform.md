**Task ID:** D-289
**PR:** #846 https://github.com/wusung/oh-my-moda/pull/846
**分支：** D-289-swe-20262462
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462
**Head：** 7b73c23842058fb1ea2c81f87aed5c13ad3a33e6
**標題：** D-289: Bash 重定向不得寫入其他 worktree
**開立：** task_pr.py 2026-12-26 17:29:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-289
**分支：** D-289-swe-20262462
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-289-swe-20262462
**修正輪：** swe-20262478（退回檔 handoff/D-289-verify-fail.md 最後一段，head b03da7d51）

## 退回項目與修正

1. `cd /abs/w1 && git add src/a.rs`、`cd /abs/w1 && echo x > f`、`cd /abs/w1 && git checkout -b feat`、`cd /abs/w1 && mkdir docs` 回傳 `cannot determine the write target` → 修正：`cwd.rs` 的 `enter` 對靜態絕對路徑保留為靜態目錄（`Cwd::Static`，原 `Cwd::Relative` 更名）；其後的相對寫入解析為 `<絕對目錄>/<路徑>`，不帶路徑的寫入子命令以該目錄為目標。含 `.`、`..` 分量或為 `/` 的路徑仍 fail-closed（`Changed`）。跨出 worktree 的寫入（`cd /w1/../w2`、`cd /w2 && rm f`）維持拒絕。

## 未做項目

無。退回檔最後一段未列「屬其他任務／阻塞於其他 REQ」條件。

## 本地驗證

- `cargo check --workspace --tests`：Finished（exit 0）。
- `cargo test --workspace --no-fail-fast`：4805 passed, 0 failed, 11 ignored（exit 0）。
- `worktree_access` 相關 55 項全數通過。
- 測試調整：`cd /w2 && echo x > f`、`env -C /w2 rm f` 等原固定為 `Dynamic` 的斷言改為 `/w2/f`（誤判固化的斷言）；新增 `cd /w1 && git add src/a.rs`、`cd /w1/ && rm f`、`cd /w1 && cd sub && rm f` 等正常寫法，以及 `cd /w1/../w2`、`cd /`、`env -C /w2/.. rm f` 的 fail-closed 斷言。
- `scripts/py/module_lint.py`：`MODULE-LINT OK 1074`；`bash_targets.rs` 794 行（≤ 800）。

## 已知未涵蓋

- `git bundle create <file>` 的輸出檔未判定（退回檔未列，本輪未做）。

## 提交

```
7b73c2384 D-289: 絕對路徑 cd 後的相對寫入解析為該目錄下的路徑，不再誤拒
b03da7d51 D-289: 子殼層 ( … ) 結束時還原執行目錄；git archive -o、git format-patch -o 與 cargo vendor 路徑納入寫入判定
a099a9c9d D-289: cd 相對路徑後的寫入解析為外層 cwd 下的路徑，不再誤拒
31ddce765 D-289: cd／env -C 之後不帶路徑的 git／cargo 寫入子命令以切換目錄為目標
f32766622 D-289: 包裝命令 env -C／sudo -D 視為切換目錄；cp／ln 的 -t 黏值與叢集寫法；cargo fmt 與 rustfmt 路徑判定
75c82ab06 D-289: mv 來源與 setsid／ionice 包裝命令納入寫入判定
39eb06276 D-289: 寫入判定補 git／cargo 子命令路徑與包裝命令選項值
1a0716ed1 D-289: Bash 重定向不得寫入其他 worktree
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)
