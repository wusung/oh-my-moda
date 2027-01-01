use super::*;
use crate::settings::provider::url_check::check_base_url;

/// T2：正式快照逐筆檢查網址、數值與協定。
#[test]
fn snapshot_values_are_usable() {
    let catalog = parse(&text()).expect("快照可解析");
    assert!(!catalog.meta.date.is_empty() && catalog.meta.sha256.len() == 64);
    assert!(catalog.providers.len() > 200, "{}", catalog.providers.len());
    for p in &catalog.providers {
        assert_eq!(check_base_url(&p.base_url), Ok(()), "{}", p.id);
        assert!(["chat-completions", "responses"].contains(&p.api.as_str()), "{}: {}", p.id, p.api);
        for (id, m) in &p.models {
            assert!(m.context != Some(0) && m.output != Some(0), "{}/{id}", p.id);
            let prices = m.price.iter().chain(m.tiers.iter().map(|t| &t.1)).flatten().flatten();
            assert!(prices.into_iter().all(|v| v.is_finite() && *v >= 0.0), "{}/{id}", p.id);
        }
    }
}

#[test]
fn numbers_outside_the_expected_types_are_rejected() {
    for field in [r#""context":4294967296"#, r#""output":-1"#, r#""price":[1e999,1,null,null]"#] {
        let line = format!(
            r#"{{"id":"a","name":"A","group":"cloud","verified":true,"baseURL":"https://a.test","api":"responses","doc":"https://a.test","env":[],"models":[{{"id":"m",{field}}}]}}"#
        );
        assert!(serde_json::from_str::<Provider>(&line).is_err(), "{field}");
    }
}
