//! AC-292-11：OpenAI 相容路徑、分類器、subagent 都經同一個檢查。
//! 資料夾不存在、金鑰由設定提供，因此不讀真實 HOME；被拒絕時不會解析主機名稱或連線。

use crate::classifier::Classifier;
use oh_my_moda_config::settings::Settings;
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
    let classifier = Classifier::new(&s, Some("moda")).unwrap();
    assert_blocked(classifier.model.as_ref()).await;
}
