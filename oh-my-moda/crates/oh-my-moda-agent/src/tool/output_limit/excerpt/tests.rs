use super::*;
use std::path::PathBuf;

#[test]
fn chars_are_never_split() {
    let text = "中a文é";
    assert_eq!((first_chars(text, 1), first_chars(text, 3), first_chars(text, 9)), ("中", "中a文", text));
    assert_eq!((last_chars(text, 0), last_chars(text, 2), last_chars(text, 4), last_chars(text, 9)), ("", "文é", text, text));
}

#[test]
fn threshold_and_removed_count() {
    assert_eq!(head_and_tail(&"中".repeat(11_000)), None);
    let text = format!("{}{}{}", "頭".repeat(5_000), "x".repeat(1_001), "尾".repeat(5_000));
    let expected = format!("{}\n\n... [1001 characters truncated] ...\n\n{}", "頭".repeat(5_000), "尾".repeat(5_000));
    assert_eq!(head_and_tail(&text), Some(expected));
}

#[test]
fn partly_saved_output_is_not_called_full() {
    let mut saved = Saved { path: PathBuf::from("/s/f.txt"), total_bytes: 3 << 30, stored_bytes: 64 << 20 };
    let text = saved_message(&saved, "abc", 2);
    assert_eq!(text, "Output too large (3.0GB). Only the first 64.0MB was saved to: /s/f.txt\n\nPreview (first 2KB):\nab\n...");
    saved.stored_bytes = saved.total_bytes;
    assert!(saved_message(&saved, "abc", 2).contains(". Full output saved to: /s/f.txt\n"));
}

/// 上限調低時，摘錄仍短於完整輸出。
#[test]
fn unsaved_excerpt_fits_a_low_limit() {
    let output = "a".repeat(6_000);
    let text = unsaved_message(6_000, 6_000, &"disk full", &output, &output, 4_000);
    assert!(text.contains("could not be saved (disk full)") && text.contains("[2000 characters truncated]"), "{text}");
    assert_eq!(text.matches("aa").count(), 2_000);
}
