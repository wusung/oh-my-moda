**Task ID:** SA-348
**來源：** 任務分支 `SA-348-swe-20262564` 的 PR #937 review agent FAIL（head f972737b79bd4083ffd6724460226dd98db7ae68），PR https://github.com/wusung/oh-my-moda/pull/937
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-348｜實作缺陷｜PR 自身的測試斷言與實作不符，測試無法通過:`oh-my-moda/crates/oh-my-moda-agent/src/plugin/hooks/check/tests.rs:50-53` 與 `oh-my-moda/crates/oh-my-moda-cli/tests/it/sa348_validate_hooks.rs:124-126` 都以輸入 `{"hooks": {"Stop": []}}`（行內事件表）斷言錯誤須包含 `hooks.hooks`，但 `check.rs` 的 `table()` 對已知事件的空群組陣列不做任何檢查（零迴圈），該輸入不會產生任何錯誤，`plugin validate` 亦會以結束碼 0 通過；只有事件名本身為 `hooks` 才會產出 `hooks.hooks 不是 Claude Code 的事件名稱`（測試名稱「wrapper_inside_inline_table_is_unknown_event」亦指此意）。兩處斷言都會失敗，與合併單聲稱的 CI 全綠相衝；需先修正測試輸入（改用事件名 `hooks`）或調

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-348` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
