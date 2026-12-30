use super::*;

#[test]
fn is_valid_provider_id_accepts_valid() {
    assert!(is_valid_provider_id("acme"));
    assert!(is_valid_provider_id("open-router_1"));
    assert!(is_valid_provider_id("wafer.ai"));
    assert!(is_valid_provider_id("a".repeat(64).as_str()));
    assert!(is_valid_provider_id("x9"));
}

#[test]
fn is_valid_provider_id_rejects_invalid() {
    assert!(!is_valid_provider_id(""));
    assert!(!is_valid_provider_id("OpenAI")); // 大寫
    assert!(!is_valid_provider_id("-acme"));  // 符號開頭
    assert!(!is_valid_provider_id(".acme"));  // 點號開頭
    assert!(!is_valid_provider_id("a".repeat(65).as_str())); // 超過 64
    assert!(!is_valid_provider_id("chatgpt")); // 保留
    assert!(!is_valid_provider_id("github-copilot")); // 保留
}

#[test]
fn max_provider_id_len_is_64() {
    assert_eq!(MAX_PROVIDER_ID_LEN, 64);
}

#[test]
fn default_provider_is_moda() {
    assert_eq!(DEFAULT_PROVIDER, "moda");
}

#[test]
fn api_chat_completions_value() {
    assert_eq!(API_CHAT_COMPLETIONS, "chat-completions");
}

#[test]
fn reserved_provider_ids() {
    assert!(RESERVED_PROVIDER_IDS.contains(&"chatgpt"));
    assert!(RESERVED_PROVIDER_IDS.contains(&"github-copilot"));
    assert_eq!(RESERVED_PROVIDER_IDS.len(), 2);
}

#[test]
fn provider_settings_default_and_debug_hides_secret() {
    let ps = ProviderSettings::default();
    assert!(ps.api_key.is_empty());
    assert!(ps.base_url.is_empty());
    assert!(ps.name.is_empty());
    assert!(ps.env.is_empty());
    assert!(ps.api.is_none());
    assert!(ps.compatibility.is_none());
    assert!(ps.capabilities.is_none());
    assert!(ps.headers.is_none());
    assert!(ps.models.is_empty());

    let dbg = format!("{:?}", ps);
    assert!(!dbg.contains("sk-"));
    assert!(!dbg.contains("secret-value"));
    assert!(dbg.contains("<secret>"));
    // headers 只印名稱不印值
    let mut ps_with_headers = ProviderSettings::default();
    ps_with_headers.headers = Some(std::collections::BTreeMap::from([("x-custom".to_string(), "hush".to_string())]));
    let dbg2 = format!("{:?}", ps_with_headers);
    assert!(dbg2.contains("x-custom"));
    assert!(!dbg2.contains("hush"));
}
