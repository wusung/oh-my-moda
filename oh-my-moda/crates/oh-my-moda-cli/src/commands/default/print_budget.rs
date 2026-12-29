//! `-p` 達到 `--max-budget-usd` 上限時的輸出（REQ-034 FR-034-04）。

use oh_my_moda_agent::run_budget::BudgetExceeded;
use oh_my_moda_agent::terminal_text::for_stdout;
use serde_json::{json, Value};

/// 印出結果；`error` 不是花費上限時回傳 `false`，由呼叫端處理。
pub(super) fn print(error: &anyhow::Error, format: &str, make_result: &dyn Fn(bool, &str, &str) -> Value) -> bool {
    let Some(exceeded) = error.downcast_ref::<BudgetExceeded>() else { return false };
    if matches!(format, "json" | "stream-json") {
        let mut result = make_result(true, "error_max_budget_usd", "");
        if let Some(fields) = result.as_object_mut() {
            fields.remove("result"); // 只有 success 才有這個欄位
        }
        result["errors"] = json!([exceeded.to_string()]);
        result["terminal_reason"] = json!("budget_exhausted");
        println!("{result}");
    } else {
        // 與 Claude Code 相同：印在 stdout，結尾沒有換行。
        print!("Error: Exceeded USD budget ({})", for_stdout(&exceeded.amount));
    }
    true
}

/// 結果物件的 `total_cost_usd` 與 `modelUsage`。
pub(super) fn add_cost(result: &mut Value) {
    let models = oh_my_moda_agent::run_budget::models();
    // 不用 `sum()`：沒有項目時它回傳 -0.0。
    result["total_cost_usd"] = json!(models.iter().map(|m| m.cost_usd).fold(0.0, |sum, cost| sum + cost));
    let entry = |m: &oh_my_moda_agent::run_budget::ModelSpend| (m.model.clone(), json!({"costUSD": m.cost_usd, "costBasis": m.basis.as_str()}));
    result["modelUsage"] = Value::Object(models.iter().map(entry).collect());
}
