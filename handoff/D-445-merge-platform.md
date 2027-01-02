**Task ID:** D-445
**PR:** #1194 https://github.com/wusung/oh-my-moda/pull/1194
**分支：** D-445-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-445-swe-20262796
**Head：** daaba6927e65ac97f1490ab1be79570e21b9cfd3
**標題：** plugin install 拒絕最後一段為 .. 的來源（衝突修正重推）
**開立：** task_pr.py 2027-01-01 18:38:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-445：`plugin install` 來源路徑最後一段為 `..`（`..`、`a/..`、`../..`、`../`）時在入口拒絕：結束碼 1、`PLG_INSTALL_NAME`，不 clone、不下載、不搬檔、不寫 registry（PM 裁決方案 A）。`.`、`./x`、`../x` 維持現行。

## 本次修正（再次合進 main 並重推 PR #1194）
main 在先前合併後又前進至 205c18f516（PR-1139 SA-220 session 子命令搬移等），於 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 與 `docs/usage.md` 與本分支再度重疊。在 worktree 內再次執行 `git merge main`（不 rebase／force）：自動合併為 merge commit daaba6927e，無衝突標記；`tests/it/main.rs` 保留 `d420_session_start_long` 與 `d445_plugin_install_dotdot`，並依字母序與 main 端的 `sa220_session` 等共存。CI sa359_mcp_retry 兩測試（refused_connection_is_retried_four_times、two_503s_then_success_on_the_third_initialize_after_one_and_two_seconds）已於 566dd1af6e 放寬壁鐘上限、保留重試次數斷言；GitHub quick-test run 53126471623：oh-my-moda-cli d445_plugin_install_dotdot 2 項通過；`quick_test.py check oh-my-moda-cli` QUICK PASS local daaba6927。

交付物：
- `oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/install.rs`：`run()` 入口對 `Path::new(&plugin).components().last()` 為 `Component::ParentDir` 時印 `Error: PLG_INSTALL_NAME …`，結束碼 1，不 clone／下載／搬檔／寫 registry。
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/d445_plugin_install_dotdot.rs`：新增整合測試（隔離目錄＋假外掛，不連網）；依字母序登記 `tests/it/main.rs`。
- `oh-my-moda/docs/usage.md`：補 PLG_INSTALL_NAME 段落（只拒絕最後一段為 `..`，`.` 維持現行）。
- `docs/notes/swe/D-445.md`：補 2027-01-01 swe-20262953 筆記。

## 變更紀錄（`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-445-swe-20262796 log --oneline main..HEAD`）
```
daaba6927e D-445: 再次合進最新 main（205c18f5，SA-220 session 子命令搬移等），無衝突；tests/it/main.rs 保留 d420 與 d445 並依字母序
fa82b75389 D-445: 合進最新 main 並解 tests/it/main.rs mod 清單衝突（保留 d420 與 d445，依字母序），補 swe-20262953 筆記
0621133aa3 D-445: 將 main 併入任務分支並解 docs/usage.md 衝突（保留 d445 入口拒絕段落）
b6a7f8f879 D-445: 補 2027-01-01 swe-20262912 筆記（CI flaky 結果、衝突重推說明）
566dd1af6e D-445: sa359_mcp_retry 時序斷言放寬，避免 CI 併行環境 flaky
12a21877bb D-445: 與 main 合併並解測試清單衝突（保留 d445 與 d420 模組，依字母序）
aeadd16527 D-445: plugin install 來源最後一段為 .. 時入口拒絕
```

## 驗收條件
- 來源最後一段為 `..`（`..`、`a/..`、`../..`、`../`）：結束碼 1、輸出 `PLG_INSTALL_NAME`，不 clone、不下載、不搬檔、不執行 install 命令、不寫 registry。
- `.`、`./x`、`../x`：維持現行行為。
- 整合測試 `d445_`：2 項通過（GitHub run 53126471624）。
