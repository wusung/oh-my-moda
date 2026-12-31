**Task ID:** SA-347
**來源：** 任務分支 `SA-347-swe-20262614` 的 PR #974 CI FAIL（run 52497414827）（head 3322be4cdee1e4c73c51a5a424bf942f229f9d1d），PR https://github.com/wusung/oh-my-moda/pull/974
**失敗項目**：CI FAIL（run 52497414827）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d151_mcp_env_expand::ac299_14_writes_keep_the_original_text run=52497414827 base=52440096640

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-347` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #980 CI FAIL（run 52537113462）（head c52f48c0c4c659d6be2c4dce3ad8ad70754ce5e7）
**來源：** 任務分支 `SA-347-swe-20262622` 的 PR #980 CI FAIL（run 52537113462）（head c52f48c0c4c659d6be2c4dce3ad8ad70754ce5e7），PR https://github.com/wusung/oh-my-moda/pull/980
**失敗項目**：CI FAIL（run 52537113462）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d184_approval_prompt::ac14_classifier_failure_shows_every_parameter run=52537113462 base=52510944921

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-347` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 裁決：修正已備好，照做即可，不用重新分析

PR #980 的失敗是既有測試的缺陷（測試沙盒提早刪除），不是 SA-347 的產品碼問題。前置 PR #973 已合入 main（`486849d35`）。

步驟在 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-347-swe-20262622.md` 最後一節「lead 裁決：PR #980 的 CI 失敗是既有測試的缺陷」的第 1～5 點，**現在可以執行**：併入 main → 套用 `/tmp/lead-347/fix_sb.py` → commit → 跑 `d184_`、`sa347_` → `task_pr.py open SA-347` 更新 PR #980。沿用 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262622`，不改產品碼、不改斷言。

## 重驗：PR #1059 lead 審查退回（head bd50e722e91239fc0c19a5f2b8448a6c79d1a1e1）
**來源：** 任務分支 `SA-347-swe-20262723` 的 PR #1059，https://github.com/wusung/oh-my-moda/pull/1059
**失敗項目**：cli `sa347_` 3 項失敗（run 52873894640）：`sa347_subagent_compact::{t3_…, t4_…, t5_…}`；第 2 個 commit 未做。

**分類：** 實作缺陷

### lead 裁決：只改測試，再做第 2 個 commit（取代自動產生的步驟）

產品碼 `83c4396fa` 已審查通過，**不要改**。失敗的 3 項都是測試寫錯：子代理第一次請求就超限時沒有內容可以壓縮；摘要失敗時子代理本來就以錯誤結束；`/clear` 出現在工具說明，不在工具結果。

沿用分支 `SA-347-swe-20262723` 與 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262723`。PR #1059 已暫緩合併，不用另開 PR，也不要自己重推。

1. 用 Read 讀 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262723/docs/notes/swe/SA-347.md`（只讀，不改），證據：最後一節標題。
2. 用 Bash 執行 `python3 -I /tmp/lead-347e/fix_tests.py /home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262723/oh-my-moda/crates/oh-my-moda-cli/tests/it/sa347_subagent_compact.rs`，再 `git diff --stat`。證據：只有這一個檔有改動。出現 `AssertionError` 就停下通知 lead。
3. commit（訊息含 `SA-347`），證據：`git show --stat HEAD`。
4. 在 worktree 的 `oh-my-moda/` 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa347_`。要 0 failed；貼 run 編號與 `test result` 那一行。有失敗就貼 `panicked at` 之後 10 行並停下通知 lead，不要改斷言。
5. 通過後直接做**第 2 個 commit**，內容在 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-347-swe-20262723.md` 的「第 2 個 commit：寫入檔案與清理」一節（第 9～19 點）。先寫 commit 前的檢查：`quick_test.py check oh-my-moda-agent`、`check oh-my-moda-cli`、`python3 -I scripts/py/module_lint.py` 都通過才 commit。
6. 第 2 個 commit 的測試（依序，一次一組）：agent `--lib`、cli `sa347_`、cli `sa344_`。
7. 全過後把 commit hash 與每組 run 編號寫在新交接單的 Reply，停下等 lead 審查；審查通過後 lead 會給重推的指令。
