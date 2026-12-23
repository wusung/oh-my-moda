use super::*;

fn file(content: &[u8]) -> tempfile::NamedTempFile {
    let f = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(f.path(), content).unwrap();
    f
}

#[test]
fn env_value_accepts_only_positive_integers() {
    assert_eq!(parse_max_tokens(Some("40000")), 40_000);
    assert_eq!(parse_max_tokens(Some(" 7 ")), 7);
    for bad in [None, Some(""), Some("0"), Some("-5"), Some("1.5"), Some("abc")] {
        assert_eq!(parse_max_tokens(bad), DEFAULT_MAX_TOKENS, "{bad:?}");
    }
}

#[test]
fn injected_limit_controls_the_first_page() {
    // 每行輸出 "N\tabcdef" 8 字元，第二行起多一個換行；5 tokens＝20 字元，放得下 2 行。
    let f = file(b"abcdef\nabcdef\nabcdef\nabcdef\nabcdef\n");
    let out = read_file(f.path(), Range::default(), 5).unwrap();
    assert_eq!(out.content, "1\tabcdef\n2\tabcdef");
    let notice = out.notice.unwrap();
    assert!(notice.contains("2 of 5 lines") && notice.contains("offset=3 limit=2"), "{notice}");

    let range = Range { offset: Some(1), limit: None };
    let err = read_file(f.path(), range, 5).unwrap_err().to_string();
    assert!(err.contains("offset=1 limit=2"), "{err}");
    assert!(read_file(f.path(), range, 100).unwrap().notice.is_none());
}

#[test]
fn bom_is_removed_from_the_first_line_only() {
    let f = file("\u{feff}a\n\u{feff}b".as_bytes());
    assert_eq!(read_file(f.path(), Range::default(), 100).unwrap().content, "1\ta\n2\t\u{feff}b");
}

#[test]
fn range_stops_without_reading_the_rest() {
    /// 讀過前 8 KB 之後再讀就報錯。
    struct FailsLater(usize);
    impl Read for FailsLater {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.0 == 0 {
                return Err(io::Error::other("read past the requested range"));
            }
            let n = buf.len().min(self.0);
            buf[..n].copy_from_slice(&b"ab\n".repeat(n)[..n]);
            self.0 -= n;
            Ok(n)
        }
    }
    let range = Range { offset: Some(3), limit: Some(2) };
    let out = read_range(BufReader::with_capacity(4096, FailsLater(4096)), range, 100).unwrap();
    assert_eq!(out.content, "3\tab\n4\tab");
}

#[test]
fn huge_offset_does_not_overflow() {
    let f = file(b"a\n");
    let range = Range { offset: Some(u64::MAX), limit: Some(u64::MAX) };
    assert!(read_file(f.path(), range, 100).unwrap().content.contains("only 1 lines"));
}
