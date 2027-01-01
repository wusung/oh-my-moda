use super::*;

/// 整段與逐位元組送入的結果相同。
fn check(input: &[u8], want: &[u8]) {
    assert_eq!(strip(input), want, "{:?}", String::from_utf8_lossy(input));
    let (mut filter, mut out) = (Filter::default(), Vec::new());
    for byte in input {
        filter.push(&[*byte], &mut out);
    }
    filter.finish(&mut out);
    assert_eq!(out, want, "逐位元組 {:?}", String::from_utf8_lossy(input));
}

#[test]
fn sa444_removes_whole_hint_lines() {
    check(b"a\n<claude-code-hint v=\"1\" />\nb\n", b"a\nb\n");
    check(b"  <claude-code-hint v=\"9\" />  \r\nb\r\n", b"b\r\n");
    check(b"<claude-code-hint/>\n", b"");
    check(b"a\n<claude-code-hint v=\"1\" />", b"a\n");
}

#[test]
fn sa444_keeps_everything_else() {
    for line in [
        &b"see <claude-code-hint v=\"1\" />\n"[..],
        b"<claude-code-hint v=\"1\" /> x\n",
        b"<claude-code-hint a /> x <claude-code-hint b />\n",
        b"<claude-code-hints />\n",
        b"<claude-code-hint v=\"1\">\n",
        b"a\r<claude-code-hint />\n",
        b"<claude-code\n",
        b"  \n\n",
        b"\xff<claude-code-hint />\n",
        b"<claude-code-hint \xff",
    ] {
        check(line, line);
    }
}

#[test]
fn sa444_long_lines_pass_through() {
    let long = [&b"<claude-code-hint "[..], &vec![b'x'; LIMIT], b" />\n"].concat();
    check(&long, &long);
}

#[test]
fn sa444_releases_other_text_before_the_line_ends() {
    let (mut filter, mut out) = (Filter::default(), Vec::new());
    filter.push(b"Password: ", &mut out);
    assert_eq!(out, b"Password: ");
}

/// 標誌行被切到兩次 push：前一段只含不完整的 `<claude-code-hint` 前綴，
/// 下一段補齊標誌並接了其他文字，整段不得誤作一般文字通過。
#[test]
fn sa444_hint_split_across_chunks_is_removed() {
    let (mut filter, mut out) = (Filter::default(), Vec::new());
    filter.push(b"<claude-code-h", &mut out);
    assert!(out.is_empty(), "未完前綴不應輸出：{:?}", String::from_utf8_lossy(&out));
    filter.push(b"int v=\"1\" />\nplain-fail\n", &mut out);
    filter.finish(&mut out);
    assert_eq!(out, b"plain-fail\n", "{:?}", String::from_utf8_lossy(&out));
}

/// 確定不是標誌前綴的未完行應立即通過，不要等到串流結束。
#[test]
fn sa444_non_hint_partial_line_passes_immediately() {
    let (mut filter, mut out) = (Filter::default(), Vec::new());
    filter.push(b"<claude-code-x", &mut out);
    assert_eq!(out, b"<claude-code-x", "{:?}", String::from_utf8_lossy(&out));
    filter.push(b"more\nkeep\n", &mut out);
    filter.finish(&mut out);
    assert_eq!(out, b"<claude-code-xmore\nkeep\n", "{:?}", String::from_utf8_lossy(&out));
}
