**Task ID:** SA-359
**來源：** 任務分支 `SA-359-swe-20262581` 的 PR #951 CI FAIL（run 52415558550）（head 1319ad76b97394381026b868a21f779eb664cdfb），PR https://github.com/wusung/oh-my-moda/pull/951
**失敗項目**：CI FAIL（run 52415558550）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 2 oh_my_moda_config::permission::protected::tests::real_shell::certain_values_match_the_real_shell,sa047_remote_control_reply::message_reply_reaches_the_client run=52415558550 base=52404342806

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-359` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 判定（2026-12-29，讀 CI log 與測試碼）：兩項都是既有測試偶發失敗，不是 SA-359 的缺陷

完整 CI 共 5633 項，只有這 2 項失敗，都沒有經過 SA-359 改動的程式。重跑多半會過，但其他 PR 之後還會遇到，所以在本 PR 一併修好。**只改這兩個測試檔，不改產品碼，獨立一個 commit。**

1. **`oh-my-moda-cli/tests/it/sa047_remote_control_reply.rs` 的 `Fixture::start`（127 行）：** 先綁定埠 0 取得空埠、放掉，再讓伺服器綁同一個埠；中間被別的測試搶走。log：`Failed to bind to 127.0.0.1:35075: Address already in use`，等待迴圈還連到了別人的監聽，所以沒有發現。
   - 修法：改用這個測試專屬的迴路位址，例如由行程 ID 加上行程內計數器算出 `127.<a>.<b>.<c>`（避開 `127.0.0.x`，最後一段 1～254），在該位址取空埠。其他測試只用 `127.0.0.1`，不會搶到。
   - 等待迴圈每次先檢查伺服器行程是否已結束（`try_wait`）；已結束就立刻 panic 並印出 `server.err`，不可連到別的行程就當成啟動成功。
2. **`oh-my-moda-config/src/permission/protected/tests/real_shell.rs:209`：** 暫存目錄的隨機後綴剛好含 `rm`，而 `sudo` 的完整路徑會寫進命令，所以 `!c.contains("rm")` 失敗。
   - 修法：檢查前先把命令中的 `sudo` 路徑去掉（`c.replace(sudo 路徑, "")`）。保留這個安全檢查，不可刪除或放寬。

**驗證：** `check` 與 module_lint；GitHub 跑 `oh-my-moda-cli sa047_`、`oh-my-moda-config --lib real_shell`。通過後 `task_pr.py open SA-359`，PR 說明加一段「順帶修正兩個偶發失敗的測試」並寫明原因。SA-359 原本的四組測試不用重跑。

**分類：** 測試不穩定（非產品缺陷）

### lead 審查 `c3619e33e`（2026-12-29）：通過

只動兩個測試檔，module_lint OK 1185。專屬迴路位址不會落在 `127.0.0.x`；伺服器行程結束時會立刻失敗；`rm` 檢查只去掉 `sudo` 路徑，沒有放寬。`sa047_`、`real_shell` 在此 head 通過後直接 `task_pr.py open SA-359`，不用再等審查，也不要再合併 main，除非 PR 目前的 head 顯示衝突。

### lead 判定（2026-12-29，head `c3619e33e`，run 52418235665）：又一項既有測試偶發失敗

5686 項中只有 `sa104_background_flow::the_supervisor_registers_its_working_directory` 失敗（`timed out waiting`），與 SA-359 無關。D-301 已修正產品的登記競爭，這次依讀碼判斷是**測試本身的競爭**：

- `start_detached` 結尾等「紀錄出現，且 pid **仍存活**」。
- 第 213 行用 `Env::echo()`，背景行程回覆後立刻結束；若在兩次檢查（間隔 100 ms）之間就結束，永遠等不到存活，30 秒後逾時。失敗耗時 30.166 秒、平時約 0.2 秒，與此相符。log 沒有指出是哪一個等待，所以仍是推論。

**修法（只改 `oh-my-moda-cli/tests/it/sa104_background_flow.rs`，獨立一個 commit）：**

1. 把 `start_detached` 拆開：啟動並等 `--bg` 返回的部分抽成一個函式；`start_detached` 保留「等存活」，給 `Env::hanging()` 用。
2. 第 213 行改用不等存活的函式，接著照舊等 `status == "exited"`。
3. `wait_for` 加 `#[track_caller]`，之後逾時會指出是哪一行。
4. 不可延長逾時，也不可刪除斷言。

**驗證：** `quick_test.py check`、worktree 根目錄 `python3 -I scripts/py/module_lint.py`、GitHub 跑 `oh-my-moda-cli sa104_`。通過後直接 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-359` 更新 PR，說明補一句這項修正；不用等審查。PR 顯示衝突時才合併 main。

**分類：** 測試不穩定（非產品缺陷）

### lead 審查 `23cd0564c`（2026-12-29）：通過

只改 `sa104_background_flow.rs`；`Env::hanging()` 的測試仍等存活，斷言沒有減少；module_lint OK 1185。等完整 CI 與 review。
