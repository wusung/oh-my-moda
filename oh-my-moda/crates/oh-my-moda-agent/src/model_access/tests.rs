//! AC-292-11：OpenAI 相容路徑、分類器、subagent 都經同一個檢查。
//! 資料夾不存在、金鑰由設定提供，因此不讀真實 HOME；被拒絕時不會解析主機名稱或連線。

use crate::classifier::Classifier;
use oh_my_moda_config::credentials::ProviderSettings;
use oh_my_moda_config::settings::{Endpoint, EndpointSource, Settings};
use oh_my_moda_model::traits::Model;
use std::path::Path;

fn blocked_settings() -> Settings {
    let mut s = Settings::default();
    s.model.name = "moda".into();
    s.model.endpoint = "http://endpoint.test".into();
    s.model.api_key = "fake-user-key".into();
    s.mark_endpoint_from_project(Path::new("/nonexistent-d113/ommd.json"));
    s
}

async fn assert_blocked(model: &dyn Model) {
    let err = format!("{:#}", model.generate("hi", None).await.unwrap_err());
    assert!(err.contains("not sending your API key to endpoint.test"), "{err}");
    assert!(!err.contains("fake-user-key"), "{err}");
}

#[tokio::test]
async fn every_client_is_checked() {
    let s = blocked_settings();
    assert_blocked(&super::moda(&s)).await;
    assert_blocked(&super::anthropic(&s, "moda".into())).await;
    assert_blocked(&super::anthropic_or_setup_token(&s, "moda".into())).await;
    let err = super::anthropic(&s, "moda".into()).list_models().await.unwrap_err();
    assert!(err.to_string().contains("not sending your API key"), "{err}");
}

#[tokio::test]
async fn subagent_and_classifier_are_checked() {
    let s = blocked_settings();
    assert_blocked(crate::tool::agent::default_model(&s).as_ref()).await;
    let classifier = Classifier::new(&s, "moda").unwrap();
    assert_blocked(classifier.model.as_ref()).await;
}

/// D-242：每個用戶端共用的解析器依「建立時的 endpoint」決定金鑰。之後設定改指向別處，
/// 也不會把 moda 的金鑰送到由 `ANTHROPIC_BASE_URL` 指定的主機。
#[test]
fn resolver_blocks_moda_keys_for_anthropic_base_url() {
    let mut s = Settings::default();
    s.model.endpoint = "http://other.test".into();
    let provider = ProviderSettings { api_key: "fake-moda-key".into(), ..Default::default() };
    s.providers.insert("moda".into(), provider);
    let endpoint = |source| Endpoint { url: "http://gateway.test".into(), source };
    for with_setup_token in [false, true] {
        let blocked = super::resolver(&s, endpoint(EndpointSource::AnthropicBaseUrl), with_setup_token);
        let err = blocked().unwrap_err().to_string();
        assert!(err.contains("gateway.test") && !err.contains("fake-moda-key"), "{err}");
        let allowed = super::resolver(&s, endpoint(EndpointSource::OmmdBaseUrl), with_setup_token);
        assert_eq!(allowed().unwrap().as_deref(), Some("fake-moda-key"));
    }
}
