use super::*;
use console::measure_text_width;

fn show(items: &[&str], width: usize, max: usize) -> Vec<String> {
    let items: Vec<String> = items.iter().map(|s| s.to_string()).collect();
    rows(&items, width, max, ColorDepth::None)
}

#[test]
fn everything_fits() {
    assert!(show(&[], 40, 9).is_empty());
    assert_eq!(show(&["m1", "a\nb"], 40, 9), ["❯ m1", "❯ a", "  b", QUEUED]);
    assert_eq!(show(&["0123456789"], 10, 9), ["❯ 0123456", "  789", QUEUED]);
}

#[test]
fn newest_items_win_and_the_count_is_exact() {
    let items = ["a", "b", "c", "d"];
    assert_eq!(show(&items, 40, 4), ["  … +2 more queued", "❯ c", "❯ d", QUEUED]);
    assert_eq!(show(&items, 40, 3), ["  … +3 more queued", "❯ d", QUEUED]);
    assert_eq!(show(&items, 40, 2), ["❯ d", QUEUED]);
    assert_eq!(show(&items, 40, 1), [QUEUED]);
    assert!(show(&items, 40, 0).is_empty());
}

#[test]
fn a_long_newest_item_is_cut() {
    let long = "中".repeat(40);
    let got = show(&["a", &long], 20, 4);
    assert_eq!(got, ["  … +1 more queued".to_string(), format!("❯ {}", "中".repeat(8)), format!("  {}…", "中".repeat(8)), QUEUED.into()]);
    for width in 20..90 {
        for max in 0..12 {
            let rows = show(&["x", &long, &long, "y"], width, max);
            assert!(rows.len() <= max && rows.iter().all(|r| measure_text_width(r) <= width), "{width} {max} {rows:?}");
        }
    }
}
