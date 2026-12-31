**Task ID:** D-336
**來源：** PR #1053 完整 CI（run 52832004666，head `050762def`），lead 分析（2026-12-31）。審查判定是 PASS，只有這一項測試失敗。
**分類：** 實作缺陷
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-336-swe-20262715（沿用同一分支與 PR，不另開）
**原派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-336-swe-20262715.md

## 失敗

7,822 項中 1 項失敗：`oh-my-moda-cli::it d225_bash_shell::ac13_the_description_names_bash_and_never_changes`（`d225_bash_shell.rs:230`）。

## 原因

這個測試要求 Bash 工具說明不含任何數字，用意是不帶出 bash 版本。D-336 在說明加了固定文字 `(30 seconds by default)`。REQ-320 FR-320-10 只禁止路徑與版本，而這句文字在會話中不變，所以**說明正確，產品碼不改**，要改的是測試。

## 修正（lead 已寫好腳本，並預先核准）

1. 筆記照自動交接單的要求，寫在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-336-swe-20262715/docs/notes/swe/D-336.md` 檔尾，只追加，不改舊內容，**先不要 commit**（腳本會一起 commit）。教訓：改工具說明或提示文字前，先用 `rg` 找出所有檢查該文字的既有測試，並在開 PR 前跑過。
2. 用 Bash 執行 `bash /tmp/lead-336d/fix.sh`（timeout 600000）。它會改測試、編譯檢查、commit、併入 main、跑 `d225_`，再重推 PR #1053。
3. 最後一行要是 `TASKPR OPEN`。把最後 8 行貼到自己的交接單。
4. 腳本停下時（衝突、檢查失敗、`RESULT FAIL`），不要自己改，把輸出貼到交接單並通知 lead。

不要改其他檔案、不要另外寫 PR 說明、不要用 `git commit --amend`。

## 重驗：PR #1053 CI FAIL（run 52832004666）（head 050762def53d40536d5723b6d5afb4b85fc325a5）
**來源：** 任務分支 `D-336-swe-20262715` 的 PR #1053 CI FAIL（run 52832004666）（head 050762def53d40536d5723b6d5afb4b85fc325a5），PR https://github.com/wusung/oh-my-moda/pull/1053
**失敗項目**：CI FAIL（run 52832004666）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d225_bash_shell::ac13_the_description_names_bash_and_never_changes run=52832004666 base=52741213438

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-336` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
