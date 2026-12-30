**Task ID:** SA-390
**來源：** 任務分支 `SA-390-swe-20262707` 的 PR #1049 review agent FAIL（head f666fd9a9b4091ce8c903bb50b1af4adfb8c88dd），PR https://github.com/wusung/oh-my-moda/pull/1049
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-390｜實作缺陷｜oh-my-moda/crates/oh-my-moda-agent/src/agent/claude_md_load.rs `load_into`:移除了 `write_claude_md(cell, loaded.block)`（主分支第 21 行；新貼文 `load_into` 內無此行），指示檔 `block` 不再寫入 `cell`，`read_claude_md` 永遠為 `None` → 主會話與子代理皆失去 CLAUDE.md／managed claudeMd 文字；屬刪除既有行為，且直接使 AC-332-16（子代理僅保留 managed 指示文字）無法達成。
> SA-390｜實作缺陷｜oh-my-moda/crates/oh-my-moda-agent/src/tool/agent.rs `run_subagent`:`run_delegated(exec_agent, queued_prompt.to_string())` 缺少 `&`，而 `preload.rs` 簽名為 `run_delegated(agent: &Agent, prompt: String)` → 型別不相符，無法編譯；CI build/test 通不過，不符合合併必要規範（`agent.rs` 同一呼叫已正確傳 `&exec_agent`）。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-390` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
