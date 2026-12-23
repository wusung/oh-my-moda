use super::*;

/// （輸入, 過濾後）
const CASES: [(&str, &str); 25] = [
    ("a\x1b]0;標題\x07b", "ab"),
    ("a\x1b]0;title\x1b\\b", "ab"),
    ("a\x1b]52;c;RDE4MQ==\x07b", "ab"),
    ("a\u{9d}0;title\u{9c}b", "ab"),
    ("a\x1bP1$qm\x1b\\b", "ab"),
    ("a\x1b_apc\x1b\\\x1b^pm\x1b\\\x1bXsos\x1b\\b", "ab"),
    ("a\x1b[2J\x1b[3J\x1b[1;1Hb", "ab"),
    ("a\x1b[?1049h\x1b[>4;2mb", "ab"),
    ("a\u{9b}31mb", "ab"),
    ("a\x1bc\x1b7\x1b(B\x1b#8b", "ab"),
    ("a\rb\x08\x07\0\x7f\u{85}c", "abc"),
    ("a\r\nb\r\n", "a\nb\n"),
    ("a\tb\nc", "a\tb\nc"),
    ("a\u{202e}b\u{2066}c", "abc"),
    // 不完整或中斷的序列
    ("a\x1b", "a"),
    ("a\x1b[", "a"),
    ("a\x1b]0;title", "a"),
    ("a\x1b]0;title\nb", "a\nb"),
    ("a\x1b]0;title\r\nb", "a\nb"),
    ("a\x1b[3\nb", "a\nb"),
    ("a\x1b]0;x\x18b", "ab"),
    ("a\x1b]0;x\x1b[2Jb", "ab"),
    ("a\x1b[\x082Jb", "ab"),
    ("a\x1b中\x1b[3文", "a中文"),
    ("a\x1b\x1b[2Jb", "ab"),
];

#[test]
fn sequences_are_removed_whole() {
    for (text, want) in CASES {
        assert_eq!(strip_terminal_controls(text), want, "{text:?}");
    }
}

#[test]
fn ordinary_text_is_unchanged() {
    for text in ["ls -la\n\tx", "中文，全形！", "👩\u{200d}👩\u{200d}👧 ❤\u{fe0f} ✅ é", "]0;標題 [2J", r"\x1b[2J"] {
        assert_eq!(strip_terminal_controls(text), text);
    }
}

/// 切在任何位置（位元組輸入時包含字元中間），結果都與整段輸入相同。
#[test]
fn splitting_anywhere_gives_the_same_result() {
    let all: String = CASES.iter().map(|(text, _)| format!("{text}\n中👩\u{200d}👧")).collect();
    for text in CASES.iter().map(|(text, _)| *text).chain([all.as_str()]) {
        let want = strip_terminal_controls(text);
        for at in 0..=text.len() {
            let mut filter = TerminalFilter::default();
            let (head, tail) = text.as_bytes().split_at(at);
            assert_eq!(filter.push_bytes(head) + &filter.push_bytes(tail), want, "{text:?} 切在 {at}");
            if let Some((head, tail)) = text.split_at_checked(at) {
                let mut filter = TerminalFilter::default();
                assert_eq!(filter.push(head) + &filter.push(tail), want, "{text:?} 切在 {at}");
            }
        }
        let mut filter = TerminalFilter::default();
        assert_eq!(text.bytes().map(|b| filter.push_bytes(&[b])).collect::<String>(), want, "{text:?} 逐位元組");
    }
}

#[test]
fn invalid_utf8_is_replaced() {
    let mut filter = TerminalFilter::default();
    assert_eq!(filter.push_bytes(b"a\xff\x9b2Jb"), "a\u{fffd}\u{fffd}2Jb");
    assert_eq!(filter.push_bytes(b"\xe4\xb8"), "");
    assert_eq!(filter.push_bytes(b"x"), "\u{fffd}x");
}

/// 未結束的序列不會吞掉後面所有文字，且超過上限後也不會漏出控制字元。
#[test]
fn unterminated_sequences_are_bounded() {
    let osc = format!("\x1b]52;{}", "A".repeat(MAX_STRING * 2));
    let shown = strip_terminal_controls(&format!("{osc}\x07結尾"));
    assert!(shown.len() < osc.len() - MAX_STRING + 10 && shown.ends_with("A結尾"), "{}", shown.len());
    let csi = strip_terminal_controls(&format!("\x1b[{}m", "1".repeat(MAX_CSI + 3)));
    assert_eq!(csi, "111m");
}

#[test]
fn only_terminals_are_filtered() {
    assert_eq!(filter_if(true, "a\x1b[2Jb"), "ab");
    assert_eq!(filter_if(false, "a\x1b[2Jb\r\n"), "a\x1b[2Jb\r\n");
}
