use super::*;

fn limit(ms: u64) -> Result<Option<ApiTimeout>, ()> {
    Ok(Some(ApiTimeout::Limit(Duration::from_millis(ms))))
}

#[test]
fn parses_milliseconds() {
    assert_eq!(parse("2000"), limit(2000));
    assert_eq!(parse(" 2000 "), limit(2000));
    assert_eq!(parse("0"), Ok(Some(ApiTimeout::Unlimited)));
    assert_eq!(parse(""), Ok(None));
    assert_eq!(parse("2147483648"), limit(MAX_MS));
    assert_eq!(parse("99999999999999999999999"), limit(MAX_MS));
    for invalid in ["abc", "-1", "+1", "1.5", "10s"] {
        assert_eq!(parse(invalid), Err(()), "{invalid}");
    }
}

/// `0` 時非串流請求仍有 300 秒上限。
#[test]
fn non_streaming_cap() {
    assert_eq!(ApiTimeout::Unlimited.non_streaming(), Duration::from_secs(300));
    assert_eq!(ApiTimeout::Limit(Duration::from_secs(400)).non_streaming(), Duration::from_secs(400));
}
