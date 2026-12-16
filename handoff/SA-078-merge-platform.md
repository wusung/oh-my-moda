**Task ID:** SA-078
**PR:** #207 https://github.com/wusung/oh-my-moda/pull/207
**分支：** SA-078-swe-20261483
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-078-swe-20261483
**Head：** bcd3f30c32c8d9b5e7269a46fcdd8a5140d8ea4c
**標題：** SA-078 Startup download
**開立：** task_pr.py 2026-12-16 16:58:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-078
**分支：** SA-078-swe-20261483
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-078-swe-20261483

## 本次修正與原因
CI lint 失敗（SA-078-verify-fail.md：CI FAIL 49755199983 job=lint）：`oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs::run` 從基準 292 行成長為 298 行，因 `--startup-download` 分支直接塞進該已超標函式，觸發模組化棘輪規則（基準內項目不得變大），PR #207 合入 main 前被擋下。

修正：把下載的列印／退出邏輯抽出 `oh-my-moda/crates/oh-my-moda-cli/src/startup.rs` 的 `startup::run_startup_download()`，`default.rs::run` 僅呼叫該函式，行數回到 289 行（≤ 基準 292）。行為不變：成功輸出 `Startup files downloaded` 並以碼 0 結束；失敗輸出 `Error: failed to download startup files` 並以非零碼結束；SHA256 不符則不寫入檔案並報錯；保留最多 3 次重試。
同步以 `--write-baseline` 下修 `scripts/module-baseline.json`（292 → 289），並補寫 `oh-my-moda/docs/notes/swe/SA-078.md` 第 `## 2026-12-16 swe-20261488` 節（結果／根因／教訓）。筆記與修正於同一 commit bcd3f30c。
只修本任務的問題；未額外動其他檔。

## 驗證（本機，worktree 內執行）
`cargo check --workspace --tests`：通過（Finished，無錯誤；僅預先存在的警告）
`cargo test --workspace --no-fail-fast`：全通過（所有 crate 測試摘要均為 ok，0 failed）
`python3 -I scripts/py/module_lint.py --repo .`：`MODULE-LINT OK 171`；隨後 `--write-baseline` 寫回基準檔

## `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-078-swe-20261483 log --oneline main..HEAD`
bcd3f30c SA-078: 將 --startup-download 分支抽出為 startup::run_startup_download()，使 default.rs::run 回到基準以下（289 行），修 CI lint 違規
d006d9e1 SA-078: 實作 --startup-download 啟動檔案下載（重試、SHA256 驗證、驗收訊息與退出碼）

## 驗收條件
參照 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-021-startup-download.md 逐項驗收 AC-021-01 ~ AC-021-04（含 FR-021-04/05、NFR-021-03/04/05）：首次執行 `--startup-download` 自動下載啟動檔案；成功訊息與退出碼 0；失敗（含重試 3 次後仍失敗）錯誤訊息與非零退出碼；SHA256 不符則不寫入檔案並報錯。

**已合入：** PR #207 e626d1d3cc1a925a06cc956f032498ee27354e39（pr_merge.py）
