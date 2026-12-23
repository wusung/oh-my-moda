use super::*;

fn row(name: &str, len: usize, builtin: bool) -> Row {
    Row { name: name.to_string(), description: Some("字".repeat(len)), builtin }
}

fn described(text: &str) -> Vec<&str> {
    text.lines().filter(|l| l.contains(": ") && l.starts_with("- ")).map(|l| &l[2..3]).collect()
}

#[test]
fn everything_is_kept_up_to_the_exact_budget() {
    let rows = [row("a", 10, false), row("b", 10, false)];
    let full = render(&rows, |_| true).chars().count();
    assert!(fit(&rows, full).over_budget.is_none());
    let over = fit(&rows, full - 1);
    assert_eq!(over.over_budget, Some(full));
    assert_eq!(described(&over.text), ["a"]);
    assert!(over.text.ends_with("\n- b"));
}

/// AC-291-06：ommd 目前沒有內建技能，以注入的項目驗證描述一律保留。
#[test]
fn builtin_descriptions_survive_any_budget() {
    let rows = [row("a", 100, false), row("b", 5, false), row("c", 300, true)];
    let tiny = fit(&rows, 1).text;
    assert_eq!(described(&tiny), ["c"]);
    assert!(tiny.contains("\n- a\n- b\n- c: "));
    // 放不下的略過，後面較短的仍可放入。
    let names_and_builtin = tiny.chars().count();
    let some = fit(&rows, names_and_builtin + 10).text;
    assert_eq!(described(&some), ["b", "c"]);
    assert!(some.chars().count() <= names_and_builtin + 10);
}
