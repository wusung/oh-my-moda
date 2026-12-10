**Task ID:** SA-200
**日期:** 2026-12-09
**分類：** 實作缺陷
- **失敗：** 驗收條件 AC-200-08 不符（cargo test --workspace 失敗）
- **真實輸出：**
```
test d018_backspace_edits_line ... FAILED
test d018_pretyped_input_not_double_echoed ... FAILED

failures:
---- d018_backspace_edits_line stdout ----

thread 'd018_backspace_edits_line' (332329) panicked at crates/oh-my-moda-cli/tests/d018_input_echo.rs:337:5:
prompt never appeared; output: ""
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- d018_pretyped_input_not_double_echoed stdout ----

thread 'd018_pretyped_input_not_double_echoed' (332332) panicked at crates/oh-my-moda-cli/tests/d018_input_echo.rs:294:17:
ommd did not exit within 20s; output so far: "2+3=?\n/exit\n"


failures:
    d018_backspace_edits_line
    d018_pretyped_input_not_double_echoed

test result: FAILED. 2 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 20.01s

error: test failed, to rerun pass `-p oh-my-moda-cli --test d018_input_echo`
```
- **建議修正點：** 檢查最近的變更是否影響了 input echo 行為，特別是與端末狀態復原或縮排處理相關的程式碼。
## 重驗：PR #33 CI FAIL（run 48417923162）（head 415cb97d2f74242ce154ce594338061da70c312c）
**來源：** 任務分支 `SA-200-swe-20261213` 的 PR #33 CI FAIL（run 48417923162）（head 415cb97d2f74242ce154ce594338061da70c312c），PR https://github.com/wusung/oh-my-moda/pull/33
**失敗項目**：CI FAIL（run 48417923162）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 48417923162 build cargo build 失敗

**建議修正點**：在原分支修正、cargo check、commit，再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-200` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #35 CI FAIL（run 48423378147）（head bf882ab76f0b7f30b032eb522e568c69c01d8e48）
**來源：** 任務分支 `SA-200-swe-20261213` 的 PR #35 CI FAIL（run 48423378147）（head bf882ab76f0b7f30b032eb522e568c69c01d8e48），PR https://github.com/wusung/oh-my-moda/pull/35
**失敗項目**：CI FAIL（run 48423378147）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 48423378147 build cargo build 失敗

**建議修正點**：在原分支修正、cargo check、commit，再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-200` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #35 CI FAIL（run 48435611964）（head 4b7a95b259aba974fa18686205d6724e2670a792）
**來源：** 任務分支 `SA-200-swe-20261213` 的 PR #35 CI FAIL（run 48435611964）（head 4b7a95b259aba974fa18686205d6724e2670a792），PR https://github.com/wusung/oh-my-moda/pull/35
**失敗項目**：CI FAIL（run 48435611964）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 48435611964 build cargo build 失敗

**建議修正點**：在原分支修正、cargo check、commit，再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-200` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #35 CI FAIL（run 48437100173）（head 68b1f9330aa061262c80884f4aac08a2d2f12918）
**來源：** 任務分支 `SA-200-swe-20261213` 的 PR #35 CI FAIL（run 48437100173）（head 68b1f9330aa061262c80884f4aac08a2d2f12918），PR https://github.com/wusung/oh-my-moda/pull/35
**失敗項目**：CI FAIL（run 48437100173）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 48437100173 build cargo build 失敗

**建議修正點**：在原分支修正、cargo check、commit，再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-200` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
