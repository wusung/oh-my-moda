**Task ID:** SA-035
**來源：** 任務分支 `SA-035-swe-20262539` 的 PR #924 review agent FAIL（head 8613f94c6b0bde50fcfa3881226c7588ce118311），PR https://github.com/wusung/oh-my-moda/pull/924
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-035｜實作缺陷｜`--agents-file` 使用時未印 deprecation（違反 REQ-035 OQ-1 PM 裁決與本單 docs/usage.md「使用時 stderr 印一次 deprecation」，亦導致本單自測 `ac035_flag_agents_file_deprecated` 無法通過）。六處呼叫點（agent_prompt.rs:32、default.rs:385、session/mod.rs:35、subagent/mod.rs:19、subagent/create.rs:6、interactive.rs:249）僅在 `AgentsLoad::Deprecated` 印 `DEPRECATION_NOTICE`；`--agents-file` 指向含有效 JSON 物件的檔案時回 `Loaded`，直接登記，stderr 靜默。重現:`ommd -p go --agents-file --agents ./agents.json`（agents.json 為 `{"reviewer":{"description":"d","prompt":"p
> SA-035｜實作缺陷｜`subagent create` 路徑不略過 `--safe-mode`（違反 FR-035-01／AC-035-19:safe mode 應整個忽略 `--agents`、不驗證、exit 0）。`create::run` 無 `safe_mode` 參數與守衛，subagent/mod.rs:25 呼叫 `create::run(agent_type, isolation, agents, agents_file, &agent)` 未傳入 `args.safe_mode`。重現:`ommd --safe-mode subagent create x --agents '{bad'` → exit 1（`Error: Invalid --agents configuration:\ninvalid JSON: …`），預期 exit 0、不送模型請求。文件:oh-my-moda/crates/oh-my-moda-cli/src/commands/subagent/create.rs，subagent/mod.rs:25。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-035` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #924 CI FAIL（run 52274560474）（head 48b750bec0e8af51e48e2dfadef5ceb0ca5ae4f2）
**來源：** 任務分支 `SA-035-swe-20262539` 的 PR #924 CI FAIL（run 52274560474）（head 48b750bec0e8af51e48e2dfadef5ceb0ca5ae4f2），PR https://github.com/wusung/oh-my-moda/pull/924
**失敗項目**：CI FAIL（run 52274560474）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 5 sa035_agents::ac035_07_old_format_deprecated,sa035_agents::ac035_18_interactive_file_rejected,sa035_agents::ac035_19_safe_mode_ignores_agents,sa035_agents::ac035_flag_agents_file_deprecated,sa217_agent_prompt::broken_agents_payload_still_fails run=52274560474 base=52224373692

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-035` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### coordinator 補充（2026-12-28 18:42，取自 CI run 52274560474 的 build-test log；5087 個測試失敗 5 個）
- `sa035_agents::ac035_07_old_format_deprecated`、`ac035_flag_agents_file_deprecated`（`sa035_agents.rs:92`）：stdout 找不到 init 事件。該處訊息是 `{stdout}` 原樣印出（沒有代入），先改成印出實際 stdout／stderr 再查。
- `sa035_agents::ac035_18_interactive_file_rejected`（`:340`）：先遇到「this folder is not trusted」就結束，還沒走到 `--agents-file` 檢查。確認是測試缺 `--trust-workspace`，或參數檢查應早於信任檢查（以 REQ 為準）。
- `sa035_agents::ac035_19_safe_mode_ignores_agents`（`:164`）：init 的 agents 清單與預期不同。
- `sa217_agent_prompt::broken_agents_payload_still_fails`（`sa217_agent_prompt.rs:180`）：錯誤訊息改成 `Invalid --agents configuration: invalid JSON: …`，與既有測試的預期不同。

先只跑這兩個模組（`cargo test -p oh-my-moda-cli --test it sa035_agents` 與 `sa217_agent_prompt`），全套交給 CI。

## 重驗：PR #949 CI FAIL（run 52409733449）（head 2e5090fba41948471e0ab1f90c1a00ef1ff533c3）
**來源：** 任務分支 `SA-035-swe-20262556` 的 PR #949，build-test 失敗 5 項；review 為 PASS。由 lead 讀 log 與程式碼後填寫。
**失敗項目：** `d124_clear_new_session::clear_starts_new_conversation`、`d124_clear_new_session::reset_and_new_are_aliases`、`d124_clear_state::clear_with_name_labels_the_previous_conversation`、`session_id::ac_042_01_existing_session_is_loaded`、`session_no_persistence::ac_042_02_previous_session_cannot_be_resumed`

**原因（同一個產品缺陷）：** `oh-my-moda-cli/src/session_agent.rs::apply_cli_session_agent` 為了讀會話紀錄中的代理，呼叫 `store.load_existing(&id)`。這個函式不是唯讀：它會把 `runs` 加 1、更新 `last_used_unix` 並寫回檔案（`cli_session_store.rs:143`）。啟動流程本來就累計一次，所以每次啟動多算一次：`session_id` 期望 2、實得 4；新會話期望 1、實得 2。

**修正（改產品碼，不改這 5 個測試）：**
1. 改用不寫檔的讀取。`SessionStore` 已有唯讀方法就用它；沒有就加一個只讀取並解析紀錄的方法，註解寫明不更新 `runs`。解析失敗時的行為與現在相同（視為沒有存留代理）。
2. **第二個呼叫點：** `interactive/session_switch.rs:131` 在 `/clear` 時以 `load_existing(&old)` 讀舊會話的代理，使舊會話的 `runs` 又加 1；`d124_` 三項失敗就是這裡（`runs` 由 2 變 3）。同樣改為唯讀讀取。同檔 187 行是切換到既有會話，本來就要累計，不改。
3. 加測試：會話存有代理，以 `--session-id`／`--resume` 啟動一次 → `runs` 只加 1，且代理仍沿用（對照：確實讀到代理）。

**驗證：** `check`、module_lint 後，在 GitHub 逐組跑 `oh-my-moda-cli` 的 `d124_`、`session_`、`fork_session`、`sa035_`，以及 `oh-my-moda-agent --lib session`。全部通過後 `task_pr.py open SA-035` 更新 PR #949，並通知 lead。沿用 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262556`。

**分類：** 實作缺陷

## 重驗：PR #949 與 main 衝突（head 2e5090fba41948471e0ab1f90c1a00ef1ff533c3）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-035-swe-20262556` 的 PR #949 與 main 衝突（head 2e5090fba41948471e0ab1f90c1a00ef1ff533c3），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262556 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262556 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-20262556 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-035` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

### lead 補充：衝突的解法（2026-12-29，已用 `git merge-tree` 試算，只有 `agent.rs` 兩處）
1. `mod` 清單：`mod loop_setup;` 與 `mod session_prompt;` 都保留。
2. 建立 loop 的區段：採 main 的 `self.new_loop(&session_id, &scratchpad).await`。原本的程式已由 SA-347 搬到 `agent/loop_setup.rs`，所以**必須把 SA-035 新增的 `loop_.tool_filter = self.tool_filter.clone();` 補到 `loop_setup.rs` 的 `new_loop`**。只保留 main 會讓代理的 `tools`／`disallowedTools` 對 MCP 工具失效，而且編譯不會報錯。
3. 逐行比對衝突中 SA-035 一側的其餘內容，確認 `new_loop` 都有；`/compact` 也走 `new_loop`，一併確認沒有因此送出不該有的工具。
4. 先合併 main，再做上面的 `runs` 修正。驗證另加跑 `oh-my-moda-cli sa347_` 與 `oh-my-moda-agent --lib agent::`；`sa035_` 中 MCP 工具過濾的測試必須通過。

### lead 審查 `277709031`（2026-12-29）：通過

module_lint OK 1203。`read_existing` 只讀不寫；`apply_cli_session_agent` 與 `/clear` 都已改用；切換到既有會話仍照常累計。`tool_filter` 已補到 `new_loop`，`mod loop_setup;`、`mod session_prompt;` 都在。新測試同時確認代理有沿用、`runs` 只加 1。

單上列出的 GitHub 測試在此 head 全部通過後，直接執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-035` 更新 PR #949，不用再等審查。測試失敗需要改產品碼時，先通知 lead。

### lead 補充（2026-12-29）：更新 PR 前再合併一次 main

PR #948（SA-348）已合入 main（`9c81bfc58`），與本分支在 `agent/loop_setup.rs::new_loop` 衝突（`git merge-tree` 試算，只有這一個檔）。兩邊都要保留：

- main 新增：`loop_.set_plugin_hooks(self.plugin_hooks());`
- 本分支：`loop_.tool_filter = self.tool_filter.clone();`

步驟：在 worktree 執行 `git merge main` → 解衝突 → `quick_test.py check` 與 module_lint 通過後 commit → 在新 head 跑 `oh-my-moda-cli sa035_`、`oh-my-moda-cli sa348_`、`oh-my-moda-agent --lib agent::` → 全過後 `task_pr.py open SA-035`。在 `277709031` 已通過的其他組不用重跑，PR 說明註明是在哪個 head 跑的。

### lead 審查 `8fb4f51e8`／PR #949（2026-12-29）：通過

合併解法正確：`tool_filter`、`set_plugin_hooks` 兩行都在，module_lint OK 1207，與 main 沒有衝突。由完整 CI 與 review 判定合入。

**Done：** 退回的 5 項失敗與兩次衝突都已修正，後續在 PR #949 追蹤。

### lead 裁決 `907fda8ac`（2026-12-29）：不重跑測試，直接更新 PR

推進器的衝突通知對象是舊 head `277709031`；`8fb4f51e8` 已沒有衝突。`8fb4f51e8..907fda8ac` 只有文件與交接單，沒有程式變動，所以三組測試結果仍適用。立即執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-035`（沿用原說明），之後**不再合併 main**，除非 PR #949 目前的 head 顯示衝突。
