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
