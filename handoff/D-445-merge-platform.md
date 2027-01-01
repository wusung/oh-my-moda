**Task ID:** D-445
**PR:** #1194 https://github.com/wusung/oh-my-moda/pull/1194
**分支：** D-445-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-445-swe-20262796
**Head：** 12a21877bb98f73d65a460aed57066a909a2fcd2
**標題：** plugin install 拒絕最後一段為 .. 的來源（衝突修正重推）
**開立：** task_pr.py 2027-01-01 10:36:34（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-445：`plugin install` 的來源路徑最後一段為 `..`（`..`、`a/..`、`../..`、`../`）時在入口拒絕：結束碼 1、`PLG_INSTALL_NAME`，不 clone、不下載、不搬檔、不寫 registry（PM 裁決方案 A）。`.`、`./x`、`../x` 維持現行。

## 本次修正（衝突重推）
PR #1194 分支 `D-445-swe-20262796` 與 main 衝突（head aeadd16527），GitHub 無法合併。在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-445-swe-20262796` 執行 `git merge main`（不 rebase／force），解 `crates/oh-my-moda-cli/tests/it/main.rs` 測試清單衝突：保留 `d445_plugin_install_dotdot` 與 `d420_session_start_long` 兩模組，依字母序排列；commit 後以 `quick_test.py test oh-my-moda-cli d445_plugin_install_dotdot` 在 GitHub 跑相關測試到 QUICK PASS（run 53076527551，2 項通過）。

## 交付物
- `oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/install.rs`：`run()` 入口對 `Path::new(&plugin).components().last()` 為 `Component::ParentDir` 時印 `Error: PLG_INSTALL_NAME …`，結束碼 1，不 clone／下載／搬檔／寫 registry。
- `oh-my-moda/tests/it/d445_plugin_install_dotdot.rs`：新增整合測試（隔離目錄＋假外掛，不連網）；依字母序登記 `tests/it/main.rs`。
- `oh-my-moda/docs/usage.md`：補 PLG_INSTALL_NAME 段落（只拒絕最後一段為 `..`，`.` 維持現行）。
- `docs/notes/swe/D-445.md`：補 2027-01-01 swe-20262865 筆記（結果／根因／教訓）。

## 變更紀錄（`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-445-swe-20262796 log --oneline main..HEAD`）
```
12a21877bb D-445: 與 main 合併並解測試清單衝突（保留 d445 與 d420 模組，依字母序）
aeadd16527 D-445: plugin install 來源最後一段為 .. 時入口拒絕
```

## 驗收條件
- 來源最後一段為 `..`（`..`、`a/..`、`../..`、`../`）：結束碼 1、輸出 `PLG_INSTALL_NAME`，不 clone、不下載、不搬檔、不執行 install 命令、不寫 registry。
- `.`、`./x`、`../x`：維持現行行。
- 整合測試 `d445_`：2 項通過（GitHub run 53076527551）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
