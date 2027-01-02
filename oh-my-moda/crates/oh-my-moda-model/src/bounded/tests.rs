use super::*;

/// 逐塊送入，回傳切出的行與最後剩下的內容。
fn split(lines: &mut Lines, chunks: &[&str]) -> Result<Vec<String>, TooLarge> {
    let mut out = Vec::new();
    for chunk in chunks {
        lines.push(chunk.as_bytes())?;
        while let Some(line) = lines.next_line()? {
            out.push(String::from_utf8(line).unwrap());
        }
    }
    out.push(String::from_utf8(lines.rest().to_vec()).unwrap());
    Ok(out)
}

#[test]
fn d438_formal_limits() {
    assert_eq!((SSE_LINE_LIMIT, SSE_TOTAL_LIMIT), (8 * 1024 * 1024, 256 * 1024 * 1024));
    assert_eq!((BODY_LIMIT, ERROR_BODY_LIMIT), (32 * 1024 * 1024, 1024 * 1024));
}

#[test]
fn d438_lines_are_split_as_before() {
    for (chunks, want) in [
        (&["ab", "c\nd", "\n"][..], &["abc\n", "d\n", ""][..]),
        (&["a\nb\nc\n"], &["a\n", "b\n", "c\n", ""]),
        (&["a\r", "\nb\r\n"], &["a\r\n", "b\r\n", ""]),
        (&["a\n", "tail"], &["a\n", "tail"]),
    ] {
        assert_eq!(split(&mut Lines::default(), chunks).unwrap(), want, "{chunks:?}");
    }
}

#[test]
fn d438_line_limit() {
    let lines = || Lines::with_limits(4, 100);
    assert_eq!(split(&mut lines(), &["ab", "cd", "\n"]).unwrap(), ["abcd\n", ""]);
    assert_eq!(split(&mut lines(), &["abcd"]).unwrap(), ["abcd"]);
    for chunks in [&["abcde"][..], &["abcde\n"], &["ab", "cde"], &["a\nabcde\n"]] {
        let error = split(&mut lines(), chunks).unwrap_err();
        assert_eq!(error, TooLarge { what: "SSE 單行", limit: 4 }, "{chunks:?}");
    }
}

#[test]
fn d438_stream_total_limit() {
    let lines = || Lines::with_limits(4, 6);
    assert_eq!(split(&mut lines(), &["ab\n", "cd\n"]).unwrap(), ["ab\n", "cd\n", ""]);
    let error = split(&mut lines(), &["ab\n", "cd\n", "e"]).unwrap_err();
    assert_eq!(error.to_string(), "模型回應超過大小上限（單次串流合計 6 位元組），已停止讀取");
}

#[test]
fn d438_append_stops_at_the_limit() {
    let mut body = Vec::new();
    assert!(append(&mut body, b"abc", 4));
    assert!(append(&mut body, b"d", 4));
    assert!(!append(&mut body, b"e", 4));
    assert_eq!(body, b"abcd");
}
