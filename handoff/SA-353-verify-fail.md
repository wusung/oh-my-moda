**Task ID:** SA-353
**來源：** 任務分支 `SA-353-swe-20262583` 的 PR #952 CI FAIL（head a8cbb1eaf），PR https://github.com/wusung/oh-my-moda/pull/952
**失敗項目**：完整 CI 5764 項中 1 項失敗：`oh-my-moda-cli::it sa093_sandbox_fs::settings_files_cannot_be_written`（合入 main 前擋下，PR 未合併）

**原因（lead 讀 CI log 與產品碼）：** 這是產品缺陷，不是偶發失敗。

- log：`sa093_sandbox_fs.rs:84:32 … NotFound`，`names()` 讀取的目錄不存在。測試事先建立空的 `.git/hooks`，沙箱命令結束後它不見了。
- `mounts.rs:160` 以 `Placeholder::join_dir(&first, mark == Mark::GitDir)` 加入既有空目錄；`removable` 為 true，所以 `release()` 最後會 `rmdir`。使用者自己的空 `hooks`、`worktrees`、`modules` 都會被刪掉。
- 這出自 lead 先前的裁決（派工單「最後離開者可以刪」），裁決錯誤，在此更正：**無法分辨空目錄是誰建的，就不可以刪。**

**更正後的裁決：** 只有**建立者**在最後離開時可以刪除目錄，所有種類都一樣。加入者只持共享鎖，永不刪除。建立者先離開、加入者還在時，目錄會留下；空的 `hooks`、`worktrees`、`modules` 對 git 沒有影響，可以接受。

**建議修正點**（在原分支 `SA-353-swe-20262583`、worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-353-swe-20262583`；路徑相對於 `oh-my-moda/crates/`）：

1. `oh-my-moda-agent/src/tool/sandbox/placeholder.rs`：`join_dir` 移除 `removable` 參數，一律以不可刪除加入。更新檔頭、`Mark::GitDir`、`join_dir` 的註解。
2. `oh-my-moda-agent/src/tool/sandbox/mounts.rs:160`：改為 `Placeholder::join_dir(&first)?`。
3. `oh-my-moda-agent/src/tool/sandbox/placeholder/tests.rs`：
   - `directory_placeholders_survive_while_another_holder_remains`：`GitDir` 與 `Dir` 結果相同，兩者離開後目錄仍在。補相反順序：加入者先離開、建立者最後離開 → 目錄刪除。
   - `a_users_empty_directory_is_never_removed`：`hooks`、`worktrees`、`modules` 三個名稱都測。
4. `oh-my-moda-cli/tests/it/sa353_sandbox_git.rs` 新增 `sa353_users_empty_git_dirs_are_kept`：真正的 git 目錄內，事先建立空的 `hooks`、`worktrees`、`modules`，執行一個沙箱命令後三個都還在。對照組：事先不存在時，命令結束後三個都不存在（佔位有清除）。
5. 不可修改 `sa093_sandbox_fs.rs`。
6. `docs/notes/swe/SA-353.md` 第 10 行改寫成新規則，並記下這次錯誤。

**驗證：**
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py check oh-my-moda-agent` 與 `check oh-my-moda-cli`；worktree 根目錄 `python3 -I scripts/py/module_lint.py`。
- GitHub：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-agent --lib placeholder`，要 QUICK PASS 且項數大於 0。
- 快速執行器沒有 `socat`，`sa353_`、`sa093_` 會印 SKIPPED，不算驗證；由 PR 的完整 CI 驗證。
- 本機不跑 cargo test／cargo build。

一個 commit（訊息含 `SA-353`，結尾 `Co-Authored-By: Claude Haiku 5.5 <noreply@anthropic.com>`）。通過後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-353` 重推，PR 說明若提到「最後離開者刪除」一併更正，並通知 lead。`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-353-merge-platform.md` 的 `**暫緩合併：**` 行要保留，由 lead 移除。

**分類：** 實作缺陷

## 重驗：PR #952 CI FAIL（run 52421000868）（head a8cbb1eaf161eb948f9927d3e43968f2367459ec）
**來源：** 任務分支 `SA-353-swe-20262583` 的 PR #952 CI FAIL（run 52421000868）（head a8cbb1eaf161eb948f9927d3e43968f2367459ec），PR https://github.com/wusung/oh-my-moda/pull/952
**失敗項目**：CI FAIL（run 52421000868）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 sa093_sandbox_fs::settings_files_cannot_be_written run=52421000868 base=52420551755

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-353` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 審查 `21cf22547`：通過，可進行 GitHub 測試與重推

module_lint OK 1211。`join_dir` 一律不可刪除；兩種離開順序、三個目錄名稱與整合測試的對照組都有，`sa093_sandbox_fs.rs` 沒有改動。

1. `quick_test.py test oh-my-moda-agent --lib placeholder` 通過（項數大於 0）後，以 `task_pr.py open SA-353` 重推，不用再等 lead。
2. PR 說明若有「最後離開者刪除」一併更正。
3. 重推會改寫 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-353-merge-platform.md`。重推後**立刻**檢查 `**暫緩合併：**` 行；不見了就照原文補回，再通知 lead 新的 head。
