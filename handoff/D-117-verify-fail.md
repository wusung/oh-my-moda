**Task ID:** D-117
**來源：** 任務分支 `D-117-swe-20262209` 的 PR #603 review agent FAIL（head e61d69c88e92044c949f1ba998e486baba6ffa3a），PR https://github.com/wusung/oh-my-moda/pull/603
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-117｜實作缺陷｜守衛可用陣列寫法繞過，違反 FR-293-13／AC-293-12。專案檔 `ommd.json` 寫 `{"permissions":["bypassPermissions"]}`（或 `["default","auto"]`，第二個元素是 prompts）時，`project_mode_guard.rs` 的 `strip()` 在 `obj.get_mut("permissions")?.as_object_mut()?` 直接回傳 `None`，不移除也不警告。之後 `Settings::from_obj` 仍會解析成功:`PermissionsSettings`（settings.rs:338）用 derive 的 `Deserialize`，各欄位都有預設值或 skip，serde_derive 1.0.230 會產生 `visit_seq`，serde_json 1.0.157 的 `deserialize_struct` 接受 `Value::Array`，依欄位順序填入 mode、prompts，沒有 failure、不觸發 fail-close

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-117` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
