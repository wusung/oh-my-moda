**Task ID:** D-119
**來源：** 任務分支 `D-119-swe-20262578` 的 PR #956 CI FAIL（run 52430110175）（head 2cb66f83b9253601b5fbdc8ad86127cb655714f9），PR https://github.com/wusung/oh-my-moda/pull/956
**失敗項目**：CI FAIL（run 52430110175）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 2 d044_project_rules::custom_settings_does_not_leak_auto_mode_rules_untrusted,d044_project_rules::user_settings_does_not_leak_auto_mode_rules_untrusted run=52430110175 base=52412022030

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-119` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #956 CI FAIL（run 52450382854）（head 41de5ea38778f013801455fb9bf745eaea009622）
**來源：** 任務分支 `D-119-swe-20262578` 的 PR #956 CI FAIL（run 52450382854）（head 41de5ea38778f013801455fb9bf745eaea009622），PR https://github.com/wusung/oh-my-moda/pull/956
**失敗項目**：CI FAIL（run 52450382854）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d226_sandbox_links::repeated_swaps_never_reach_another_session run=52450382854 base=52412022030

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-119` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 裁決：`d226` 失敗是測試缺陷，與 D-119 無關（2026-12-29）

**不改產品碼，也不改 D-119 的任何程式。** 核准在本分支順帶修這一個測試，因為需要新的 commit 才會重跑 CI。

**根因（讀碼判定，失敗紀錄沒有印出警告，未重現）：** 迴圈換連結期間，中間 4 個會話結束時也會還原連結（`restore.rs` 的 `set_aside`、`symlink`），可能撞上迴圈正在刪除或建立同一個檔而失敗。這時 `Registry::release` 依設計把登記留下，「由之後的 ommd 再試」；第一個會話結束時只移除自己的登記，所以登記檔仍在。PR #838 只處理了第一個會話的收尾，沒有涵蓋這條路徑。測試應在迴圈停止後再執行一個會話，才能要求登記檔已移除。

步驟（用 Bash 執行並貼真實輸出）：

1. 執行一次，應印出 `PATCH OK`，只改 `d226_sandbox_links.rs`（既有斷言都保留）：

```
python3 -I /tmp/lead-d119-d226.py /home/ubuntu/Workspace/oh-my-moda-wt/D-119-swe-20262578
git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-119-swe-20262578 status --short
```

2. `quick_test.py check oh-my-moda-cli` 為 `QUICK PASS` → commit（第一行 `D-119: d226 測試在迴圈停止後再執行一個會話`，結尾 `Co-Authored-By`）。
3. GitHub 跑 `quick_test.py test oh-my-moda-cli d226_`，通過後以 `task_pr.py open D-119` 重推；PR 說明加一句「順帶修正不穩定測試 d226 repeated_swaps，產品碼未改」。
