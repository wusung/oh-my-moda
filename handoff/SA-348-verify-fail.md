**Task ID:** SA-348
**來源：** 任務分支 `SA-348-swe-20262564` 的 PR #937 review agent FAIL（head f972737b79bd4083ffd6724460226dd98db7ae68），PR https://github.com/wusung/oh-my-moda/pull/937
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-348｜實作缺陷｜PR 自身的測試斷言與實作不符，測試無法通過:`oh-my-moda/crates/oh-my-moda-agent/src/plugin/hooks/check/tests.rs:50-53` 與 `oh-my-moda/crates/oh-my-moda-cli/tests/it/sa348_validate_hooks.rs:124-126` 都以輸入 `{"hooks": {"Stop": []}}`（行內事件表）斷言錯誤須包含 `hooks.hooks`，但 `check.rs` 的 `table()` 對已知事件的空群組陣列不做任何檢查（零迴圈），該輸入不會產生任何錯誤，`plugin validate` 亦會以結束碼 0 通過；只有事件名本身為 `hooks` 才會產出 `hooks.hooks 不是 Claude Code 的事件名稱`（測試名稱「wrapper_inside_inline_table_is_unknown_event」亦指此意）。兩處斷言都會失敗，與合併單聲稱的 CI 全綠相衝；需先修正測試輸入（改用事件名 `hooks`）或調

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-348` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 裁決（2026-12-29）：上面的退回理由不成立，本輪只做下面 2 點

**退回理由是誤判，不要改 `check.rs`，也不要改兩處斷言的意思。**

- 兩個測試的輸入外面還有一層 `hooks`：`inline()` 與 `manifest()` 會把參數放進清單的 `hooks` 鍵，實際內容是 `{"hooks":{"hooks":{"Stop":[]}}}`。事件名稱就是 `hooks`，所以會回報 `hooks.hooks 不是 Claude Code 的事件名稱`。
- 同一個 head `f972737b7` 的 CI（run 52367229071，job 161974116791）：`wrapper_inside_inline_table_is_unknown_event` 與 `sa348_event_and_wrapper_rules` 都是 PASS。

**要改：**

1. 刪除 `crates/oh-my-moda-cli/tests/it/sa348_validate_hooks.rs` 的 `sa348_plugin_dir_still_warns_d201`。它在 CI 花 60.027 秒：沙盒的模型位址是 `http://127.0.0.1:1`，`ommd -p` 會一直重試到被 `timeout` 結束。同一件事已由 `d201_hook_events.rs` 的 `plugin_hooks_warn_once_and_do_not_run`（`--plugin-dir`，0.126 秒）檢查，不用補新測試。
2. 在上述兩個測試的輸入旁各加一行註解，寫明完整的清單內容是 `{"hooks":{"hooks":{"Stop":[]}}}`，避免再被誤讀。

改完 commit，GitHub 跑 `test oh-my-moda-cli sa348_` 與 `test oh-my-moda-agent --lib hooks::check`，都 QUICK PASS 後以 `task_pr.py open SA-348` 重推。PR 說明要寫：前次 review 的理由不成立（附上面兩點依據），以及刪除該測試的原因。

## 重驗：PR #948 CI FAIL（run 52404226042）（head e393da919f828894f38200b2a171e945553e5eae）
**來源：** 任務分支 `SA-348-swe-20262577` 的 PR #948 CI FAIL（run 52404226042）（head e393da919f828894f38200b2a171e945553e5eae），PR https://github.com/wusung/oh-my-moda/pull/948
**失敗項目**：CI FAIL（run 52404226042）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 sa134_plugin_install_git::https_and_ssh_install_with_json run=52404226042 base=52398438442

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-348` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 裁決（2026-12-29）：PR #948 只差一個既有測試沒更新，產品碼不用改

- **原因：** `plugin install --json` 依裁決 10 多輸出 `hooks` 欄位（實際結尾為 `"commandFailed":false,"hooks":{}}`），`crates/oh-my-moda-cli/tests/it/sa134_plugin_install_git.rs:113` 仍以整段字串比對舊的結尾 `"commandFailed":false}`。
- **修法：** 期待字串補上 `,"hooks":{}`，仍比對整段，不要改成只比對前半段。
- **一起檢查：** `rg -n 'commandPrinted|plugin install.*--json' oh-my-moda/crates/*/tests oh-my-moda/tests/acceptance`，其他整段比對處一併更新；驗收腳本只在 Reply 列出，不要修改。`docs/usage.md` 說明 `--json` 欄位處（約第 596、3910 行）若沒有 `hooks`，補一句並標「v0.12.0 起」。
- **測試：** 依序跑 `test oh-my-moda-cli sa134_`、`test oh-my-moda-cli d201_`、`test oh-my-moda-cli d177_`、`test oh-my-moda-cli plugin`，全部通過後以 `task_pr.py open SA-348` 更新 PR。同一分支一次只跑一組。
