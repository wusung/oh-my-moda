**Task ID:** MAIN-CI-fail-4fd9927e7bb1
**來源：** PR #374 合入 main（merge commit 4fd9927e7bb14d8234b04ecbded2cc446284e0bc）後，main push CI 失敗；相對合併前基準（4fd9927e7bb1^1）是新失敗（CI NEWFAIL）。
**失敗項目：** `ommd::commands::autocompact::tests::show_window_default_when_no_settings`（build-test job failure）

**原因（ci-result.sh 真實輸出）：**
> RUN 50448658590 commit=4fd9927e7bb14d8234b04ecbded2cc446284e0bc
> JOB changes success
> JOB deps success
> JOB windows-build failure
> JOB scripts-e2e success
> JOB fmt success
> JOB lint success
> JOB build-test failure
> JOB release-bin skipped
> FAILED ommd::commands::autocompact::tests::show_window_default_when_no_settings
> BASE 50446896755 failed=0
> CI NEWFAIL 1 ommd::commands::autocompact::tests::show_window_default_when_no_settings run=50448658590 base=50446896755

**根因：** autocompact 測試共用 `test_path()` 函數，僅以執行緒 ID 命名暫存檔（`ommd-autocompact-test-{threadId}.json`）。CI 平行跨程序執行時執行緒 ID 可重複碰撞，導致檔案互相覆寫、讀回舊內容、斷言失敗。PR #374 新增 copy_command 測試改變了測試並行執行模式，觸發了此既有碰撞問題。此為與 MAIN-CI-fail-408b7df52996、b23b501f7ba8 相同的根因。

**建議修正點：**
1. `oh-my-moda/crates/oh-my-moda-cli/src/commands/autocompact/tests.rs`：於 `test_path()` 加入單調遞增序號（`ommd-autocompact-test-{threadId}-{n}.json`），與 main 上 SA-100（042fec1d7）及之前兩次修正相同做法
2. 本機先跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 都通過後 commit（CI 仍為最終判定）
3. 僅修本任務的問題；不合併、不直接執行 gh、不 prompt platform

**分類：** 實作缺陷（CI NEWFAIL，build-test job）

## 重驗：PR #377 merge-guard FAIL（head 246aab3b52abbf260f9a2923697a226f87daccc8）
**來源：** 任務分支 `MAIN-CI-fail-4fd9927e7bb1-swe-20261810` 的 PR #377 merge-guard FAIL（head 246aab3b52abbf260f9a2923697a226f87daccc8），PR https://github.com/wusung/oh-my-moda/pull/377
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-CI-fail-4fd9927e7bb1` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
