use super::*;

#[test]
fn well_known_urls_insert_path_then_root() {
    let base = Url::parse("https://mcp.example.com/v1/mcp/?q=1").unwrap();
    let urls: Vec<String> = well_known_urls(&base, "oauth-protected-resource")
        .iter()
        .map(Url::to_string)
        .collect();
    assert_eq!(
        urls,
        vec![
            "https://mcp.example.com/.well-known/oauth-protected-resource/v1/mcp",
            "https://mcp.example.com/.well-known/oauth-protected-resource",
        ]
    );
}

#[test]
fn well_known_urls_root_only_without_path() {
    let base = Url::parse("http://127.0.0.1:9000").unwrap();
    let urls = well_known_urls(&base, "oauth-authorization-server");
    assert_eq!(urls.len(), 1);
    assert_eq!(urls[0].as_str(), "http://127.0.0.1:9000/.well-known/oauth-authorization-server");
}
