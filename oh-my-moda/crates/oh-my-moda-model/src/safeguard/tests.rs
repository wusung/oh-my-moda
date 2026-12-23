use super::*;

#[test]
fn is_safeguard_signal_detects_cryptanalysis_in_error() {
    let err = anyhow::anyhow!(
        "model endpoint mock.local returned HTTP 403: cryptanalysis flagged"
    );
    assert!(is_safeguard_signal(&err));
}

#[test]
fn is_safeguard_signal_detects_cryptanalysis_in_chain_cause() {
    let cause = anyhow::anyhow!("cryptanalysis flagged: message refused");
    let err = anyhow::anyhow!("request failed: {}", cause);
    assert!(is_safeguard_signal(&err));
}

#[test]
fn is_safeguard_signal_ignores_plain_error_without_cryptanalysis() {
    let err = anyhow::anyhow!("model endpoint mock.local returned HTTP 403: SECRET-BODY");
    assert!(!is_safeguard_signal(&err));
}

#[test]
fn is_safeguard_signal_ignores_http_status_alone() {
    let err = anyhow::Error::new(crate::error::HttpStatusError {
        host: "mock.local".to_string(),
        status: 403,
        snippet: "forbidden".to_string(), hints: Default::default(), detail: Default::default(),
    });
    assert!(!is_safeguard_signal(&err));
}

#[test]
fn alternative_model_maps_fable_and_opus() {
    assert_eq!(
        alternative_model("Fable 5.2"),
        Some("Fable 5.1".to_string())
    );
    assert_eq!(
        alternative_model("Opus 5.5"),
        Some("Opus 5".to_string())
    );
    assert_eq!(alternative_model("Fable 5.1"), None);
    assert_eq!(alternative_model("Opus 5"), None);
    assert_eq!(alternative_model("Sonnet 5.5"), None);
    assert_eq!(alternative_model("Fable 5.2 "), None); // 不做容錯比對
}

#[test]
fn format_switch_notice_is_single_line_without_message_content() {
    let notice = format_switch_notice("Fable 5.2", "Fable 5.1");
    assert_eq!(
        notice,
        "notice: model-safeguard-switch from=Fable 5.2 to=Fable 5.1"
    );
    assert!(!notice.contains('\n'));
}
