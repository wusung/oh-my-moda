//! AC-292-11：OpenAI 相容路徑、分類器、subagent 都經同一個檢查。
//! 資料夾不存在、金鑰由設定提供，因此不讀真實 HOME；被拒絕時不會解析主機名稱或連線。

use crate::classifier::Classifier;
use oh_my_moda_config::credentials::ProviderSettings;
use oh_my_moda_config::settings::{Endpoint, EndpointSource, Settings};
use oh_my_moda_model::error::endpoint_host;
use oh_my_moda_model::traits::Model;
use super::route::Route;
use std::path::Path;
use std::sync::Arc;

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

fn with_acme() -> Settings {
    let mut s = Settings::default();
    s.providers.insert(
        "acme".into(),
        oh_my_moda_config::settings::ProviderSettings {
            base_url: "http://acme.test/v1".into(),
            ..Default::default()
        },
    );
    s
}

/// REQ-323：route 依名稱決定供應商。
#[test]
fn route_custom_supplier() {
    let s = with_acme();
    match super::route(&s, "acme/m1").unwrap() {
        Route::Custom(target) => assert_eq!((target.provider.as_str(), target.model.as_str()), ("acme", "m1")),
        r => panic!("expected Custom, got {r:?}"),
    }
}

#[test]
fn route_moda_plain_name() {
    let s = Settings::default(); // 沒有定義任何自訂供應商
    match super::route(&s, "m1").unwrap() {
        Route::Moda(name) => assert_eq!(name, "m1"),
        r => panic!("expected Moda, got {r:?}"),
    }
}

#[test]
fn route_moda_prefix_with_custom_defined() {
    let s = with_acme(); // 已定義 acme，moda/m1 的 m1 屬於 moda
    match super::route(&s, "moda/m1").unwrap() {
        Route::Moda(name) => assert_eq!(name, "m1"),
        r => panic!("expected Moda, got {r:?}"),
    }
}

#[test]
fn route_custom_model_hash_is_error() {
    let s = with_acme();
    let err = super::route(&s, "acme/m1#high").unwrap_err();
    assert!(err.contains("#"), "{err}");
}

#[test]
fn route_disabled_supplier_lists_reason() {
    let mut s = with_acme();
    s.providers_disabled.insert("acme".into(), "baseURL 無效".into());
    match super::route(&s, "acme/m1").unwrap() {
        Route::Unavailable(u) => {
            assert!(u.reason.contains("acme"));
            assert!(u.reason.contains("is disabled"));
            assert!(u.reason.contains("baseURL 無效"));
        }
        r => panic!("expected Unavailable, got {r:?}"),
    }
}

/// model_for：自訂供應商用自己的用戶端，名稱是完整的 `provider/model`；不能就地換模型。
#[test]
fn model_for_custom_keeps_the_full_name() {
    let s = with_acme();
    let m = super::model_for(&s, "acme/m1", |_| panic!("不得建立 moda 的用戶端"));
    assert_eq!(m.model_name().as_deref(), Some("acme/m1"));
    assert!(m.with_model("x").is_none());
}

/// 停用的供應商回錯誤，不改用 moda。
#[tokio::test]
async fn model_for_disabled_is_an_error() {
    let mut s = with_acme();
    s.providers_disabled.insert("acme".into(), "baseURL 無效".into());
    let m = super::model_for(&s, "acme/m1", |_| panic!("不得建立 moda 的用戶端"));
    let err = m.generate("hi", None).await.unwrap_err().to_string();
    assert!(err.contains("provider 'acme' is disabled: baseURL 無效"), "{err}");
}

/// model_for：resolve_provider 錯誤也回 UnsupportedModel，錯誤文字原文。
#[tokio::test]
async fn model_for_route_error_is_unsupported() {
    let s = with_acme();
    let m = super::model_for(&s, "acme/m1#high", |name| {
        Arc::new(super::anthropic(&s, name))
    });
    let err = m.generate("hi", None).await.unwrap_err().to_string();
    assert!(err.contains("#"), "{err}");
}

/// switch：moda 對 moda 用 with_model；moda 對自訂供應商建立其用戶端；自訂對 moda 重新建立。
#[test]
fn switch_moda_to_moda() {
    let s = Settings::default();
    let session: Arc<dyn Model> = Arc::new(super::moda(&s));
    let switched = super::switch(&session, &s, "m2").unwrap();
    assert_eq!(switched.model_name().as_deref(), Some("m2"));
}

#[test]
fn switch_moda_to_custom() {
    let s = with_acme();
    let session: Arc<dyn Model> = Arc::new(super::moda(&s));
    assert_eq!(
        super::switch(&session, &s, "acme/m1")
            .unwrap()
            .model_name()
            .as_deref(),
        Some("acme/m1")
    );
}

#[test]
fn switch_custom_to_moda() {
    let s = with_acme();
    let session: Arc<dyn Model> = super::model_for(&s, "acme/m1", |_| panic!("不得建立 moda 的用戶端"));
    let switched = super::switch(&session, &s, "m2").unwrap();
    assert_eq!(switched.model_name().as_deref(), Some("m2"));
}

#[test]
fn switch_model_hash_is_none() {
    let s = with_acme();
    let session: Arc<dyn Model> = Arc::new(super::moda(&s));
    assert!(super::switch(&session, &s, "acme/m1#high").is_none());
}

/// destination_notice：只有換供應商時才回說明；只含主機，不含路徑與金鑰。
#[test]
fn destination_notice_only_when_the_provider_changes() {
    let s = with_acme();
    let acme_host = endpoint_host("http://acme.test/v1");

    // moda → acme/m1：換供應商，回說明。
    let notice = super::destination_notice(&s, "m1", "acme/m1").unwrap();
    assert_eq!(
        notice,
        format!("notice: the conversation is now sent to provider 'acme' ({acme_host})")
    );

    // acme/m1 → m2：換回 moda；不含空 ()，且含 endpoint_host(&s.endpoint().url)。
    let notice = super::destination_notice(&s, "acme/m1", "m2").unwrap();
    assert!(!notice.contains("()"), "{notice}");
    assert!(
        notice.contains(&format!(
            "notice: the conversation is now sent to provider 'moda' ({})",
            endpoint_host(&s.endpoint().url)
        )),
        "{notice}"
    );

    // 同一供應商內：None。
    assert!(super::destination_notice(&s, "m1", "m2").is_none());
    assert!(super::destination_notice(&s, "acme/m1", "acme/m2").is_none());

    // 沒有自訂供應商：None。
    let s0 = Settings::default();
    assert!(super::destination_notice(&s0, "m1", "acme/m1").is_none());
}

/// D-411：複製出的用戶端保留把關；三種協定都在送出前回錯。
#[tokio::test]
async fn d411_copies_keep_the_gate() {
    use oh_my_moda_model::traits::Model;
    let mut settings = oh_my_moda_config::settings::Settings::default();
    let provider = serde_json::from_value(serde_json::json!({"baseURL": "http://127.0.0.1:9/v1"})).unwrap();
    settings.providers.insert("acme".to_string(), provider);
    settings.model_policy.denied = vec!["m1".to_string()];
    let anthropic = super::anthropic(&settings, "ok".to_string());
    let moda = super::moda_with_model(&settings, Some("ok".to_string()));
    let custom = super::model_for(&settings, "acme/m1", |_| unreachable!());
    let copies = [
        anthropic.with_model("m1").unwrap(),
        anthropic.with_model("moda/m1").unwrap().with_fallback_next().unwrap(),
        moda.with_model("m1").unwrap(),
        custom.with_fallback_next().unwrap(),
    ];
    for model in copies {
        let error = model.generate("hi", None).await.unwrap_err().to_string();
        assert!(error.contains("deniedModels"), "{error}");
    }
}
