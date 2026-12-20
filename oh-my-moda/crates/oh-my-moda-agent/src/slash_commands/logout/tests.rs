use super::*;

#[test]
fn logout_messages_are_idempotent_and_hint_login() {
    assert_eq!(message(None, Ok(0)), "已是登出狀態");
    assert!(message(None, Ok(1)).contains("已登出全部提供者"));
    assert!(message(Some("moda"), Ok(1)).contains("/login"));
    assert!(message(None, Err(anyhow::anyhow!("x"))).starts_with("登出失敗"));
}
