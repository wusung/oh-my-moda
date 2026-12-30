**Task ID:** SA-390
**來源：** 任務分支 `SA-390-swe-20262707` 的 PR #1049 review agent FAIL（head f666fd9a9b4091ce8c903bb50b1af4adfb8c88dd），PR https://github.com/wusung/oh-my-moda/pull/1049
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-390｜實作缺陷｜oh-my-moda/crates/oh-my-moda-agent/src/agent/claude_md_load.rs `load_into`:移除了 `write_claude_md(cell, loaded.block)`（主分支第 21 行；新貼文 `load_into` 內無此行），指示檔 `block` 不再寫入 `cell`，`read_claude_md` 永遠為 `None` → 主會話與子代理皆失去 CLAUDE.md／managed claudeMd 文字；屬刪除既有行為，且直接使 AC-332-16（子代理僅保留 managed 指示文字）無法達成。
> SA-390｜實作缺陷｜oh-my-moda/crates/oh-my-moda-agent/src/tool/agent.rs `run_subagent`:`run_delegated(exec_agent, queued_prompt.to_string())` 缺少 `&`，而 `preload.rs` 簽名為 `run_delegated(agent: &Agent, prompt: String)` → 型別不相符，無法編譯；CI build/test 通不過，不符合合併必要規範（`agent.rs` 同一呼叫已正確傳 `&exec_agent`）。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-390` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 更正：兩點都是審查誤判，程式不用改

**依據（head f666fd9a9，PR #1049 的 CI build-test 通過，7729 項全部通過）**
1. `load_into` 的 `write_claude_md(cell, loaded.block);` 仍在 `agent/claude_md_load.rs` 第 22 行，沒有移除。`sa390_agent_startup::omit_claude_md_leaves_only_managed_instructions` 通過。
2. `tool/agent.rs` 的 `run_delegated(exec_agent, …)` 位在另一個函式，`exec_agent` 是參考型別的參數（呼叫端傳 `&mut exec_agent`），不需要再加 `&`。能編譯，CI 已證實。

**接手的 swe 只做一件事**：用 Bash 執行 `bash /tmp/lead-390m/reopen.sh`（timeout 600000），貼實際輸出後停下。
- 它會併入 main、跑 module_lint 與 check，更新 PR #1049；新 head 會自動重新審查。
- **不要改任何程式、測試或筆記**，不要另外跑測試（完整測試由 PR 的 CI 執行）。這一節取代上面的「建議修正點」與自動交接單中「先寫筆記」的要求。
- 腳本失敗就停下貼輸出，通知 lead。
