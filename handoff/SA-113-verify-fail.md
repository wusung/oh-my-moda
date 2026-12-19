**Task ID:** SA-113
**來源：** 任務分支 `SA-113-swe-20261787` 的 PR #363 review agent FAIL（head d33aed5b39c836b2cbd9844a7dbabbd8bb07d68c），PR https://github.com/wusung/oh-my-moda/pull/363
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-113｜實作缺陷｜設定讀寫路徑不一致，導致 AC-094-05 無法達成:`crates/oh-my-moda-config/src/autocompact_window.rs` 的 `read_settings_value` 讀取頂層 `json["autoCompactWindow"]`，但 `ContextSettings`（settings.rs:129、context.rs:1031）與 CLI `set_window`（commands/autocompact.rs）皆使用 `context.autoCompactWindow`；啟動解析 `resolve_startup` 因此抓不到 settings 裡的 `autoCompactWindow`，新 session 不會以 settings 值生效。修正:`read_settings_value`（並為一致性調整 `persist_window`）改讀寫 `context.autoCompactWindow`，並同步修正 `read_and_persist_settings_value` 測試的 JSON 結構；c

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-113` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
