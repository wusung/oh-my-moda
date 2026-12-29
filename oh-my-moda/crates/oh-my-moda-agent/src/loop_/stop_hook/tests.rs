use super::{cap, shorten};

#[test]
fn the_cap_accepts_only_positive_integers() {
    let one = |name: &'static str, value: &'static str| move |n: &str| (n == name).then(|| value.to_string());
    assert_eq!(cap(|_| None), 8);
    assert_eq!(cap(one("CLAUDE_CODE_STOP_HOOK_BLOCK_CAP", " 3 ")), 3);
    for bad in ["0", "-1", "x", ""] {
        assert_eq!(cap(one("CLAUDE_CODE_STOP_HOOK_BLOCK_CAP", bad)), 8, "{bad:?}");
    }
    assert_eq!(cap(|n| Some(if n.starts_with("OMMD_") { "5" } else { "3" }.to_string())), 5);
}

#[test]
fn long_context_becomes_a_preview() {
    let exact = "字".repeat(10_000);
    assert_eq!(shorten(&exact), exact);
    let long = shorten(&format!("{exact}尾"));
    assert!(long.contains("10001 characters") && long.ends_with(&"字".repeat(2_000)) && !long.contains('尾'));
}
