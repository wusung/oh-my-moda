//! `fallbackModel` 鏈與 `--fallback-model` 旗標的解析（REQ-174）。

/// `fallbackModel` 頂層鍵的解析結果（REQ-174 / FR-174-01/02）。
#[derive(Debug, Clone, Default)]
pub struct FallbackParse {
    /// 鍵是否存在（不論值是否合法）。
    pub present: bool,
    /// 有效鏈：已移除非法條目、依序去重、截斷至前 3 條；`"default"` 未展開。
    pub chain: Vec<String>,
    /// 解析警告（不含 `warning: ` 前綴）。
    pub warnings: Vec<String>,
}

/// 條目正規化（FR-174-02）：移除非字串／空字串（各一條警告）→ 依序去重（靜默）→
/// 上限 3（超出忽略＋一條 `fallbackModel: N entries ignored (max 3)` 警告）。
fn normalize_fallback_entries(entries: Vec<serde_json::Value>) -> (Vec<String>, Vec<String>) {
    let mut chain: Vec<String> = Vec::new();
    let mut warnings = Vec::new();
    for entry in entries {
        match entry {
            serde_json::Value::String(s) => {
                if s.is_empty() {
                    warnings.push("fallbackModel: ignoring empty string entry".to_string());
                    continue;
                }
                if chain.iter().any(|c| c == &s) {
                    continue;
                }
                chain.push(s);
            }
            _ => warnings.push("fallbackModel: ignoring non-string entry".to_string()),
        }
    }
    if chain.len() > 3 {
        let ignored = chain.len() - 3;
        chain.truncate(3);
        warnings.push(format!("fallbackModel: {ignored} entries ignored (max 3)"));
    }
    (chain, warnings)
}

/// 解析單一層 settings 的 `fallbackModel` 原始值（`None` = 該鍵缺席）。
/// 非陣列值視為未設（FR-174-01）並產生一條 `fallbackModel ignored: expected array of strings` 警告。
pub fn parse_fallback_value(value: Option<&serde_json::Value>) -> FallbackParse {
    let Some(v) = value else { return FallbackParse::default() };
    match v {
        serde_json::Value::Array(items) => {
            let (chain, warnings) = normalize_fallback_entries(items.clone());
            FallbackParse { present: true, chain, warnings }
        }
        _ => FallbackParse {
            present: true,
            chain: Vec::new(),
            warnings: vec!["fallbackModel ignored: expected array of strings".to_string()],
        },
    }
}

/// 將有效鏈中的 `"default"` 展開為 `primary`（FR-174-03；大小寫敏感、完全符合才算）。
pub(super) fn expand_fallback_defaults(chain: &[String], primary: &str) -> Vec<String> {
    chain
        .iter()
        .map(|e| if e == "default" { primary.to_string() } else { e.clone() })
        .collect()
}

/// 有效鏈判定：鍵存在且至少一條有效條目（FR-174-01/02(d)：全無效視為未設）。
pub(super) fn effective_chain(f: &FallbackParse) -> Option<&[String]> {
    if f.present && !f.chain.is_empty() {
        Some(f.chain.as_slice())
    } else {
        None
    }
}

/// `--fallback-model` 旗標解析（FR-174-05）：純 parse-stage —— 逗號分割、各條目 trim；
/// 規則同 settings（空字串條目各一條警告、依序去重、上限 3）。`"default"` 依 `primary` 展開。
/// 全部無效或無有效條目 → `(None, warnings)`（視同未指定，由呼叫端保留 settings 鏈）。
/// 模型政策過濾屬 filter-stage（FR-174-13／FR-175-10），不在此處執行；由呼叫端在鏈確定後
/// 以 `filter_fallback_chain` 過濾一次，全部被移除時視同未設並由呼叫端發一條警告。
pub fn parse_fallback_model_flag(raw: &str, primary: &str) -> (Option<Vec<String>>, Vec<String>) {
    let entries: Vec<serde_json::Value> = raw
        .split(',')
        .map(|s| serde_json::Value::String(s.trim().to_string()))
        .collect();
    let (chain, mut warnings) = normalize_fallback_entries(entries);
    if chain.is_empty() {
        return (None, warnings);
    }
    let chain = expand_fallback_defaults(&chain, primary);
    (Some(chain), warnings)
}
