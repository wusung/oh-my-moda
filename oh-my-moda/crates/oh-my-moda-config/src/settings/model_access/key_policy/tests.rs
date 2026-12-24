//! 決策函式的列舉測試（AC-184-15 與 L2）。
//!
//! 期待值以表格寫出，逐格依 FR-184-08、09 的條文推得，不呼叫被測程式的判斷函式。

use super::*;
use EndpointSource::{AnthropicBaseUrl, Default as BuiltIn, OmmdBaseUrl, Settings};

const ANTHROPIC: &str = "https://api.anthropic.com";
const OTHER: &str = "https://llm.example.com/v1";

fn endpoint(url: &str, source: EndpointSource) -> Endpoint {
    Endpoint { url: url.into(), source }
}

fn env(var: &str) -> KeySource {
    KeySource::Env(var.into())
}

/// 全部金鑰來源，依條文的優先順序。
fn sources() -> Vec<KeySource> {
    vec![
        KeySource::ProviderConfig,
        KeySource::Config,
        KeySource::CredentialStore { method: "ApiKey".into() },
        env("OMMD_AUTH_TOKEN"),
        env("OMMD_API_KEY"),
        env("ANTHROPIC_AUTH_TOKEN"),
        env("ANTHROPIC_API_KEY"),
        env("MODA_API_KEY"),
        KeySource::SetupToken,
    ]
}

fn key(source: &KeySource) -> ResolvedKey {
    ResolvedKey { value: format!("fake-{source:?}"), source: source.clone() }
}

/// 某一把金鑰遇到某個端點時的處理。
#[derive(Debug, Clone, Copy, PartialEq)]
enum Expect {
    Use,
    Ignore,
    Block,
}
use Expect::{Block, Ignore, Use};

/// 列順序同 [`sources`]：providers.moda、model.api_key、憑證庫、OMMD×2、ANTHROPIC×2、MODA、setup-token。
type Row = (&'static str, EndpointSource, [Expect; 9]);
const TABLE: [Row; 8] = [
    // 端點主機是 Anthropic：`ANTHROPIC_*` 可用（FR-184-08 條件 2）。
    (ANTHROPIC, Settings, [Use, Use, Use, Use, Use, Use, Use, Use, Use]),
    (ANTHROPIC, OmmdBaseUrl, [Use, Use, Use, Use, Use, Use, Use, Use, Use]),
    // 端點來自 ANTHROPIC_BASE_URL：`ANTHROPIC_*` 可用（條件 1），moda 專用來源報錯（FR-184-09），與主機無關。
    (ANTHROPIC, AnthropicBaseUrl, [Block, Use, Block, Use, Use, Use, Use, Block, Block]),
    (OTHER, AnthropicBaseUrl, [Block, Use, Block, Use, Use, Use, Use, Block, Block]),
    ("http://127.0.0.1:4000", AnthropicBaseUrl, [Block, Use, Block, Use, Use, Use, Use, Block, Block]),
    // 其他端點：忽略 `ANTHROPIC_*`，其餘照常；內建預設端點也一樣。
    (OTHER, Settings, [Use, Use, Use, Use, Use, Ignore, Ignore, Use, Use]),
    (OTHER, OmmdBaseUrl, [Use, Use, Use, Use, Use, Ignore, Ignore, Use, Use]),
    ("http://127.0.0.1:4000", BuiltIn, [Use, Use, Use, Use, Use, Ignore, Ignore, Use, Use]),
];

/// 每一把金鑰單獨存在。
#[test]
fn every_single_source() {
    for (url, from, expected) in TABLE {
        let endpoint = endpoint(url, from);
        for (source, expect) in sources().iter().zip(expected) {
            let case = format!("{url} {from:?} {source:?}");
            let result = decide(&endpoint, vec![key(source)]);
            match expect {
                Use => assert_eq!(result, Ok(Decision { key: Some(key(source)), ignored: vec![] }), "{case}"),
                Block => assert_eq!(&result.expect_err(&case).key_source, source, "{case}"),
                Ignore => {
                    let decision = result.expect(&case);
                    assert_eq!((decision.key, decision.ignored.len()), (None, 1), "{case}");
                    assert_eq!(source, &env(decision.ignored[0]), "{case}");
                }
            }
        }
    }
}

/// 兩把同時存在：看順序較前的那把；它被忽略時才輪到後一把，被擋下時不輪替。
#[test]
fn every_pair_of_sources() {
    let all = sources();
    let mut checked = 0;
    for (url, from, expected) in TABLE {
        let endpoint = endpoint(url, from);
        for first in 0..all.len() {
            for second in first + 1..all.len() {
                let case = format!("{url} {from:?} {:?}+{:?}", all[first], all[second]);
                let result = decide(&endpoint, vec![key(&all[first]), key(&all[second])]);
                let ignored = |r: &Result<Decision, _>| r.as_ref().map(|d| d.ignored.len()).unwrap_or_default();
                let (winner, skipped) = match (expected[first], expected[second]) {
                    (Use | Block, _) => (Some(first), 0),
                    (Ignore, Use | Block) => (Some(second), 1),
                    (Ignore, Ignore) => (None, 2),
                };
                match winner {
                    Some(i) if expected[i] == Block => {
                        assert_eq!(result.expect_err(&case).key_source, all[i], "{case}");
                    }
                    _ => {
                        assert_eq!(ignored(&result), skipped, "{case}");
                        assert_eq!(result.expect(&case).key, winner.map(|i| key(&all[i])), "{case}");
                    }
                }
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 8 * 36);
}

/// AC-184-15。
#[test]
fn ac15_anthropic_host_uses_the_url_parser() {
    let used = |url: &str, from| decide(&endpoint(url, from), vec![key(&env("ANTHROPIC_API_KEY"))]).unwrap().key.is_some();
    for url in ["https://api.anthropic.com", "https://API.ANTHROPIC.COM/v1", "https://api.anthropic.com:443/", "https://u:p@api.anthropic.com"] {
        assert!(used(url, Settings), "{url}");
    }
    for url in [
        "http://api.anthropic.com", "http://api.anthropic.com:443", "https://api.anthropic.com:8443",
        "https://api.anthropic.com.example.com", "https://example.com/api.anthropic.com",
        "https://api.anthropic.com@example.com", "https://example.com#@api.anthropic.com",
        "https://example.com?https://api.anthropic.com", "https://example.com\\@api.anthropic.com",
        "https://xapi.anthropic.com", "https://anthropic.com", "api.anthropic.com", "", "not a url",
    ] {
        assert!(!used(url, Settings), "{url}");
    }
    assert!(!used(crate::settings::DEFAULT_MODEL_ENDPOINT, BuiltIn));
}

#[test]
fn empty_values_are_not_keys() {
    let empty = |s: &KeySource| ResolvedKey { value: String::new(), source: s.clone() };
    let decision = decide(&endpoint(OTHER, OmmdBaseUrl), sources().iter().map(empty)).unwrap();
    assert_eq!(decision, Decision { key: None, ignored: vec![] });
}

#[test]
fn notice_names_the_variables_and_only_the_host() {
    let target = endpoint("https://user:secret@llm.example.com/path?q=1", OmmdBaseUrl);
    let keys = vec![key(&env("ANTHROPIC_AUTH_TOKEN")), key(&env("ANTHROPIC_API_KEY"))];
    let notice = decide(&target, keys).unwrap().ignored_notice(&target).unwrap();
    assert_eq!(
        notice,
        "warning: 已忽略 ANTHROPIC_AUTH_TOKEN、ANTHROPIC_API_KEY：模型端點 llm.example.com 不是 Anthropic 的端點，\
         也不是由 ANTHROPIC_BASE_URL 設定。請改用 OMMD_API_KEY，或執行 ommd auth login。"
    );
    let unused = decide(&target, vec![key(&KeySource::Config), key(&env("ANTHROPIC_API_KEY"))]).unwrap();
    assert_eq!(unused.ignored_notice(&target), None, "前面的來源已有金鑰時不提示");
}

#[test]
fn blocked_message_is_exact_for_every_moda_source() {
    let target = endpoint("https://user:secret@gateway.example.com/path?q=1", AnthropicBaseUrl);
    for (source, label) in [
        (KeySource::ProviderConfig, "providers.moda.apiKey"),
        (KeySource::CredentialStore { method: "OAuth".into() }, "ommd auth login"),
        (env("MODA_API_KEY"), "MODA_API_KEY"),
        (KeySource::SetupToken, "ommd setup-token"),
    ] {
        let text = decide(&target, vec![key(&source)]).unwrap_err().to_string();
        assert_eq!(
            text,
            format!(
                "Error: not sending your moda API key to gateway.example.com.\n\
                 The model endpoint comes from ANTHROPIC_BASE_URL, but the key comes from {label}.\n\
                 To use this endpoint with ommd, set OMMD_BASE_URL, or model.endpoint in ~/.ommd/settings.json."
            )
        );
    }
}

/// 主機名稱的控制字元與雙向文字控制字元：不是合法網址時不顯示原文，合法時跳脫。
#[test]
fn host_never_carries_control_characters() {
    for url in ["https://a\u{1b}[2J.example.com/", "https://a\u{202e}b.example.com", "x\u{1b}://h\u{1b}ost/", "foo://a%1b[2Jb/"] {
        let host = endpoint(url, AnthropicBaseUrl).display_host();
        assert!(!host.chars().any(|c| c.is_control() || c == '\u{202e}'), "{url:?} → {host:?}");
    }
}
