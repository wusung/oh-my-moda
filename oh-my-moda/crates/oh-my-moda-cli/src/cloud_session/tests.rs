use super::*;

const ID: &str = "75c1cee2-0ee3-4adc-86a9-e4e84c3d66b7";

fn store() -> (tempfile::TempDir, SessionStore) {
    let dir = tempfile::tempdir().unwrap();
    let store = SessionStore::new(dir.path().to_path_buf());
    (dir, store)
}

#[test]
fn description_is_new_session() {
    assert_eq!(parse_cloud_arg("test session").unwrap(), CloudTarget::New("test session".into()));
}

#[test]
fn uuid_is_attach_id() {
    assert_eq!(parse_cloud_arg(ID).unwrap(), CloudTarget::AttachId(Uuid::parse_str(ID).unwrap()));
}

#[test]
fn claude_url_yields_embedded_id() {
    let id = Uuid::parse_str(ID).unwrap();
    for url in [
        format!("https://claude.ai/code/{ID}"),
        format!("https://claude.ai/code/{ID}/"),
        format!("https://claude.ai/code/{ID}?tab=1#x"),
    ] {
        assert_eq!(parse_cloud_url(&url).unwrap(), id, "{url}");
    }
}

// AC-103-04: 非 claude.ai 網域、空 ID、格式不符、多餘路徑、http、空引數都報錯（exit 2）。
#[test]
fn invalid_urls_and_empty_arg_are_usage_errors() {
    for bad in [
        "https://example.com/not-a-cloud-session",
        "https://claude.ai/code/",
        "https://claude.ai/code/abc123",
        "https://claude.ai/code/x/y",
        "http://claude.ai/code/75c1cee2-0ee3-4adc-86a9-e4e84c3d66b7",
        "https://claude.ai.evil.com/code/75c1cee2-0ee3-4adc-86a9-e4e84c3d66b7",
        "   ",
    ] {
        let err = parse_cloud_arg(bad).unwrap_err();
        assert_eq!(err.exit_code, 2, "{bad}: {}", err.message);
        assert!(!err.message.is_empty());
    }
}

// AC-103-03: URL 附加既有會話，回傳 URL 內的 ID、不新建。
#[test]
fn url_attaches_existing_session() {
    let (_d, store) = store();
    let id = Uuid::parse_str(ID).unwrap();
    store.load_or_create(id).unwrap();
    let got = resolve_cloud_session(&store, &format!("https://claude.ai/code/{ID}")).unwrap();
    assert_eq!(got, CloudSession { id, created: false });
}

// AC-103-04: 不存在的 ID／URL 報錯（exit 1），且不建立會話檔。
#[test]
fn missing_session_is_error_and_not_created() {
    let (_d, store) = store();
    let id = Uuid::parse_str(ID).unwrap();
    for arg in [ID.to_string(), format!("https://claude.ai/code/{ID}")] {
        let err = resolve_cloud_session(&store, &arg).unwrap_err();
        assert_eq!(err.exit_code, 1, "{arg}");
        assert!(err.message.contains(ID), "{}", err.message);
    }
    assert!(!store.record_exists(&id));
}

// AC-103-01: 說明文字建立新會話。
#[test]
fn description_creates_session() {
    let (_d, store) = store();
    let got = resolve_cloud_session(&store, "test session").unwrap();
    assert!(got.created);
    assert!(store.record_exists(&got.id));
}
