use super::*;
use crate::settings::ProviderSettings;

fn settings(id: &str, var: &str) -> Settings {
    let mut settings = Settings::default();
    settings.providers.insert(id.to_string(), ProviderSettings { env: vec![var.to_string()], ..Default::default() });
    settings
}

/// 後來登記的也有效，先前登記的不會被取代。
#[test]
fn later_registrations_add_names() {
    register(&settings("a", "D330_REG_FIRST"));
    assert!(is_supplier_key("D330_REG_FIRST") && !is_supplier_key("D330_REG_SECOND"));
    register(&settings("b", "D330_REG_SECOND"));
    assert!(is_supplier_key("D330_REG_FIRST") && is_supplier_key("d330_reg_second"));
}
