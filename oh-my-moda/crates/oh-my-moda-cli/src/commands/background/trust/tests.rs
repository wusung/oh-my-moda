use super::*;

fn argv(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn flag_after_double_dash_is_prompt_text() {
    assert!(recorded(&argv(&["-p", FLAG, "hi"])));
    assert!(!recorded(&argv(&["-p", "--", FLAG])));
    let mut args = argv(&[FLAG, "-p", "--", FLAG]);
    forget(&mut args);
    assert_eq!(args, argv(&["-p", "--", FLAG]));
}
