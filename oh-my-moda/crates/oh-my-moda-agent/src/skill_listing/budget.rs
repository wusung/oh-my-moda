//! 整份清單的總量上限（FR-291-08）。

use super::format::Row;

const HEADER: &str = "The following skills are available for use with the Skill tool:\n";

pub(super) struct Listing {
    pub text: String,
    /// 超出預算時，保留全部描述所需的字元數。
    pub over_budget: Option<usize>,
}

/// 名稱與內建技能的描述一律保留；其餘依清單順序放入描述，放不下的只列名稱。
/// ommd 沒有儲存各技能的使用次數，因此不依次數排序。
pub(super) fn fit(rows: &[Row], budget: usize) -> Listing {
    let text = render(rows, |_| true);
    let full = text.chars().count();
    if full <= budget {
        return Listing { text, over_budget: None };
    }
    let mut keep: Vec<bool> = rows.iter().map(|r| r.builtin).collect();
    let mut used = render(rows, |i| keep[i]).chars().count();
    for (i, row) in rows.iter().enumerate().filter(|(_, r)| !r.builtin) {
        let cost = suffix(row).chars().count();
        if used + cost <= budget {
            keep[i] = true;
            used += cost;
        }
    }
    Listing { text: render(rows, |i| keep[i]), over_budget: Some(full) }
}

fn render(rows: &[Row], described: impl Fn(usize) -> bool) -> String {
    let mut out = HEADER.to_string();
    for (i, row) in rows.iter().enumerate() {
        out.push_str("\n- ");
        out.push_str(&row.name);
        if described(i) {
            out.push_str(&suffix(row));
        }
    }
    out
}

fn suffix(row: &Row) -> String {
    row.description.as_ref().map(|d| format!(": {d}")).unwrap_or_default()
}

#[cfg(test)]
mod tests;
