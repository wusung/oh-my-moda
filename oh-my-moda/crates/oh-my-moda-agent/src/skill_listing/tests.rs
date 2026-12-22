use super::*;

fn row(description: &str) -> Vec<Row> {
    vec![Row { name: "a".into(), description: Some(description.into()), builtin: false }]
}

#[test]
fn cache_follows_skills_and_budget() {
    let cache = ListingCache::default();
    let first = cache.render(row("one"), 8000);
    assert!(first.ends_with("\n\n- a: one"));
    assert_eq!(cache.render(row("one"), 8000), first);
    assert!(cache.render(row("two"), 8000).ends_with("- a: two"));
    assert!(cache.render(row("two"), 10).ends_with("- a"));
}
