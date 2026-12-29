use super::*;

fn parsed(lines: &[&str]) -> Result<HeaderMap, InvalidHeader> {
    let newline = char::from(10).to_string();
    to_map("OMMD_CUSTOM_HEADERS", &split(&lines.join(&newline)).0)
}

fn request() -> RequestBuilder {
    crate::tls::model_client().get("http://127.0.0.1:9/v1/models")
}

fn values(request: RequestBuilder, name: &str) -> Vec<String> {
    let request = request.build().unwrap();
    request.headers().get_all(name).iter().map(|v| v.to_str().unwrap().to_string()).collect()
}

/// H1、H4、H5。
#[test]
fn lines_are_split_at_the_first_colon_and_the_last_value_wins() {
    let map = parsed(&["X-One: 1", "", "  X-Two :  a: b ", "no colon", "x-one: 2", "Content-Length: 3"]).unwrap();
    assert_eq!(map.len(), 2);
    assert_eq!(map["x-one"], "2");
    assert_eq!(map["x-two"], "a: b");
    let newline = char::from(10).to_string();
    assert_eq!(split(&["X-One: 1", "", "no colon"].join(&newline)).1, [3]);
}

/// H6、H7：指出第幾個與位置，不含名稱與值。
#[test]
fn invalid_content_is_reported_without_the_name_or_value() {
    let message = |lines: &[&str]| parsed(lines).unwrap_err().to_string();
    let value = message(&["X-One: 1", "X-Two: ab“c"]);
    assert!(value.contains("OMMD_CUSTOM_HEADERS: the value of header 2 of 2 ") && value.contains("position 3"), "{value}");
    assert!(!value.contains("X-Two") && !value.contains("x-two") && !value.contains("ab"), "{value}");
    let name = message(&["X Bad: 1"]);
    assert!(name.contains("the name of header 1 of 1 ") && name.contains("position 2"), "{name}");
    assert!(message(&[": 1"]).contains("the name of header 1 of 1 is empty"));
}

/// H2、H3、H9、H10：已有的 `Authorization` 保留，其他同名標頭被取代，每個名稱只有一個。
#[test]
fn own_authorization_is_kept_and_other_headers_are_replaced() {
    let custom = parsed(&["Authorization: Bearer Z", "x-api-key: K", "anthropic-version: 1999-01-01"]).unwrap();
    let bearer = || merge(request().header("Authorization", "Bearer own"), &custom).unwrap();
    assert_eq!(values(bearer(), "authorization"), ["Bearer own"]);
    assert_eq!(values(bearer(), "x-api-key"), ["K"]);
    let key = || merge(request().header("x-api-key", "own").header("anthropic-version", "2023-06-01"), &custom).unwrap();
    assert_eq!(values(key(), "authorization"), ["Bearer Z"]);
    assert_eq!(values(key(), "x-api-key"), ["K"]);
    assert_eq!(values(key(), "anthropic-version"), ["1999-01-01"]);
}
