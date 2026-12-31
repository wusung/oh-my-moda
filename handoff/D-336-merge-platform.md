**Task ID:** D-336
**PR:** #1053 https://github.com/wusung/oh-my-moda/pull/1053
**分支：** D-336-swe-20262715
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-336-swe-20262715
**Head：** fee4b61349338cf4a5c418fe789886ebd0dbe32b
**標題：** 系統提示與工具說明：減少模型呼叫次數
**開立：** task_pr.py 2026-12-31 07:36:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-336：CI 失敗修正（d225 Bash 說明斷言）。PR #1053 維持開張，同一分支 D-336-swe-20262715 重推，不另外開 PR。

**失敗項目（handoff/D-336-verify-fail.md）：**
CI run 52832004666 單一項失敗 `oh-my-moda-cli::it d225_bash_shell::ac13_the_description_names_bash_and_never_changes`（d225_bash_shell.rs:230）。測試要求 Bash 工具說明不含任何數字；D-336 在 bash 工具說明加入固定文字 `(30 seconds by default)`（含數字 `30`）而判定失敗。

**根因：** 該說明在會話中不變，REQ-320 FR-320-10 只禁止路徑與版本，故產品碼正確、不改；應改測試斷言，先扣除固定的時間上限文字，其餘數字仍不允許。

**本次修正（commit fee4b6134，與筆記同一個 commit）：**
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/d225_bash_shell.rs`：`ac13_…` 斷言先以 `text.replace("(30 seconds by default)", "")` 扣除固定時間上限文字，再檢查不含 `/bin` 與任何數字。
- `docs/notes/swe/D-336.md`：檔尾追加 `## 2026-12-31 swe-20262720` 節，寫結果、根因、教訓（只追加，不改舊內容）。

**驗收條件：** `d225_` 測試全過；只修本任務的問題、不改其他檔案；不另外開 PR、不合併、不移除 worktree；筆記與修正同一個 commit。

**本地檢查：** `python3 -I .../quick_test.py check oh-my-moda-cli` → QUICK PASS local（編譯通過）。GitHub quick-test 將重跑 `d225_`。

**git log --oneline main..HEAD：**
fee4b6134 D-336: d225 說明檢查扣除固定時間上限文字
050762def Merge branch 'main' into D-336-swe-20262715
653bee462 D-336: swe-20262715 第 3 個 commit：統計腳本與筆記
723c1ed82 D-336: swe-20262715 bash 工具說明測試（補充第 2 個 commit 缺漏）
79741477d D-336: swe-20262715 第 2 個 commit：內建工具說明，減少模型呼叫
11c2f5b3e D-336: swe-20262715 第 1 個 commit 再修正（標題清單加冒號）
d6696167d D-336: swe-20262715 第 1 個 commit 修正（修正 lead 審查 5 點）
213a7957e D-336: swe-20262715 第 1 個 commit：系統提示與工具區段，減少模型呼叫

**分支：** D-336-swe-20262715
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-336-swe-20262715
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-336-swe-20262720.md
**退回檔：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-336-verify-fail.md
**原 PR：** #1053 https://github.com/wusung/oh-my-moda/pull/1053（同一張 PR 更新、重新 review）

**已合入：** PR #1053 0f5ed344685345feb764668dda07c1ac80e929f4（pr_merge.py）
