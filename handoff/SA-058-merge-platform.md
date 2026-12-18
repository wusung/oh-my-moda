**Task ID:** SA-058
**PR:** #320 https://github.com/wusung/oh-my-moda/pull/320
**分支：** SA-058-swe-20261701
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-058-swe-20261701
**Head：** 324782b6c777a7eca90b2d985fe11dacbd22a14b
**標題：** Redo 補寫 SA-058 swe 筆記，記錄 AC-058 驗收退回根因與教訓
**開立：** task_pr.py 2026-12-18 15:16:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-058
分支: SA-058-swe-20261701
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-058-swe-20261701
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-058-swe-20261701.md
git log --oneline main..HEAD:
324782b6c SA-058: Redo 補寫 SA-058 swe 筆記，記錄 AC-058 驗收退回根因與教訓

## 逐條對應退回原因的修正
驗收檔 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-058.md 三條 AC（AC-058-01/02/03）此前於部署二進位 78bf1e5c 以 `error: unexpected argument '--no-chrome' found` rc=2 失敗；PM（2026-12-18）判定為實作缺陷，非需求待釐清。

根因：部署二進位與沙盒原始碼 main @ 600f5ab3 不一致（--no-chrome 旗標未於部署建出現；deployed.json tasks 欄位不含 SA-058）。原始碼層面已於 65d398e2 實作：
- crates/oh-my-moda-cli/src/args.rs 定義 `--chrome` 與 `--no-chrome`，`--no-chrome` 優先；`chrome_enabled()` 為 `chrome && !no_chrome`（args.rs:285-293, 400-406）。
- crates/oh-my-moda-cli/tests/no_chrome.rs 三則 AC 整合測試分別對應 AC-058-01/02/03。
- Codebase 無 Chrome 瀏覽器介面啟動路徑，預設即不啟動 Chrome，符合 FR-058-03 / NFR-058-03。

本 Redo 輪無原始碼行為改動，僅補寫 docs/notes/swe/SA-058.md 筆記（結果、根因、教訓），與修正同一個 commit（324782b6c）。

## 驗收條件
- `cargo check --workspace --tests`：通過（EXIT=0）
- `cargo test --workspace --no-fail-fast`：全區 0 失敗（EXIT=0）
- `cargo test -p oh-my-moda-cli --test no_chrome`：3 passed，AC-058-01/02/03 全通過

純文件：是（僅增補 swe 筆記，無行為改動）。
