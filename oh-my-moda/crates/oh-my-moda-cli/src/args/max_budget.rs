//! `--max-budget-usd`（REQ-034 FR-034-01、FR-034-08）。

use oh_my_moda_agent::run_budget::{self, Limit};

/// 檢查數值並在 `-p` 啟用花費統計。無效值不論模式都以 1 結束，與 Claude Code 相同；互動模式接受有效值但不生效。
pub(crate) fn apply(print: bool, amount: Option<&str>) {
    let limit = amount.map(|text| {
        parse(text).unwrap_or_else(|| {
            let shown = oh_my_moda_agent::terminal_text::for_stderr(text);
            eprintln!("error: option '--max-budget-usd <amount>' argument '{shown}' is invalid. --max-budget-usd must be a number greater than 0");
            std::process::exit(1);
        })
    });
    if print {
        run_budget::configure(limit);
    }
}

fn parse(text: &str) -> Option<Limit> {
    let usd: f64 = text.trim().parse().ok()?;
    (usd.is_finite() && usd > 0.0).then(|| Limit { usd, text: text.to_string() })
}
