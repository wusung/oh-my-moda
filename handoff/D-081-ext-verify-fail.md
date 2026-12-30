**Task ID:** D-081-ext
**來源：** 驗收實測 D-081-ext（qa 2026-12-30，REGRESS-b231734ff 報告）；根因見 `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-b231734ff-triage.md` Reply 第 1 條。
**失敗項目：** AC-081-03 X2：`-p --output-format stream-json` 的 `result.total_cost_usd=0.009` 與 ommd usage `Estimated cost $0.0099` 不一致（差異 = ×DATA_RESIDENCY_FACTOR=1.1）。

**原因：** `run_cost_usd`（`oh-my-moda/crates/oh-my-moda-config/src/run_cost.rs:43-51`）不乘 `DATA_RESIDENCY_FACTOR`；`estimated_cost_usd`（`oh-my-moda/crates/oh-my-moda-config/src/price_table.rs:132-134`）乘 1.1。兩條路徑對同一組 token 給出不同數字。

**修正要求：**
- 統一兩條成本計算路徑，由 lead/pm 裁決方向（`run_cost_usd` 補 1.1 或 `estimated_cost_usd` 去掉 1.1），並同步更新 `run_cost.rs` 與 `price_table.rs` 的註解契約。
- 不得改變 X1（兩輪互動）的已 PASS 行為。
- 不得改變 X3（快照時限）的僅記錄不判定行為。

**驗證（必做，貼實跑輸出）：**
1. `cargo check --workspace --tests` 通過。
2. 交 qa 重跑 `tests/acceptance/D-081-ext.sh`：X1 PASS、X2 PASS。
3. `cargo test --workspace --no-fail-fast` 通過，貼 test result 行。

**分類：** 實作缺陷
