**Task ID:** SA-217
**來源：** 任務分支 `SA-217-swe-20261315` 的 PR #117 CI FAIL（run 49168138795）（head d9b8176d2e91446a894a1253969cb09b6f8fdd83），PR https://github.com/wusung/oh-my-moda/pull/117
**失敗項目**：CI FAIL（run 49168138795）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 49168138795 build cargo build 失敗

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-217` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #117 review agent FAIL（head 13b063ff8564651b1254ceadc0c140281e64b76a）
**來源：** 任務分支 `SA-217-swe-20261315` 的 PR #117 review agent FAIL（head 13b063ff8564651b1254ceadc0c140281e64b76a），PR https://github.com/wusung/oh-my-moda/pull/117
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-217｜實作缺陷｜commands/agent_prompt.rs 兩處編譯錯誤導致 `cargo test --workspace` 不綠（違反 AC-217-05）:（1）`resolve_agent` 簽名使用 `AgentType`，但該檔僅 `use crate::*`；cli src 全域僅 filter.rs 匯入 `oh_my_moda_agent::subagent::AgentType`，crate root（main.rs）未匯入亦未重出 → E0433；（2）`filter_by_label(agent_types.to_vec(), target).into_iter().collect::<Vec<&AgentType>>()`:filter_by_label 回傳 `Vec<AgentType>`（owned），owned item 無法 collect 進 `Vec<&AgentType>`（無對應 FromIterator 實作）→ E0277。13b063ff 僅修了 tests.rs 的 `crate::filter` 匯入路徑，未修上述兩處

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-217` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
