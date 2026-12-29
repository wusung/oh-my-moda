use super::*;

#[test]
fn a_valid_text_becomes_exactly_that_rule() {
    for text in ["./mytool x", "./mytool x *", "git commit -m \"a (b)\"", "echo 中文 *"] {
        assert_eq!(typed_rule(text), Ok(format!("Bash({text})")));
    }
    assert_eq!(typed_rule("  ls -l "), Ok("Bash(ls -l)".to_string()));
}

/// 不得藉由括號或引號結束這條規則、產生別的規則。
#[test]
fn a_text_that_ends_the_rule_early_is_refused() {
    for text in ["a), Read(/**", "a) b", "a)", "a(", "./mytool \"x", "a\\", ""] {
        assert!(typed_rule(text).is_err(), "{text:?} → {:?}", typed_rule(text));
    }
}

/// 畫面上看不出來的字元；對照：去掉之後可以存。
#[test]
fn hidden_characters_are_refused() {
    for hidden in ['\u{202e}', '\u{2066}', '\u{200b}', '\u{feff}', '\n', '\t', '\x1b', '\u{85}'] {
        let reason = typed_rule(&format!("./mytool{hidden}x")).map_err(|e| e.contains("看不見"));
        // Tab 與換行不在隱藏字元內，由規則語法的控制字元檢查拒絕。
        assert!(reason == Err(true) || (matches!(hidden, '\n' | '\t') && reason.is_err()), "{hidden:?} → {reason:?}");
    }
    assert!(typed_rule("./mytoolx").is_ok());
}
