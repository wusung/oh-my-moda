**Task ID:** FIX-instance-test-real-herdr
**PR:** #367 https://github.com/wusung/oh-my-moda/pull/367
**分支：** FIX-instance-test-real-herdr-swe-20261790
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/FIX-instance-test-real-herdr-swe-20261790
**Head：** 7ffde8a44f059b2b5289c01c62001c144cb8492c
**標題：** FIX-instance-test-real-herdr: 測試不得呼叫真 herdr，注入 herdr 執行檔路徑
**開立：** task_pr.py 2026-12-19 10:42:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## Task ID
FIX-instance-test-real-herdr

## 分支 / worktree
- 分支：FIX-instance-test-real-herdr-swe-20261790（從最新 main 056fc9ced 分出）
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/FIX-instance-test-real-herdr-swe-20261790/oh-my-moda（HEAD 7ffde8a44）

## 本次修正與原因
coordinator 2026-12-19 08:30 通報 instance 測試呼叫真 herdr，開出測試 tab（label swe-123）佔 swe 名額。Lead 裁決：採「instance 模組注入 herdr 執行檔路徑」，測試直接指定假 herdr 絕對路徑，不靠 PATH。

修改三個檔案（+29 / -29，純行為修正，無新檔）：
1. `crates/oh-my-moda-cli/src/instance.rs`：新增 `herdr_cmd()`，優先讀環境變數 `OMMD_HERDR_CMD`；未設定則 `Command::new("herdr")`。所有 `Command::new("herdr")` 替換為 `herdr_cmd()`。
2. `crates/oh-my-moda-cli/src/instance/tests.rs`：`install_fake_herdr()` 改設 `OMMD_HERDR_CMD` 為假 herdr 絕對路徑，不呼叫 `env::set_var("PATH", ...)`。
3. `crates/oh-my-moda-cli/tests/instance.rs`：同樣改為設 `OMMD_HERDR_CMD`，不動 PATH。

## 驗收條件
- `cargo check --workspace --tests`：通過
- `cargo test -p oh-my-moda-cli instance`（頂層 9/9、子模組含在 lib 57/57）：全綠，0 failed
- 在 herdr pane 內跑 `cargo test -p oh-my-moda-cli instance` 兩次（nextest 未安裝，以 cargo test 等同驗證），`herdr tab list` 兩次均不出現 swe-123、swe-999 等測試 label。

## commits (main..HEAD)
7ffde8a44 FIX-instance-test-real-herdr: 測試不得呼叫真 herdr，注入 herdr 執行檔路徑

## 後續
TASKPR OPEN 後本輪結束：不合併、不移除 worktree、不直接執行 gh；推進器之後會關本 tab。
