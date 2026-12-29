**Task ID:** SA-336
**來源：** lead 判讀 PR #958 的 CI（head 1d946734b1788bf08f1b16ba2b18f1202b657938）：`lint` 與 `windows-build` 失敗
**退回原因：** CI 失敗（2 項，都是小改）

**分類：** 實作缺陷

## 修正（worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-336-swe-20262585，沿用分支 SA-336-swe-20262585）

1. **先併 main：** `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-336-swe-20262585 merge main`。lead 試算沒有衝突。lint 只在合併後失敗，不併就看不到。
2. **lint：** 合併後 `oh-my-moda-config/src/settings/layer_merge.rs::merge_candidates` 為 102 行，上限 100。
   做法：在 `oh-my-moda-config/src/settings/layer_merge/sandbox.rs` 加一個函式，把下列三段連續的沙箱處理搬進去，順序不變：`strip_locked_project`（`sandbox_locked` 且為專案檔時）、`strip_policy_allowlist`、`strip_project_preset`。`merge_candidates` 只留一行呼叫。行為不得改變；三個步驟原有的註解（FR-073-09、SA-336、SA-340）一起搬。不要調高 `scripts/module-baseline.json`。
3. **windows-build：** `oh-my-moda-agent/src/tool/sandbox/unsupported.rs::prepare` 補第 4 個參數 `_: oh_my_moda_config::settings::PermissionMode`，與 `tool/sandbox.rs:213` 的呼叫一致。其他非 Linux 替身 lead 已檢查，都齊全。
4. **筆記：** `docs/notes/swe/SA-336.md` 加兩點：改 `#[cfg(target_os = "linux")]` 模組的函式簽名時要同時改 `unsupported.rs`；開 PR 前先併 main 再跑 module_lint。

## 驗證

- 在 worktree 根目錄跑 `python3 -I scripts/py/module_lint.py`，要是 OK。
- 在 GitHub 跑 config `--lib sandbox`、config `--lib layer_merge`、cli `sa336_`、cli `sa317_`，附 run 編號與通過數（0 項或 SKIPPED 不算）。
- 之後執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-336`。不用等 lead 審查合併 commit，lead 會在 PR 上核對。
- 重開後確認 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-336-merge-platform.md` 仍有 `**暫緩合併：**` 行；不要移除，由 lead 實測後處理。

### lead 審查：cb213851d、cd7ad427e（2026-12-29）

**通過，可以更新 PR #958。** 合併 commit 與自動合併結果相同，沒有夾帶改動；`strip_project_sandbox` 的順序與條件和原本一致；`unsupported.rs::prepare` 已補第 4 個參數。lead 重跑 module_lint OK 1242，與目前 main 沒有衝突。GitHub 結果：`sa336_` 13 passed、1 ignored（run 52436554507），`layer_merge` 82 passed（52436401918），`sandbox` 42 passed（52436229124）。

- 用 `task_pr.py open SA-336` 更新 PR。PR 紀錄中的 `**暫緩合併：**` 那一行**保留**，由 lead 用新的 CI 執行檔實測後移除。
- 開 PR 前結束自己的背景工作。

### lead 補充：還有第三項 CI 失敗（2026-12-29）

（head cd7ad427e79d08f4a4a4275ece52c10976902c0f）PR #958 在舊 head `1d946734b` 的 `build-test`：5991 項中 1 項失敗，新 head 沒有改到，會再失敗。

- **失敗：** `oh-my-moda-config::it d280_command_guard::no_direct_command_new_outside_exceptions`，`crates/oh-my-moda-agent/src/tool/sandbox/net/launcher.rs:65` 直接呼叫 `Command::new`。
- **修法：** 改用 `sensitive_command(program)`，緊接著 `.envs(std::env::vars_os())`，再設 proxy 變數。原因寫進註解：啟動程式的環境已由 ommd 在啟動 bwrap 前移除金鑰，留下的是設定明確給命令的值；`sensitive_command` 會再移除一次，所以要補回目前環境，行為才與沒有隔離網路時相同。**不要**把 `launcher.rs` 加進例外清單。
- **測試：** GitHub 跑 `oh-my-moda-config` 的 `d280_`、cli 的 `sa336_`。通過後 commit，再以 `task_pr.py open SA-336` 更新 PR，`**暫緩合併：**` 那一行保留。

### lead 審查：0f5b4d036（2026-12-29）

**通過。** `launcher.rs` 改用 `sensitive_command` 後補回目前環境，註解清楚，沒有增加例外。module_lint OK 1242。GitHub 的 `d280_`、`sa336_` 通過後就以 `task_pr.py open SA-336` 更新 PR #958，`**暫緩合併：**` 那一行保留。

## 重驗：PR #981 CI FAIL（run 52543539224）（head 8d50be3b882990fde43bfc75d1fcdbec8beb7623）
**來源：** 任務分支 `SA-336-swe-20262615` 的 PR #981 CI FAIL（run 52543539224）（head 8d50be3b882990fde43bfc75d1fcdbec8beb7623），PR https://github.com/wusung/oh-my-moda/pull/981
**失敗項目**：CI FAIL（run 52543539224）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 6 d292_subagent_mcp_test::subagent_offers_parent_mcp_tools,d292_subagent_mcp_test::subagent_type_whitelist_still_blocks_mcp_tools,d293_agent_depth_limit::recursive_agent_calls_stop_at_depth_limit,sa355_local_rules::sandbox_lock_drops_main_checkout_widening_rules,subagent_tool_exec_test::s

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-336` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 修正步驟：PR #981 的 6 項失敗（2026-12-29，head 8d50be3b8）

兩類原因，都不是不穩定測試：

1. agent 5 項（`d292_` 2 項、`d293_` 1 項、`subagent_tool_exec_test` 2 項）堆疊溢位。推測是 `block_gate.rs::invoke_fenced` 把整份套用後的 `Settings` 與巢狀 future 留在 async 狀態裡，子代理一層層疊上去。修法：模式計算移到同步函式，工具執行的 future 放到堆上。以下列測試確認。
2. config 1 項 `sa355_local_rules::sandbox_lock_drops_main_checkout_widening_rules`：預期過時。SA-336 已裁決規則保留給 WebFetch 工具、只是不進沙箱網域清單，測試改為斷言這一點，並在未鎖定的測試加對照。

逐步執行（worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-336-swe-20262615`，每步貼輸出）：

1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-336-swe-20262615 merge --no-edit main`（已預查沒有衝突）
2. Bash：`python3 -I /tmp/lead-336/fix_ci.py /home/ubuntu/Workspace/oh-my-moda-wt/SA-336-swe-20262615`，應印 `SA336-CI OK`。只執行一次；失敗就停下回報，不要手改。
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-336-swe-20262615 status --short`，應只有 `block_gate.rs` 與 `sa355_local_rules.rs`。`git add` 這兩個檔的明確路徑後 commit，訊息「SA-336: 工具執行的 future 放到堆上，更新沙箱鎖定測試的預期」。
4. 在 worktree 內用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> <過濾字>` 跑下列各組，每組都要 QUICK PASS 且不是 0 項：
   - `oh-my-moda-agent`：`d292_`、`d293_`、`subagent_tool_exec_test`
   - `oh-my-moda-config`：`sa355_`
   - `oh-my-moda-cli`：`sa336_`
5. 全部通過即**可以開 PR**：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-336`（更新 PR #981，沿用原說明）。仍有堆疊溢位就停下，貼輸出並通知 lead。

## 重驗：PR #981 review agent FAIL（head 8d50be3b882990fde43bfc75d1fcdbec8beb7623）
**來源：** 任務分支 `SA-336-swe-20262615` 的 PR #981 review agent FAIL（head 8d50be3b882990fde43bfc75d1fcdbec8beb7623），PR https://github.com/wusung/oh-my-moda/pull/981
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-336｜實作缺陷｜oh-my-moda-agent/src/tool/sandbox/judge.rs:85 `Judge::ask` 呼叫 `OnceCell::get_or_init(|| (self.send)(json!({"host": host, "port": port, "command": self.command})))`，閉包回傳 `BoxFuture<'static, Answer>`，但 `get_or_init` 要求 `FnOnce() -> Answer`；隨後又對 `Answer`（並非 `Future`）套用 `.await`。`cargo build -p oh-my-moda-agent` 無法編譯，SA-336 的所有測試無法建置與執行。輸入/狀態:執行 `cargo build -p oh-my-moda-agent`；錯誤結果:`judge.rs:85` 型別錯誤（期望 `Answer`，實得 `BoxFuture<'static, Answer>`；`.await` 對非 Future 型別）。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-336` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 裁決：review 對 `judge.rs:85` 的退回不成立（2026-12-29）

review 說 `OnceCell::get_or_init` 的型別不符、無法編譯。程式用的是 `tokio::sync::OnceCell`，它的 `get_or_init` 是 async，接受回傳 future 的閉包，後面的 `.await` 正確。同一個 head 的 CI（run 52543539224）已編譯並執行 6589 項測試，其中只有 6 項失敗，與此無關。

**不要改 `judge.rs`。** 只做上方「lead 修正步驟：PR #981 的 6 項失敗」的 5 個步驟。

### lead 補充：步驟 4 的正確指令（2026-12-29）

`d292_`、`d293_`、`subagent_tool_exec_test` 都是整合測試的模組名稱，在 `it` target，**不可加 `--lib`**（加了會是 0 項）。不用再找檔案，直接在 worktree 依序執行：

1. `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-agent d292_`
2. `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-agent d293_`
3. `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-agent subagent_tool_exec_test`
4. `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-config sa355_`
5. `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa336_`

每一組都有通過數且不是 0 項，就照步驟 5 更新 PR。

## 重驗：PR #981 review agent FAIL（head 86755483b4ab5dd0372eb099e57443ab12ebf3c7）
**來源：** 任務分支 `SA-336-swe-20262615` 的 PR #981 review agent FAIL（head 86755483b4ab5dd0372eb099e57443ab12ebf3c7），PR https://github.com/wusung/oh-my-moda/pull/981
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-336｜實作缺陷｜`oh-my-moda/crates/oh-my-moda-agent/src/tool/sandbox/net/rules.rs` 的新 `decide` 函式移除了 `rules.strict` 的拒絕分支（舊 code 有 `if rules.strict { return Verdict::Deny(Reason::Strict); }`，新 code 僅在 `check_loopback_after_allow` 用 strict 做回送寬鬆判斷）。輸入:`strictAllowlist: true` + `bypassPermissions` 模式 + 未列入主機 → 預期 `Verdict::Deny(Reason::Strict)`（符合 FR-073-03 第 3 項「strictAllowlist → 拒絕，不詢問」、既有測試 `strict_beats_bypass_for_unlisted_host`，以及本 PR 自己更新的 usage.md「`auto` 與 `bypassPermissions` 模式也不會放寬」），實際回 `Ver

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-336` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 裁決：review 對 `strictAllowlist` 的退回不成立（2026-12-30）

review 說 `rules.rs` 的 `decide` 移除了 `strict` 的拒絕分支。實際上 `if rules.strict { return Verdict::Deny(Reason::Strict); }` 仍在，位於放行 `bypassPermissions` 之前；測試 `strict_beats_bypass_for_unlisted_host` 也在，CI run 52554044145 全部通過。

**不要改任何程式，也不用寫筆記。** 只做這一步：用 Bash 工具、`run_in_background=true` 執行一次 `bash /tmp/lead-336/rv/finish.sh`。它會併入 main、檢查、跑兩組測試並重推 PR #981。完成後讀輸出，最後一行須是 `TASKPR OPEN #981 …`，貼實際輸出後結束。中途停下就貼完整輸出並通知 lead，不手改、不重跑。

## 重驗：PR #981 CI FAIL（run 52564860662）（head 775b8fd4bea8106d85dd185563b4ae00df5a6ef7）
**來源：** 任務分支 `SA-336-swe-20262615` 的 PR #981 CI FAIL（run 52564860662）（head 775b8fd4bea8106d85dd185563b4ae00df5a6ef7），PR https://github.com/wusung/oh-my-moda/pull/981
**失敗項目**：CI FAIL（run 52564860662）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d207_mcp_server_type::n4_approval_shows_what_will_run run=52564860662 base=52538213710

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-336` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 裁決：CI 的 d207 失敗是測試的時間競態，產品程式不改（2026-12-30）

- 失敗只有 `d207_mcp_server_type::n4_approval_shows_what_will_run`（run 52564860662）。互動模式在背景啟動 MCP 伺服器，測試看到提示字元就檢查是否已啟動，所以偶爾太早。review 對同一個 head 判 PASS。
- 本節取代本輪的 Steps 2～4。測試修正、筆記、PR 說明都已備好，不要手改任何檔。
- 只做這一步：用 Bash 工具、`run_in_background=true` 執行一次 `bash /tmp/lead-336/d207/finish.sh`。它會套用修正、commit、在 GitHub 跑三次 `d207_`，再重推 PR #981。
- 完成後讀輸出，最後一行須是 `TASKPR OPEN #981 …`，貼實際輸出後結束。中途停下就貼完整輸出並通知 lead，不手改、不重跑。
