**Task ID:** SA-355
**來源：** 推進器（pr_pump.py scan）：分支 `SA-355-swe-20262580` 的 PR #953 與 main 衝突（head b024f4514464fb7b2e264a73dce235f9a4bafc7e），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262580 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262580 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262580 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-355` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

### lead 補充：衝突之外，完整 CI 還有 2 項失敗要一起修

PR #953（head `b024f4514`，run 52424340758）：5792 項中 5790 通過、2 項失敗。兩項都是本分支的產品問題，不是衝突造成，也不是偶發失敗。以下路徑相對於 `oh-my-moda/crates/`。

**0. 衝突：** 只有 `oh-my-moda-cli/tests/it/main.rs`。兩邊各加一行，都要保留，依字母序：`mod sa355_session_rules;` 在 `mod sa359_mcp_health;` 之前。

**1. `d280_command_guard::no_direct_command_new_outside_exceptions`**
- 原因：`oh-my-moda-config/src/local_rules/ignore.rs:24`、`:44` 直接用 `Command::new("git")`，會把金鑰環境變數傳給 git。
- 修法：兩處改用 `crate::env` 的 `sensitive_command("git")`（定義在 `env/subprocess.rs`）。不可把這個檔加進測試的例外清單。
- 連帶：`sensitive_command` 會把設定檔 `env` 的 `HOME` 交給 git，而 `default_ignore_path()` 用的是 `dirs::home_dir()`，兩者可能指向不同的家目錄。`default_ignore_path()` 改為優先採用 `crate::settings_env::settings_home()`，沒有時才用 `dirs::home_dir()`，並補一個單元測試；全域狀態不好測時，把選擇邏輯抽成純函式。

**2. `d174_safe_mode_policy::project_allow_depends_on_trust`**
- 現象：`proj/.claude/settings.local.json` 內容為 `{"allowedTools":["Bash(touch *)"]}` 時，未受信任的提示「Ignoring 1 permissions.allow entry from …」消失。命令仍然沒有執行，所以沒有放寬權限；但使用者看不到規則被忽略，而 `workspace_trust.rs:109` 也以同一個結果決定要不要顯示信任詢問。
- 原因：`settings/local_main.rs::is_main_local` 只比對路徑。在 repo 根目錄或非 repo 目錄啟動時，`project_allow::find` 傳入的絕對路徑正好等於 `settings_path(folder)`，於是 cwd 自己的 local 檔被當成「主 checkout 的檔案」，經 `reduce` 只留下 `permissions`，頂層的 `allowedTools` 被丟掉。
- 修法：`is_main_local` 加上條件 `!is_cwd_local_file(path, dir)`。cwd 自己的 local 檔永遠不縮減；`with_main_local` 已用同一個條件，兩處會一致。
- 檢查另外三個呼叫點（`broken_files.rs`、`inspect.rs`、`layer_merge.rs`）結果正確。
- 測試：在 `local_main` 的單元測試加入：(a) cwd 是 repo 根目錄、絕對路徑 → 不是 main local；(b) cwd 是子目錄或 worktree → 是 main local；(c) `project_allow::find` 對 cwd 的 local 檔會計入頂層 `allowedTools`。不可修改 `d174_safe_mode_policy.rs`。

**驗證：**
- worktree 根目錄 `python3 -I scripts/py/module_lint.py`。
- 逐組在 GitHub 跑 `quick_test.py test`：`oh-my-moda-config d280_`、`oh-my-moda-config --lib local_`、`oh-my-moda-cli d174_`、`oh-my-moda-cli sa355_`。0 項不算通過，run 編號與通過項數寫進下方。
- commit 訊息含 `SA-355`，結尾 `Co-Authored-By: Claude Haiku 5.5 <noreply@anthropic.com>`；併入 main 與修正分成兩個 commit。
- 通知 lead 審查，**審過才重推**；重推後 PR 說明更新測試 run 編號。

### lead 審查 `88e853686`：通過（2026-12-29）

- `ignore.rs` 兩處 git 子行程改用 `sensitive_command`；`pick_home` 讓預設忽略檔路徑與 git 子行程的 `HOME` 一致。
- `is_main_local` 排除 cwd 自己的 local 檔；worktree、子目錄兩個對照測試仍判定為主 checkout 檔。
- lead 實跑 `python3 -I scripts/py/module_lint.py`：`MODULE-LINT OK 1225`；工作樹乾淨。
- 重推條件：下列 4 組在 GitHub Actions 對 `88e853686` 全過，且實際執行數不是 0：`oh-my-moda-config d280_`、`oh-my-moda-config --lib local_`、`oh-my-moda-cli d174_`、`oh-my-moda-cli sa355_`。
- 4 組全過即可自行執行 `task_pr.py open SA-355` 重推，不必再等 lead；PR 說明更新 head 與 run 編號，並在本檔 Reply 貼各組 run 編號與通過數。任一組失敗就先回報，不重推。

## 重驗：PR #953 與 main 衝突（head 88e853686e0b1f43a6cb167001b721fc24ab3172）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-355-swe-20262580` 的 PR #953 與 main 衝突（head 88e853686e0b1f43a6cb167001b721fc24ab3172），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262580 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262580 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262580 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-355` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

### lead 補充：這次只剩合併衝突（2026-12-29）

head `88e853686` 的完整 CI 全過（5827 passed，`sa355_` 39、`d174_` 24、`d280_` 2），程式碼已審完。上面的 d280、d174 兩項已修好，不要再改。接手者只做：

1. 在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262580` 執行 `git merge main`。SA-353（`708e7d57b`）合入後，衝突只有 `oh-my-moda-cli/tests/it/main.rs`：兩邊的 `mod` 行都保留，依字母序。
2. **若 D-313 已合入 main**，`oh-my-moda-agent` 的 `tool/agent.rs`、`agent.rs` 可能也有衝突，兩邊的功能都要留：
   - `agent/loop_setup.rs::new_loop` 同時有 `session_rules`（本單）與 `self.sync_parent_plan_mode()`（D-313），原有的 `tool_filter`、`set_plugin_hooks`、`is_subagent` 不可少。
   - 建立子代理時同時套用 `session_rules`（本單）與 `parent_plan_mode`、`strip_plan_mode_tools`（D-313）；`build_exec_agent` 也一樣。
   - `docs/notes/swe/SA-355.md` 中「子代理仍使用自己的 plan_mode」已不成立，改為「子代理與主會話共用 plan_mode（D-313）」。
3. worktree 根目錄跑 module_lint；GitHub 跑 `oh-my-moda-cli sa355_`；含第 2 點時加跑 `oh-my-moda-cli d313_`、`oh-my-moda-agent --lib plan_mode`。
4. 只有 `main.rs` 衝突時，測試通過即可自行重推；含第 2 點時先通知 lead 審合併 commit，審過才重推。

## 重驗：PR #975 review agent FAIL（head f0e19b9c51803fb6a3bc7622c6e557be964a030d）
**來源：** 任務分支 `SA-355-swe-20262610` 的 PR #975 review agent FAIL（head f0e19b9c51803fb6a3bc7622c6e557be964a030d），PR https://github.com/wusung/oh-my-moda/pull/975
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-355｜實作缺陷｜PR.part-00.diff `oh-my-moda-agent/src/loop_/pre_tool_hook.rs` `answer_hook_ask` hunk:`ask_in_terminal` 已改為傳回 `(bool, Option<String>)`（同批 `prompt_answer.rs`），但 hunk 接著以 `guard.record(tool_name, tool_args, &denied_msg)` 引用未定義變數 `denied_msg`，且函式結尾缺少回傳語句（原 `Ok(PromptAnswer::Deny(...))` 被取代未補回），不符 `-> Result<PromptAnswer, anyhow::Error>`；套用此 diff 後 `cargo build` 編譯失敗，無法產出 ommd。
> SA-355｜實作缺陷｜PR.part-01.diff `oh-my-moda-ui/src/stdin_gate/tests/terminal/approval_menu.rs` `answers_only_after_the_cursor`:`ask_menu(&menu, || Ok(()), &|_| Ok(()))` 的 `&|_| Ok(())` 傳回 `Result<(), ()>`，不符合 `RuleCheck = dyn Fn(&str) -> Result<(), String>`；型別不符，`cargo build` 編譯失敗。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-355` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 裁決：#975 的 review 退回不成立，不要改程式（2026-12-29）

head `f0e19b9c5`，lead 已核對原始碼：

1. `pre_tool_hook.rs` 的 `answer_hook_ask` 沒有 `denied_msg`；結尾是 `Ok(PromptAnswer::Deny(with_said(message, said)))`。review 引用的是 diff 中被刪除的行。
2. `approval_menu.rs` 的 `&|_| Ok(())` 會依 `RuleCheck` 推導為 `Result<(), String>`，型別相符。
3. 同一 head 的 CI（run 52502035300）`build-test`、`lint`、`windows-build` 全部成功，「編譯失敗」與事實不符。

接手者只做以下步驟，**不改任何 `.rs`**：

1. 用 Edit 修改 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262610/docs/notes/swe/SA-355.md`：檔尾追加 `## 2026-12-29 swe-20262621`，寫明「B3（修改規則、附加說明）已完成，前文的『未做：B3』已過時；#975 的 review 退回經 lead 核對不成立，程式未改」。
2. commit `SA-355: 更新筆記`，`git status --short` 須是空的。
3. 用 Bash 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262610 merge --no-edit main`。有衝突就停下，把檔名貼給 lead。
4. 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262610/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262610`，須為 `MODULE-LINT OK`。
5. 在該 worktree 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-355`（不帶 `--body-file`，沿用原說明），看到 `TASKPR OPEN` 就結束。不用另跑 quick_test，完整測試由 PR CI 執行。
