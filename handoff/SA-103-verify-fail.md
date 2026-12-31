**Task ID:** SA-103
**暫停：** lead 撤回（2026-12-31）：f6b02cfa8 重跑未重現產品缺陷，見 docs/qa/REGRESS-summary-20261231.md；不開修正 swe。
**來源：** 任務分支 `SA-103-swe-20261819` 的 PR #383 CI FAIL（run 50460434175）（head 972df9745d89e090671b687016812377c7ddeee5），PR https://github.com/wusung/oh-my-moda/pull/383
**失敗項目**：CI FAIL（run 50460434175）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 ommd::commands::autocompact::tests::set_percent_writes_settings run=50460434175 base=50452127446

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-103` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

---

## 追加：REGRESS-8d0049338 驗收回歸（部署 8d0049338）

**失敗項目：** 驗收回歸 PASS→FAIL（baseline regress-2d50520f7.md 為 PASS，當 regress-8d0049338.md 為 FAIL）

**原因（腳本實測）：**
- AC-103-01～03（建立雲端會話、附加既有會話、URL 解析附加）：需模型實際回應，測試 [1]～[3] 失敗（整體 FAIL exit 1）
- AC-103-04（無效 session ID/URL 明確錯誤）：PASS（3 個子測試皆正確）

**根因：** PR #1063 (SA-365, commits 473b14ed1 / a2fc32f2b / 47b404a06) 在 2d50520f7→8d0049338 間變更了 `cli/src/session_agent.rs`（`apply_agent_to_session` 新增 `stored_agent_provider` 驗證、`exit_if_unavailable` / `model_unavailable` 增加自訂供應商檢查）、`cli/src/setup.rs`（啟動時 `validate_model_override` 呼叫 `catalog::check`）、`cli/src/app.rs`（`--list-models` 改為 `commands::list_models::run`），影響雲端會話建立與模型可用性檢查。

**建議修正點：** 在原分支（SA-103-swe-20261896）修正，本機先跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 都通過後 commit。只修本任務的問題。

**依據：** `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-8d0049338-triage.md`
