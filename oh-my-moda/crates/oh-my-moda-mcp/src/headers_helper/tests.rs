use super::*;

#[tokio::test]
async fn runs_helper_and_parses_json_object() {
    let out = run(
        "echo '{\"A\": \"1\", \"B\": \"2\"}'",
        &std::env::temp_dir(),
        &[],
        &[],
    )
    .await
    .unwrap();
    assert_eq!(out.headers.get("A"), Some(&"1".to_string()));
    assert_eq!(out.headers.get("B"), Some(&"2".to_string()));
}

#[tokio::test]
async fn helper_output_is_not_json_object() {
    let err = run("echo 'not json'", &std::env::temp_dir(), &[], &[]).await.unwrap_err();
    assert_eq!(err.kind, HelperErrorKind::NotJsonObject);
}

#[tokio::test]
async fn helper_value_is_not_string() {
    let err = run("echo '{\"A\": 1}'", &std::env::temp_dir(), &[], &[])
        .await
        .unwrap_err();
    assert_eq!(err.kind, HelperErrorKind::ValueNotString);
}

#[tokio::test]
async fn helper_non_zero_exit() {
    let err = run("echo '{\"A\": \"1\"}' && exit 3", &std::env::temp_dir(), &[], &[])
        .await
        .unwrap_err();
    assert_eq!(err.kind, HelperErrorKind::NonZeroExit);
}

#[tokio::test]
async fn helper_empty_output() {
    let err = run("echo -n ''", &std::env::temp_dir(), &[], &[])
        .await
        .unwrap_err();
    assert_eq!(err.kind, HelperErrorKind::EmptyOutput);
}

#[tokio::test]
async fn helper_receives_extra_env() {
    // 驗證 extra_env 傳遞給子行程：只有變數正確時才印出 JSON。
    let script = "test \"$CLAUDE_CODE_MCP_SERVER_NAME\" = myserver && echo '{\"X\": \"ok\"}'";
    let out = run(script, &std::env::temp_dir(), &[("CLAUDE_CODE_MCP_SERVER_NAME".to_string(), "myserver".to_string())], &[])
        .await
        .unwrap();
    assert_eq!(out.headers.get("X"), Some(&"ok".to_string()));
}

#[tokio::test]
async fn helper_start_failed() {
    // `sh -c` 本身可啟動，但內部命令不存在 → 結束碼非 0。
    let err = run("nonexistent-command-xyz-12345", &std::env::temp_dir(), &[], &[])
        .await
        .unwrap_err();
    assert_eq!(err.kind, HelperErrorKind::NonZeroExit);
}

#[tokio::test]
async fn merge_headers_helper_overrides_static() {
    let mut static_headers = std::collections::BTreeMap::new();
    static_headers.insert("X-Static".to_string(), "static".to_string());
    static_headers.insert("Authorization".to_string(), "Bearer STATIC".to_string());

    let mut helper_headers = std::collections::BTreeMap::new();
    helper_headers.insert("Authorization".to_string(), "Bearer DYN".to_string());
    helper_headers.insert("X-Dyn".to_string(), "dyn".to_string());

    let merged = merge_headers(&static_headers, &helper_headers);
    assert_eq!(merged.get("Authorization"), Some(&"Bearer DYN".to_string()));
    assert_eq!(merged.get("X-Static"), Some(&"static".to_string()));
    assert_eq!(merged.get("X-Dyn"), Some(&"dyn".to_string()));
    assert_eq!(merged.len(), 3);
}

#[tokio::test]
async fn merge_headers_case_insensitive_override() {
    let mut static_headers = std::collections::BTreeMap::new();
    static_headers.insert("Authorization".to_string(), "Bearer STATIC".to_string());

    let mut helper_headers = std::collections::BTreeMap::new();
    helper_headers.insert("authorization".to_string(), "Bearer DYN".to_string());

    let merged = merge_headers(&static_headers, &helper_headers);
    // Helper 的名稱 casing 為準；不分大小寫時不併成兩個值。
    assert_eq!(merged.get("authorization"), Some(&"Bearer DYN".to_string()));
    assert_eq!(merged.get("Authorization"), None);
    assert_eq!(merged.len(), 1);
}

#[tokio::test]
async fn merge_headers_reserved_not_overridden() {
    let mut static_headers = std::collections::BTreeMap::new();
    static_headers.insert("Host".to_string(), "static.example.com".to_string());

    let mut helper_headers = std::collections::BTreeMap::new();
    helper_headers.insert("Host".to_string(), "helper.example.com".to_string());

    let merged = merge_headers(&static_headers, &helper_headers);
    assert_eq!(merged.get("Host"), Some(&"static.example.com".to_string()));
}

#[tokio::test]
async fn merge_headers_mcp_param_not_overridden() {
    let mut static_headers = std::collections::BTreeMap::new();
    static_headers.insert("mcp-param-foo".to_string(), "static".to_string());

    let mut helper_headers = std::collections::BTreeMap::new();
    helper_headers.insert("MCP-PARAM-FOO".to_string(), "helper".to_string());

    let merged = merge_headers(&static_headers, &helper_headers);
    assert_eq!(merged.get("mcp-param-foo"), Some(&"static".to_string()));
}

#[tokio::test]
#[cfg(unix)]
async fn helper_timeout() {
    let start = std::time::Instant::now();
    let err = run("sleep 30", &std::env::temp_dir(), &[], &[]).await.unwrap_err();
    let elapsed = start.elapsed();
    assert_eq!(err.kind, HelperErrorKind::Timeout);
    assert!(elapsed < Duration::from_secs(20), "elapsed={:?}", elapsed);
    assert!(elapsed >= Duration::from_secs(9));
}
