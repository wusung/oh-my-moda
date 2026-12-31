use super::*;

#[test]
fn sa050_flag_or_either_variable_set_to_one_enables() {
    let only = |name: &'static str, value: &'static str| {
        move |asked: &str| (asked == name).then(|| value.to_string())
    };
    assert!(!requested(false, |_| None));
    assert!(requested(true, |_| None));
    for name in VARS {
        assert!(requested(false, only(name, "1")), "{name}");
        assert!(!requested(false, only(name, "0")), "{name}");
        assert!(requested(true, only(name, "0")), "旗標優先於 {name}=0");
    }
}
