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
