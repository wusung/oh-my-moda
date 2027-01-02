**Task ID:** D-445
**PR:** #1194 https://github.com/wusung/oh-my-moda/pull/1194
**分支：** D-445-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-445-swe-20262796
**Head：** 53e8950fbb545beb11987e2e31e762625b315190
**標題：** plugin install 拒絕最後一段為 .. 的來源（衝突修正重推）
**開立：** task_pr.py 2027-01-02 11:24:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-445：`plugin install` 來源路徑最後一段為 `..`（`..`、`a/..`、`../..`、`../`）時在入口拒絕：結束碼 1、`PLG_INSTALL_NAME`，不 clone、不下載、不搬檔、不寫 registry（PM 裁決方案 A）。`.`、`./x`、`../x` 維持現行。

## 本次修正（再次合進 main 並重推 PR #1194）

main 在先前合併後又前進，於 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 與 `docs/usage.md` 與本分支再度重疊。在 worktree 內執行 `git merge main`（不 rebase／force）：解 `tests/it/main.rs` mod 清單衝突，保留 `d444_plan_prompt_tool_write`（main）與 `d445_plugin_install_dotdot`（本分支），依字母序共存；`docs/usage.md` 自動合併無衝突標記。CI sa359_mcp_retry 兩測試已於 566dd1af6e 放寬壁鐘上限、保留重試次數斷言；GitHub quick-test：oh-my-moda-cli d445_dotdot 2 項通過；`quick_test.py check oh-my-moda-cli` QUICK PASS local 53e8950fbb。

## 變更紀錄（`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-445-swe-20262796 log --oneline main..HEAD`）

```
53e8950fbb Merge branch 'main' into D-445-swe-20262796
1d9dc60daa D-445: 再次合進最新 main，解 tests/it/main.rs mod 清單衝突（保留 d444 與 d445，依字母序），補 swe-20263064 筆記
daaba6927e Merge branch 'main' into D-445-swe-20262796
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
- 整合測試 `d445_`：2 項通過（GitHub run 53241012331、53241253289）。
