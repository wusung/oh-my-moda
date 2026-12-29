//! 遮蔽端點回傳文字中的憑證。
//!
//! 兩種來源：本次執行實際使用的金鑰（逐字比對），以及看起來像憑證的寫法。
//! 機密鍵名沿用分類器的清單（[`SECRET_KEY_SUFFIXES`]）。寧可多遮，不漏。

use crate::classifier::prompt::SECRET_KEY_SUFFIXES;
use regex::{Captures, Regex};
use std::sync::{LazyLock, Mutex, PoisonError};

const REDACTED: &str = "[redacted]";
/// 比這短的值不逐字遮蔽，以免破壞一般文字（同 hooks 的規則）。
const MIN_SECRET: usize = 6;
/// `Bearer` 之後常見的一般用字，例如 `Bearer token is missing`。
const BEARER_WORDS: &[&str] = &["auth", "authentication", "authorization", "credentials", "header", "is", "or", "scheme", "token", "tokens"];

/// 送給端點的金鑰。
static USED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// 記下送給端點的金鑰；端點可能在錯誤訊息中原樣送回。
pub(crate) fn remember(key: Option<&str>) {
    let Some(key) = key.map(str::trim).filter(|k| k.chars().count() >= MIN_SECRET) else { return };
    let mut used = USED.lock().unwrap_or_else(PoisonError::into_inner);
    if !used.iter().any(|k| k == key) {
        used.push(key.to_string());
        used.sort_by_key(|k| std::cmp::Reverse(k.len())); // 較長的先換，不留下其餘部分
    }
}

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("固定的樣式")
}

/// 網址中的帳號密碼。
static USERINFO: LazyLock<Regex> = LazyLock::new(|| regex(r#"(?i)([a-z][a-z0-9+.-]*://)[^\s/?#"'<>]*@"#));

/// 網址查詢字串中名稱太短、不在鍵名清單內的參數。
static QUERY: LazyLock<Regex> = LazyLock::new(|| regex(r#"(?i)([?&](?:key|sig|signature|auth|code)=)[^\s&"'#<>]+"#));

/// `<機密鍵名>: <值>`、`<機密鍵名>=<值>`，值可帶引號（含 JSON 內再跳脫一次）或 `Bearer` 等前綴。
static NAMED: LazyLock<Regex> = LazyLock::new(|| {
    let spaced = |suffix: &&str| suffix.chars().map(String::from).collect::<Vec<_>>().join("[ _-]?");
    let names = SECRET_KEY_SUFFIXES.iter().map(spaced).collect::<Vec<_>>().join("|");
    regex(&format!(
        r#"(?i)((?:{names})(?: provided)?\\?["']?\s*(?:[:=]|%3a|%3d)\s*)(?:(?:bearer|basic)\s+)?(?:\\?["'][^"']*["']?|[^\s&"',;<>{{}}]+(?:;\s*[^\s;=]+=[^\s;]+)*)"#
    ))
});

static BEARER: LazyLock<Regex> = LazyLock::new(|| regex(r#"(?i)\b(bearer\s+)([^\s"',;<>\\]+)"#));

/// 常見服務的金鑰格式與 JWT。`(?-u)`：只比對 ASCII；Unicode 的 `\w` 重複多次時編譯很慢，會拖延第一個錯誤的顯示。
static TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    regex(
        r"(?-u)\b(?:(?:sk|pk|rk|nvapi|gh[pousr]|github_pat|glpat|xox[abeoprs]|hf)[-_][A-Za-z0-9_.*-]{6,}|AKIA[0-9A-Z]{12,}|AIza[\w-]{20,}|eyJ[\w-]{6,}\.[\w-]+(?:\.[\w-]*)?)",
    )
});

/// `<機密鍵名> is <值>`（純文本對話中常見，例如 `api_key is sk-...`）。
/// `token` 不列入：`Bearer token is missing` 等常見語句不應被誤判為機密鍵名。
static KEY_IS_VALUE_NAMES: &[&str] = &[
    "accesskey",
    "apikey",
    "authorization",
    "cookie",
    "credential",
    "credentials",
    "passwd",
    "password",
    "privatekey",
    "secret",
];
static KEY_IS_VALUE: LazyLock<Regex> = LazyLock::new(|| {
    let spaced = |suffix: &&str| suffix.chars().map(String::from).collect::<Vec<_>>().join("[ _-]?");
    let names = KEY_IS_VALUE_NAMES.iter().map(spaced).collect::<Vec<_>>().join("|");
    regex(&format!(r#"(?i)\b({names})\s+is\s+[^\s"'',;<>]+"#))
});

pub(crate) fn redact(text: &str) -> String {
    let mut out = text.to_string();
    for key in USED.lock().unwrap_or_else(PoisonError::into_inner).iter() {
        out = out.replace(key.as_str(), REDACTED);
    }
    let out = USERINFO.replace_all(&out, format!("${{1}}{REDACTED}@"));
    let out = QUERY.replace_all(&out, format!("${{1}}{REDACTED}"));
    let out = NAMED.replace_all(&out, format!("${{1}}{REDACTED}"));
    let out = BEARER.replace_all(&out, |c: &Captures| {
        let word = c[2].trim_end_matches(['.', ':']).to_ascii_lowercase();
        if BEARER_WORDS.contains(&word.as_str()) { c[0].to_string() } else { format!("{}{REDACTED}", &c[1]) }
    });
    TOKEN.replace_all(&out, REDACTED).into_owned()
}


/// 供分類器使用：先呼叫 `redact`，再套用 `KEY_IS_VALUE`（`<鍵名> is <值>` 模式）。
/// `redact` 本身不處理 KEY_IS_VALUE，以免破壞顯示給使用者的一般錯誤訊息
///（例如 `password is incorrect`、`credentials is missing`）。
pub(crate) fn redact_for_classifier(text: &str) -> String {
    let out = redact(text);
    KEY_IS_VALUE.replace_all(&out, format!("$1 {REDACTED}")).into_owned()
}

#[cfg(test)]
mod tests;
