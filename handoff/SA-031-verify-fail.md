**Task ID:** SA-031
**來源：** 任務分支 `SA-031-swe-20262668` 的 PR #1018 CI FAIL（run 52631823868）（head 8b865e2ed53d75ea49912bbb7fc21eff11e2e58d），PR https://github.com/wusung/oh-my-moda/pull/1018
**失敗項目**：CI FAIL（run 52631823868）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d114_dialog::ac20_argument_errors_come_first run=52631823868 base=52612478985

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-031` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 裁決（2026-12-30，取代建議修正點）

- 失敗的是 `d114_dialog::ac20_argument_errors_come_first`：舊斷言要求互動模式的 `--output-format stream-json` 報錯，但 SA-031 依 REQ-031 讓互動模式忽略這個旗標。產品行為正確，要更新的是測試。同次 CI 其餘 6913 項通過。
- 修正已由 lead 寫好，不要自己改碼，也不要還原產品行為。

1. 用 Bash tool、`run_in_background=true` 執行一次：`bash /tmp/lead-031/run3.sh`。它在 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-20262668` 套用測試修正、commit、併入 main、檢查，以 `quick_test.py` 跑 `d114_`、`sa031_`、`sa012_`，全過後自動以 `task_pr.py open` 更新 PR #1018。
2. 等背景工作結束再讀輸出。最後一行是 `SA031-R3 DONE` 才算完成；若是 `STOP` 或 `HAS FAILURES`，貼完整輸出到本單並通知 lead，停下。
3. 完成後在本單追加 `### 修正結果` 並貼真實輸出。腳本已更新 PR，不要另外執行 `task_pr.py`，也不要改寫 PR 說明。
