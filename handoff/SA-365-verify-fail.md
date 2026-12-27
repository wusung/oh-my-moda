**Task ID:** SA-365
**來源：** 任務分支 `SA-365-swe-20262497` 的 PR #878 review agent FAIL（head d88897f028e949beedeae55177dab1942eb53843），PR https://github.com/wusung/oh-my-moda/pull/878
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-365｜實作缺陷｜`is_valid_provider_id` 拒絕供應商 id 包含 `.`（如 `wafer.ai` 會回 `false`），違反 REQ-323 FR-323-02（小寫英數、`-`、`_`、`.`、以英數開頭、最長 64 字元）與 AC-41（`wafer.ai` 須可用；僅首字元不符如 `.acme`、`Acme` 才停用）。file: `oh-my-moda/crates/oh-my-moda-config/src/settings/provider.rs:349-357`（第 356 行 `skip(1).all()` 未放行 `.`）。可重現:輸入 `is_valid_provider_id("wafer.ai")`，期待 `true`，實際 `false`；合法供應商會被誤停用，`wafer.ai/...` 無法解析。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-365` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
